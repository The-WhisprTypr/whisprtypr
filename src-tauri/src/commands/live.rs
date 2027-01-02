//! Live dictation: the words are typed at the cursor while the user is still speaking.

use super::text_injection::type_at_cursor;
use super::transcription::{duration_ms, ensure_model_loaded, lock, translator_dir, DictationResult, Engine};
use super::utility::hotkey_blocks_typing;
use crate::{
    audio::AudioRecorder,
    live::{format::Typist, Care, Live},
    post_process::{punctuation, snippets, PostProcessor, ProcessOptions, VocabularyEntry},
    text_inject::TextInjector,
    transcription::Transcriber,
    translation::{local, sentences::Sentences, writes_without_spaces},
    CommandError, CommandResult, LicenseManagerState, RecorderState, TextInjectorState,
};
use log::{error, warn};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, State};

/// How often to look for new audio.
const TICK: Duration = Duration::from_millis(50);
/// Applications get this long to read one paste from the clipboard before the next.
const PASTE_GAP: Duration = Duration::from_millis(250);
/// How long to wait for the keys of the hotkey to be let go once recording has ended.
const KEY_RELEASE_TIMEOUT: Duration = Duration::from_secs(2);

/// The running live dictation, and the queue that keeps two of them from typing at once.
#[derive(Default)]
pub struct LiveDictationState {
    current: Mutex<Option<Session>>,
    turn: Arc<tokio::sync::Mutex<()>>,
    /// Set to false to end the running preview.
    preview: Mutex<Option<Arc<AtomicBool>>>,
}

struct Session {
    control: Arc<Control>,
    task: tauri::async_runtime::JoinHandle<CommandResult<DictationResult>>,
}

#[derive(Default)]
struct Control {
    /// The whole recording, once it has ended. Set while the recorder is locked.
    recording: Mutex<Option<Vec<f32>>>,
    cancelled: AtomicBool,
}

/// Start typing what the running recording picks up. Local models only.
///
/// `translate`: type it in the other language, a sentence at a time.
#[tauri::command]
pub async fn start_live_dictation(
    app: AppHandle,
    license_manager: State<'_, LicenseManagerState>,
    recorder: State<'_, RecorderState>,
    live: State<'_, LiveDictationState>,
    translate: bool,
) -> CommandResult<()> {
    let engine = Engine::new(&app);
    crate::ensure_app_access_verified(&engine.db, &license_manager.0).await?;

    let control = Arc::new(Control::default());
    let turn = live.turn.clone();
    let task = tauri::async_runtime::spawn({
        let (control, recorder) = (control.clone(), recorder.0.clone());
        async move {
            // An earlier dictation may still be typing its last words.
            let _turn = turn.lock().await;
            let result = run(engine, recorder, control, translate).await;
            if let Err(e) = &result {
                error!("Live dictation failed: {}", e);
                // Ends the recording, so that nobody talks on for nothing.
                let _ = app.emit("live-dictation-failed", ());
            }
            result
        }
    });

    if let Some(old) = lock(&live.current).replace(Session { control, task }) {
        old.control.cancelled.store(true, Ordering::SeqCst);
    }
    Ok(())
}

/// Stop recording, type the last words and return everything that was said.
#[tauri::command]
pub async fn finish_live_dictation(
    recorder: State<'_, RecorderState>,
    live: State<'_, LiveDictationState>,
) -> CommandResult<DictationResult> {
    let session = lock(&live.current).take();
    let Some(session) = session else {
        return Err(CommandError::Recording("No live dictation is running".to_string()));
    };
    let control = session.control.clone();
    let recorder = recorder.0.clone();
    tokio::task::spawn_blocking(move || {
        let mut recorder = lock(&recorder);
        let samples = recorder.as_mut().and_then(|r| r.stop_recording().ok());
        *lock(&control.recording) = Some(samples.unwrap_or_default());
    })
    .await
    .map_err(|_| CommandError::Recording("Audio input crashed".to_string()))?;

    session
        .task
        .await
        .map_err(|_| CommandError::Transcription("Transcription task panicked".to_string()))?
}

/// Forget the running live dictation. Words that were typed stay.
pub(super) fn cancel_live_dictation(live: &LiveDictationState) {
    if let Some(session) = lock(&live.current).take() {
        session.control.cancelled.store(true, Ordering::SeqCst);
    }
}

async fn run(
    engine: Engine,
    recorder: Arc<Mutex<Option<AudioRecorder>>>,
    control: Arc<Control>,
    translate: bool,
) -> CommandResult<DictationResult> {
    let settings = engine.db.get_settings().map_err(CommandError::Database)?;
    if settings.selected_model_id.starts_with("cloud:") {
        return Err(CommandError::Transcription(
            "Live typing works with local models only.".to_string(),
        ));
    }
    let translation = translate.then(|| translator_dir(&engine.downloader)).transpose()?;
    let language = if translate { settings.translation_source_language.clone() } else { settings.language.clone() };
    ensure_model_loaded(
        &engine.app,
        &engine.transcriber,
        &engine.downloader,
        settings.selected_model_id,
        language.clone(),
    )
    .await?;

    // Only formatting that works on a few words at a time. Grammar, key commands, code and AI
    // formatting need whole sentences, and those are at the cursor already.
    let vocabulary: Vec<VocabularyEntry> = settings
        .custom_vocabulary
        .into_iter()
        .map(|e| VocabularyEntry::new(e.spoken, e.written))
        .collect();
    let processor = settings
        .post_processing_enabled
        .then(|| PostProcessor::with_vocabulary(&vocabulary));
    // Saved texts are typed as they are, like vocabulary.
    let snippets = settings.snippets;
    let punctuation = (settings.post_processing_enabled && settings.spoken_punctuation_enabled).then_some(language.clone());
    let fillers = settings.remove_fillers_enabled.then_some(language.as_str());
    let processor = processor.map(|p| p.spoken_punctuation(punctuation.as_deref()).without_fillers(fillers));
    let phrases: Vec<String> = vocabulary
        .iter()
        .map(|e| e.spoken.clone())
        .chain(snippets.iter().map(|s| s.phrase.clone()))
        .chain(punctuation.iter().flat_map(|language| punctuation::phrases(language)))
        .collect();
    let tidy = move |text: &str| match &processor {
        Some(p) => p.process_with(text, ProcessOptions { key_commands: false, code: false }),
        None => text.to_string(),
    };
    let target = settings.translation_target_language;
    let writer: Box<dyn Writer + Send> = match translation {
        // Speaking and writing in the same language: nothing to translate.
        Some(dir) if target != language => {
            let model = engine.app.state::<local::LocalTranslatorState>().0.clone();
            // Loads while the first sentence is spoken.
            let (early, early_dir) = (model.clone(), dir.clone());
            tokio::task::spawn_blocking(move || {
                if let Err(e) = local::prepare(&early, &early_dir) {
                    warn!("The translation model did not load: {}", e);
                }
            });
            let between = if writes_without_spaces(&target) { "" } else { " " };
            Box::new(Interpreter::new(between, move |sentence: &str| local::translate(&model, &dir, &tidy(sentence), &target)))
        }
        _ => Box::new(Typist::new(phrases.iter().map(String::as_str), move |text: &str| join(snippets::split(text, &snippets), &tidy))),
    };

    tokio::task::spawn_blocking(move || {
        Dictation {
            cursor: Cursor {
                injector: engine.app.state::<TextInjectorState>().0.clone(),
                app: engine.app,
                last: None,
                error: None,
            },
            transcriber: engine.transcriber,
            recorder,
            control,
            writer,
            fed: 0,
        }
        .run()
    })
    .await
    .map_err(|_| CommandError::Transcription("Transcription task panicked".to_string()))?
}

/// Put formatted text and saved texts together again.
fn join(parts: Vec<snippets::Part>, format: impl Fn(&str) -> String) -> String {
    let mut out = String::new();
    for part in parts {
        let next = match part {
            snippets::Part::Text { text } => format(&text),
            snippets::Part::Snippet { text } => text,
        };
        if !out.is_empty() && !out.ends_with(char::is_whitespace) && !next.starts_with(char::is_whitespace) {
            out.push(' ');
        }
        out.push_str(&next);
    }
    out
}

/// Characters of the preview that fit in the recording pill.
const PREVIEW_LENGTH: usize = 84;

/// The end of what was heard, cut at a word.
fn preview_of(text: &str) -> String {
    let count = text.chars().count();
    if count <= PREVIEW_LENGTH {
        return text.to_string();
    }
    let tail: String = text.chars().skip(count - PREVIEW_LENGTH).collect();
    format!("…{}", tail.split_once(' ').map_or(tail.as_str(), |(_, rest)| rest))
}

/// Show what the running recording picks up in the recording pill. Nothing is typed: the words
/// are transcribed again, as a whole, when recording ends. Local models only.
#[tauri::command]
pub async fn start_live_preview(
    app: AppHandle,
    license_manager: State<'_, LicenseManagerState>,
    recorder: State<'_, RecorderState>,
    live: State<'_, LiveDictationState>,
) -> CommandResult<()> {
    let engine = Engine::new(&app);
    crate::ensure_app_access_verified(&engine.db, &license_manager.0).await?;
    let settings = engine.db.get_settings().map_err(CommandError::Database)?;
    if settings.selected_model_id.starts_with("cloud:") {
        return Ok(());
    }

    let running = Arc::new(AtomicBool::new(true));
    if let Some(old) = lock(&live.preview).replace(running.clone()) {
        old.store(false, Ordering::SeqCst);
    }
    let recorder = recorder.0.clone();
    tauri::async_runtime::spawn(async move {
        let loaded = ensure_model_loaded(
            &engine.app,
            &engine.transcriber,
            &engine.downloader,
            settings.selected_model_id,
            settings.language,
        )
        .await;
        if loaded.is_err() {
            return; // The dictation itself reports this.
        }
        let _ = tokio::task::spawn_blocking(move || preview(&engine, &recorder, &running)).await;
    });
    Ok(())
}

/// End the preview, so that it does not hold up the real transcription.
pub(super) fn stop_live_preview(live: &LiveDictationState) {
    if let Some(running) = lock(&live.preview).take() {
        running.store(false, Ordering::SeqCst);
    }
}

fn preview(engine: &Engine, recorder: &Mutex<Option<AudioRecorder>>, running: &AtomicBool) {
    let mut live = Live::new();
    let (mut fed, mut shown) = (0, String::new());
    while running.load(Ordering::SeqCst) {
        let new = lock(recorder).as_ref().map(|r| r.samples_since(fed)).unwrap_or_default();
        fed += new.len();
        live.push(&new);
        let step = live.step(|audio, care| match lock(&engine.transcriber).as_mut() {
            Some(model) if care == Care::Quick => model.transcribe_live(audio),
            Some(model) => model.transcribe(audio),
            None => Err("No model loaded".to_string()),
        });
        match step {
            Ok(true) => {}
            Ok(false) => {
                std::thread::sleep(TICK);
                continue;
            }
            Err(e) => {
                warn!("Live preview stopped: {}", e);
                return;
            }
        }
        let text = preview_of(live.heard().trim());
        if text != shown && running.load(Ordering::SeqCst) {
            if let Some(pill) = engine.app.get_webview_window("recording-overlay") {
                let _ = pill.eval(format!("window.preview({})", serde_json::json!(text)));
            }
            shown = text;
        }
    }
}

/// Turns what was heard into what is typed. What it hands out is at the cursor for good.
trait Writer {
    /// Look at what was heard, also while nothing can be typed.
    fn hear(&mut self, _live: &Live) {}
    /// What can be typed by now.
    fn next(&mut self, live: &Live) -> Result<String, String>;
    /// The rest, once nobody speaks any more.
    fn finish(&mut self, live: &Live) -> Result<String, String>;
    /// Everything handed out so far.
    fn written(&self) -> &str;
    /// It can have something to type although nothing new was heard.
    fn works_alone(&self) -> bool {
        false
    }
}

impl<F: Fn(&str) -> String> Writer for Typist<F> {
    fn next(&mut self, live: &Live) -> Result<String, String> {
        Ok(Typist::next(self, &live.settled(), &live.heard()))
    }
    fn finish(&mut self, live: &Live) -> Result<String, String> {
        Ok(Typist::finish(self, &live.settled()))
    }
    fn written(&self) -> &str {
        self.typed()
    }
}

/// Writes in another language, one finished sentence after the other. Translating happens on a
/// thread of its own, so that listening goes on meanwhile.
struct Interpreter {
    sentences: Sentences,
    /// None once the last sentence was handed over.
    to_translate: Option<mpsc::Sender<String>>,
    translated: mpsc::Receiver<Result<String, String>>,
    between: &'static str,
    written: String,
    error: Option<String>,
}

impl Interpreter {
    fn new(between: &'static str, translate: impl Fn(&str) -> Result<String, String> + Send + 'static) -> Self {
        let (to_translate, sentences) = mpsc::channel::<String>();
        let (done, translated) = mpsc::channel();
        std::thread::spawn(move || {
            for sentence in sentences {
                let result = translate(&sentence);
                let failed = result.is_err();
                if done.send(result).is_err() || failed {
                    break;
                }
            }
        });
        Self { sentences: Sentences::default(), to_translate: Some(to_translate), translated, between, written: String::new(), error: None }
    }

    fn hand_over(&mut self, settled: &str, over: bool) {
        while let Some(sentence) = self.sentences.next(settled, over) {
            if let Some(to_translate) = &self.to_translate {
                // Fails only after an error, which is reported with the results.
                let _ = to_translate.send(sentence);
            }
        }
    }

    /// Put `results` after each other. An error is kept until the sentences before it are typed.
    fn collect(&mut self, results: Vec<Result<String, String>>) -> Result<String, String> {
        let mut added = String::new();
        for result in results {
            match result {
                Ok(text) if text.is_empty() => {}
                Ok(text) => {
                    if !self.written.is_empty() || !added.is_empty() {
                        added.push_str(self.between);
                    }
                    added.push_str(&text);
                }
                Err(e) => self.error = Some(e),
            }
        }
        if added.is_empty() {
            return self.error.take().map_or(Ok(added), Err);
        }
        self.written.push_str(&added);
        Ok(added)
    }
}

impl Writer for Interpreter {
    fn hear(&mut self, live: &Live) {
        self.hand_over(&live.settled(), live.paused());
    }
    fn next(&mut self, _live: &Live) -> Result<String, String> {
        let results = self.translated.try_iter().collect();
        self.collect(results)
    }
    fn finish(&mut self, live: &Live) -> Result<String, String> {
        self.hand_over(&live.settled(), true);
        self.to_translate = None;
        let results = self.translated.iter().collect();
        self.collect(results)
    }
    fn written(&self) -> &str {
        &self.written
    }
    fn works_alone(&self) -> bool {
        true
    }
}

struct Dictation {
    cursor: Cursor,
    transcriber: Arc<Mutex<Option<Transcriber>>>,
    recorder: Arc<Mutex<Option<AudioRecorder>>>,
    control: Arc<Control>,
    writer: Box<dyn Writer + Send>,
    /// Samples handed to the transcription so far.
    fed: usize,
}

impl Dictation {
    fn run(mut self) -> CommandResult<DictationResult> {
        let mut live = Live::new();
        let mut ended = false;
        let mut untyped = false;
        while !self.control.cancelled.load(Ordering::SeqCst) {
            if !ended {
                ended = self.listen(&mut live);
            }
            let transcriber = &self.transcriber;
            let step = live.step(|audio, care| match lock(transcriber).as_mut() {
                Some(model) if care == Care::Quick => model.transcribe_live(audio),
                Some(model) => model.transcribe(audio),
                None => Err("No model loaded".to_string()),
            });
            let progressed = match step {
                Ok(progressed) => progressed,
                Err(e) if self.writer.written().is_empty() => {
                    return Err(CommandError::Transcription(e))
                }
                Err(e) => {
                    // Keep what was typed so far for History.
                    self.cursor.fail(e);
                    break;
                }
            };

            if ended && !progressed {
                self.cursor.wait_for_keys();
                match self.writer.finish(&live) {
                    Ok(rest) => {
                        self.cursor.type_text(&rest);
                        // An error after these words.
                        if let Some(Err(e)) = self.writer.works_alone().then(|| self.writer.next(&live)) {
                            self.cursor.fail(e);
                        }
                    }
                    Err(e) => self.cursor.fail(e),
                }
                break;
            }
            // Words that cannot be typed now come out together with the next ones.
            self.writer.hear(&live);
            untyped |= progressed || self.writer.works_alone();
            if untyped && self.cursor.is_free() {
                untyped = false;
                match self.writer.next(&live) {
                    Ok(text) => self.cursor.type_text(&text),
                    Err(e) => {
                        self.cursor.fail(e);
                        break;
                    }
                }
            }
            if !progressed {
                std::thread::sleep(TICK);
            }
        }

        Ok(DictationResult {
            text: self.writer.written().trim().to_string(),
            duration_ms: duration_ms(self.fed),
            error: self.cursor.error,
        })
    }

    /// Take over new audio. Returns true when there will be no more.
    fn listen(&mut self, live: &mut Live) -> bool {
        // Looked at under one lock: ending a recording empties the recorder.
        let recorder = lock(&self.recorder);
        let recording = lock(&self.control.recording).take();
        let ended = recording.is_some();
        let new = match recording {
            Some(all) => all.get(self.fed..).unwrap_or_default().to_vec(),
            None => recorder.as_ref().map(|r| r.samples_since(self.fed)).unwrap_or_default(),
        };
        drop(recorder);
        self.fed += new.len();
        live.push(&new);
        if ended {
            live.end();
        }
        ended
    }
}

/// The place in another application where the text goes.
struct Cursor {
    app: AppHandle,
    injector: Arc<Mutex<TextInjector>>,
    last: Option<Instant>,
    /// What went wrong. The words still go to History.
    error: Option<String>,
}

impl Cursor {
    fn is_free(&self) -> bool {
        !hotkey_blocks_typing() && self.last.map_or(true, |last| last.elapsed() >= PASTE_GAP)
    }

    fn wait_for_keys(&self) {
        let started = Instant::now();
        while !self.is_free() && started.elapsed() < KEY_RELEASE_TIMEOUT {
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn type_text(&mut self, text: &str) {
        let text: String = text
            .chars()
            .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
            .collect();
        if text.is_empty() || self.error.is_some() {
            return;
        }
        // macOS accepts keyboard events from the main thread only.
        let (sender, receiver) = mpsc::channel();
        let (app, injector) = (self.app.clone(), self.injector.clone());
        let sent = self.app.run_on_main_thread(move || {
            let _ = sender.send(type_at_cursor(&app, &injector, &text));
        });
        let result = match sent {
            Ok(()) => receiver
                .recv_timeout(Duration::from_secs(5))
                .unwrap_or_else(|_| Err("The application does not respond".to_string())),
            Err(e) => Err(e.to_string()),
        };
        if let Err(e) = result {
            self.fail(e);
        }
        self.last = Some(Instant::now());
    }

    fn fail(&mut self, error: String) {
        warn!("Live typing stopped: {}", error);
        self.error = Some(error);
        let _ = self.app.emit("live-dictation-failed", ());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_preview_shows_the_newest_words() {
        assert_eq!(preview_of("Hello there"), "Hello there");
        let long = "one two three four five six seven eight nine ten ".repeat(5);
        let shown = preview_of(long.trim());
        assert!(shown.starts_with('…') && shown.ends_with("nine ten") && shown.chars().count() <= PREVIEW_LENGTH);
        assert_eq!(preview_of(&"আমার সোনার বাংলা ".repeat(20)).chars().next(), Some('…'));
    }

    #[test]
    fn a_translation_is_written_by_the_sentence_and_only_once() {
        let speak = |interpreter: &mut Interpreter, settled: &str, over: bool| {
            interpreter.hand_over(settled, over);
            std::thread::sleep(Duration::from_millis(50));
            let results = interpreter.translated.try_iter().collect();
            interpreter.collect(results)
        };
        let mut english = Interpreter::new(" ", |s| Ok(s.to_uppercase()));
        assert_eq!(speak(&mut english, "Hello there", false).unwrap(), "");
        assert_eq!(speak(&mut english, "Hello there. How are", false).unwrap(), "HELLO THERE.");
        assert_eq!(speak(&mut english, "Hello there. How are", false).unwrap(), "");
        assert_eq!(speak(&mut english, "Hello there. How are you?", true).unwrap(), " HOW ARE YOU?");
        assert_eq!(speak(&mut english, "Hello there. How are you?", true).unwrap(), "");
        assert_eq!(english.written, "HELLO THERE. HOW ARE YOU?");

        let mut chinese = Interpreter::new("", |_| Ok("好。".to_string()));
        speak(&mut chinese, "One. Two", false).unwrap();
        speak(&mut chinese, "One. Two", true).unwrap();
        assert_eq!(chinese.written, "好。好。");
    }

    #[test]
    fn what_was_translated_before_an_error_is_still_typed() {
        let mut interpreter = Interpreter::new(" ", |s| if s.contains("bad") { Err("broken".to_string()) } else { Ok(s.to_string()) });
        interpreter.hand_over("One. This is bad. Three", false);
        interpreter.hand_over("One. This is bad. Three", true);
        interpreter.to_translate = None;
        let results = interpreter.translated.iter().collect();
        let first = interpreter.collect(results);
        // Both sentences may come as one piece, which then fails as a whole.
        match first {
            Ok(text) => {
                assert_eq!(text, "One.");
                assert_eq!(interpreter.collect(Vec::new()).unwrap_err(), "broken");
            }
            Err(e) => assert_eq!(e, "broken"),
        }
    }

    #[test]
    fn saved_texts_keep_their_lines_between_formatted_words() {
        let parts = vec![
            snippets::Part::Text { text: "thanks".into() },
            snippets::Part::Snippet { text: "Best,\nS.".into() },
            snippets::Part::Text { text: "ps".into() },
        ];
        assert_eq!(join(parts, |t| t.to_uppercase()), "THANKS Best,\nS. PS");
    }
}
