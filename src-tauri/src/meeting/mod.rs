//! Meetings: listens to a call without joining it, and writes down who said what.
//!
//! The sound is never saved. Each phrase is turned into text as soon as it ends, and forgotten.

pub mod capture;
pub mod minutes;
pub mod phrases;

use crate::database::Database;
use crate::transcription::Transcriber;
use capture::{Source, Who};
use phrases::{Phrase, Phrases};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const TICK: Duration = Duration::from_millis(200);
/// Echo from the loudspeakers is heard together with the original. Whoever repeats something
/// says it afterwards.
const ECHO_MS: i64 = 600;
/// A model that needs more than this part of the time does not also read unfinished phrases.
const FAST: f64 = 0.2;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Line {
    pub id: i64,
    pub who: Who,
    pub start_ms: i64,
    pub end_ms: i64,
    pub text: String,
}

/// What the window is told.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum News {
    Line { meeting: i64, line: Line },
    /// A line that turned out to be the loudspeakers.
    Gone { meeting: i64, id: i64 },
    /// What is being said right now. May change.
    Hearing { meeting: i64, who: Who, text: String },
    Problem { meeting: i64, text: String },
    Ended { meeting: i64 },
}

pub struct Running {
    pub id: i64,
    pub started: Instant,
    /// Why the computer's sound is not heard, only the microphone.
    pub not_heard: Option<String>,
    stop: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

#[derive(Default)]
pub struct MeetingState(pub Mutex<Option<Running>>);

impl Running {
    /// Opens the sound sources and starts listening. Without the computer's sound it goes on with
    /// the microphone, and says so.
    pub fn start(
        id: i64,
        microphone: Option<String>,
        db: Arc<Database>,
        transcriber: Arc<Mutex<Option<Transcriber>>>,
        tell: impl Fn(News) + Send + 'static,
    ) -> Result<Self, String> {
        let started = Instant::now();
        let mut sources = vec![Source::open(Who::You, microphone, started)?];
        let mut not_heard = None;
        match Source::open(Who::Others, None, started) {
            Ok(source) => sources.push(source),
            Err(e) => not_heard = Some(e),
        }
        let stop = Arc::new(AtomicBool::new(false));
        let thread = std::thread::spawn({
            let stop = stop.clone();
            move || {
                let mut scribe = Scribe { id, db, transcriber, lines: Vec::new(), cost: 0.0, failed: false, tell };
                let mut tracks: Vec<(Source, Phrases)> = sources.into_iter().map(|s| (s, Phrases::default())).collect();
                loop {
                    let over = stop.load(Ordering::SeqCst);
                    for (source, phrases) in &mut tracks {
                        let (sound, asleep) = source.take();
                        phrases.push(&sound);
                        source.look_after();
                        while let Some(phrase) = phrases.next(over || asleep > 0) {
                            scribe.write(source.who, phrase);
                        }
                        phrases.skip(asleep);
                        if !over && scribe.is_fast() {
                            if let Some(audio) = phrases.peek() {
                                scribe.hear(source.who, audio);
                            }
                        }
                    }
                    if over {
                        break;
                    }
                    std::thread::sleep(TICK);
                }
                let _ = scribe.db.set_meeting_length(id, started.elapsed().as_millis() as i64);
                (scribe.tell)(News::Ended { meeting: id });
            }
        });
        Ok(Self { id, started, not_heard, stop, thread: Some(thread) })
    }

    /// Writes down the last words, which can take a moment.
    pub fn stop(mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

struct Scribe<T: Fn(News)> {
    id: i64,
    db: Arc<Database>,
    transcriber: Arc<Mutex<Option<Transcriber>>>,
    /// Recent lines, to recognise echo.
    lines: Vec<Line>,
    /// Time the model needs per second of sound.
    cost: f64,
    failed: bool,
    tell: T,
}

impl<T: Fn(News)> Scribe<T> {
    fn is_fast(&self) -> bool {
        self.cost > 0.0 && self.cost < FAST
    }

    fn transcribe(&mut self, audio: &[f32]) -> Result<String, String> {
        let started = Instant::now();
        let text = match self.transcriber.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            Some(model) => model.transcribe(audio)?,
            None => return Err("No speech model is loaded".to_string()),
        };
        let cost = started.elapsed().as_secs_f64() / (audio.len() as f64 / 16_000.0).max(0.5);
        self.cost = if self.cost == 0.0 { cost } else { self.cost * 0.7 + cost * 0.3 };
        Ok(text)
    }

    fn hear(&mut self, who: Who, audio: &[f32]) {
        if let Ok(text) = self.transcribe(audio) {
            (self.tell)(News::Hearing { meeting: self.id, who, text });
        }
    }

    fn write(&mut self, who: Who, phrase: Phrase) {
        // Models hear very short clips badly.
        let mut audio = phrase.audio;
        let length = audio.len();
        audio.resize(length.max(16_000), 0.0);
        let text = match self.transcribe(&audio) {
            Ok(text) => text.trim().to_string(),
            Err(e) => {
                if !std::mem::replace(&mut self.failed, true) {
                    (self.tell)(News::Problem { meeting: self.id, text: e });
                }
                return;
            }
        };
        self.failed = false;
        let start_ms = (phrase.start / 16) as i64;
        let end_ms = start_ms + (length / 16) as i64;
        let line = Line { id: 0, who, start_ms, end_ms, text };
        // Also clears what was shown while the phrase went on.
        (self.tell)(News::Hearing { meeting: self.id, who, text: String::new() });
        if line.text.chars().filter(|c| c.is_alphanumeric()).count() == 0 {
            return;
        }
        self.lines.retain(|l| l.end_ms > start_ms - 60_000);
        if who == Who::You && is_echo(&line, &self.lines) {
            return;
        }
        if who == Who::Others {
            self.lines.push(line.clone());
            let echoes: Vec<i64> = self.lines.iter().filter(|l| is_echo(l, &self.lines)).map(|l| l.id).collect();
            self.lines.pop();
            for id in echoes {
                self.lines.retain(|l| l.id != id);
                let _ = self.db.delete_meeting_line(id);
                (self.tell)(News::Gone { meeting: self.id, id });
            }
        }
        match self.db.add_meeting_line(self.id, &line) {
            Ok(id) => {
                let line = Line { id, ..line };
                self.lines.push(line.clone());
                (self.tell)(News::Line { meeting: self.id, line });
            }
            Err(e) => (self.tell)(News::Problem { meeting: self.id, text: format!("A line could not be saved: {e}") }),
        }
    }
}

/// Whether the microphone only picked up what the loudspeakers said.
fn is_echo(you: &Line, lines: &[Line]) -> bool {
    if you.who != Who::You {
        return false;
    }
    let words = |text: &str| -> Vec<String> {
        text.to_lowercase().split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).map(str::to_string).collect()
    };
    let mine = words(&you.text);
    // The pauses can fall differently, so one echo can belong to two lines.
    let theirs: Vec<String> = lines
        .iter()
        .filter(|l| l.who == Who::Others && you.start_ms < l.end_ms + ECHO_MS && l.start_ms < you.end_ms + ECHO_MS)
        .flat_map(|l| words(&l.text))
        .collect();
    // A "yes" after a "yes" is an answer, not an echo.
    mine.len() >= 3 && mine.iter().filter(|w| theirs.contains(w)).count() * 10 >= mine.len() * 7
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(who: Who, start_ms: i64, text: &str) -> Line {
        Line { id: 0, who, start_ms, end_ms: start_ms + 2000, text: text.to_string() }
    }

    #[test]
    fn loudspeakers_are_not_the_user() {
        let others = [line(Who::Others, 10_000, "So we ship the new version"), line(Who::Others, 12_800, "on Monday. Is that fine?")];
        assert!(is_echo(&line(Who::You, 10_300, "we ship the new version Monday"), &others));
        assert!(is_echo(&line(Who::You, 11_500, "new version on Monday"), &others), "one echo of two lines");
        assert!(!is_echo(&line(Who::You, 15_600, "we ship the new version on Monday"), &others), "repeated as an answer");
        assert!(!is_echo(&line(Who::You, 11_000, "Can we make it Tuesday instead of Monday?"), &others));
        assert!(!is_echo(&line(Who::You, 11_000, "Monday"), &others));
    }
}
