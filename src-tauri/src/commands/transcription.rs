use crate::{
    audio::AudioRecorder,
    cloud_transcription,
    commands::download::{download_url_to_temp, extract_youtube_audio, MAX_MEDIA_BYTES},
    database::Database,
    downloader::ModelDownloader,
    transcription::{Transcriber, TINYASR_MODEL_ID},
    utils::{
        is_model_language_supported, is_valid_language_code, path_has_extension, read_audio_file,
        sanitize_url, AUDIO_FILE_EXTENSIONS,
    },
    CommandError, CommandResult, DbState, DownloaderState, LicenseManagerState, RecorderState,
    TranscriberState, TranscriptionCancelState, TranscriptionRateLimiter,
};
use log::{debug, error, info, warn};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use tauri::{AppHandle, Emitter, Manager, State};

#[tauri::command]
pub async fn load_model(
    app: AppHandle,
    db: State<'_, DbState>,
    license_manager: State<'_, LicenseManagerState>,
    transcriber: State<'_, TranscriberState>,
    downloader: State<'_, DownloaderState>,
    model_id: String,
    language: String,
) -> CommandResult<()> {
    let db = db.0.clone();
    let license_manager = license_manager.0.clone();
    let transcriber = transcriber.0.clone();
    let downloader = downloader.0.clone();

    crate::ensure_app_access_verified(&db, &license_manager).await?;
    ensure_model_loaded(&app, &transcriber, &downloader, model_id, language).await
}

/// Make sure exactly this model and language are loaded. Cheap when they already are.
pub(super) async fn ensure_model_loaded(
    app: &AppHandle,
    transcriber: &SharedTranscriber,
    downloader: &Arc<ModelDownloader>,
    model_id: String,
    language: String,
) -> CommandResult<()> {
    let transcriber = transcriber.clone();
    if model_id.starts_with("cloud:") {
        blocking(move || {
            *lock(&transcriber) = None;
            Ok(())
        })
        .await?;
        info!(
            "Cloud model selected: {} (language: {})",
            model_id, language
        );
        return Ok(());
    }

    if !is_valid_language_code(&language) {
        return Err(CommandError::Transcription(format!(
            "Invalid language code: {}",
            language
        )));
    }
    if !is_model_language_supported(&model_id, &language) {
        return Err(CommandError::Transcription(format!(
            "Language '{}' is not supported by model '{}'",
            language, model_id
        )));
    }

    let model_path = downloader.get_model_path(&model_id);

    if !model_path.exists() {
        return Err(CommandError::Transcription(format!(
            "Model {} is not downloaded",
            model_id
        )));
    }

    // The language can change anywhere in the app, so fetch a missing TinyASR pack here too.
    if model_id == TINYASR_MODEL_ID {
        let app = app.clone();
        downloader
            .download_tinyasr(&language, move |progress| {
                let _ = app.emit("download-progress", progress);
            })
            .await
            .map_err(CommandError::Transcription)?;
    }

    // Loading takes seconds and the lock may be held by a running transcription.
    blocking(move || {
        let mut transcriber_guard = lock(&transcriber);
        if let Some(existing) = transcriber_guard.as_ref() {
            if existing.model_id() == model_id && existing.language() == language {
                debug!(
                    "Model already loaded: {} (language: {}) — skipping reload",
                    model_id, language
                );
                return Ok(());
            }
        }

        // Free the old model first so two large ones are never in memory together.
        *transcriber_guard = None;

        let mut new_transcriber =
            Transcriber::new(&model_id, &model_path.to_string_lossy(), &language)
                .map_err(CommandError::Transcription)?;

        if let Err(e) = new_transcriber.warm_up() {
            warn!(
                "Model warm-up failed (first dictation may be slower): {}",
                e
            );
        }

        *transcriber_guard = Some(new_transcriber);
        info!("Model loaded: {} (language: {})", model_id, language);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn unload_model(transcriber: State<'_, TranscriberState>) -> CommandResult<()> {
    let transcriber = transcriber.0.clone();
    blocking(move || {
        *lock(&transcriber) = None;
        info!("Model unloaded");
        Ok(())
    })
    .await
}

#[derive(serde::Serialize, Clone)]
pub struct LoadedModelInfo {
    model_id: String,
    language: String,
}

#[tauri::command]
pub async fn get_loaded_model(
    transcriber: State<'_, TranscriberState>,
) -> CommandResult<Option<LoadedModelInfo>> {
    let transcriber = transcriber.0.clone();
    blocking(move || {
        Ok(lock(&transcriber).as_ref().map(|t| LoadedModelInfo {
            model_id: t.model_id().to_string(),
            language: t.language().to_string(),
        }))
    })
    .await
}

/// Longest stretch handed to an engine at once. Keeps uploads under the 25 MB limit of the
/// Whisper-style cloud APIs and lets long files report progress and be cancelled.
const CHUNK_SAMPLES: usize = 16_000 * 60 * 5;
/// How far back from the end of a chunk to look for a pause to cut at.
const CUT_SEARCH_SAMPLES: usize = 16_000 * 20;
/// Anything shorter is an accidental tap of the hotkey, not speech.
const MIN_DICTATION_SAMPLES: usize = 16_000 / 4;

type SharedTranscriber = Arc<Mutex<Option<Transcriber>>>;

/// Lock without giving up after a panic elsewhere: every user replaces or re-reads the value.
pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> CommandResult<T> + Send + 'static,
) -> CommandResult<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|_| CommandError::Transcription("Transcription task panicked".to_string()))?
}

#[derive(serde::Serialize, Clone)]
pub struct DictationResult {
    pub(super) text: String,
    /// Length of the recording, not of the processing.
    pub(super) duration_ms: u64,
    /// Live dictation only: why it stopped before the end.
    pub(super) error: Option<String>,
}

impl DictationResult {
    fn new(text: String, duration_ms: u64) -> Self {
        Self {
            text,
            duration_ms,
            error: None,
        }
    }
}

pub(super) fn duration_ms(samples: usize) -> u64 {
    samples as u64 * 1000 / 16_000
}

/// Split long audio at the quietest moment near each chunk end.
pub fn split_at_pauses(samples: &[f32], chunk: usize, search: usize) -> Vec<&[f32]> {
    const FRAME: usize = 1_600; // 100 ms
    let mut chunks = Vec::new();
    let mut rest = samples;
    while rest.len() > chunk + search {
        let from = chunk.saturating_sub(search);
        let quietest = (from..chunk)
            .step_by(FRAME)
            .min_by(|&a, &b| {
                let energy = |start: usize| -> f32 {
                    rest[start..(start + FRAME).min(rest.len())]
                        .iter()
                        .map(|s| s * s)
                        .sum()
                };
                energy(a).total_cmp(&energy(b))
            })
            .unwrap_or(chunk);
        let (head, tail) = rest.split_at((quietest + FRAME / 2).max(1));
        chunks.push(head);
        rest = tail;
    }
    chunks.push(rest);
    chunks
}

/// Everything needed to turn audio into text.
#[derive(Clone)]
pub(super) struct Engine {
    pub(super) app: AppHandle,
    pub(super) db: Arc<Database>,
    pub(super) transcriber: SharedTranscriber,
    pub(super) downloader: Arc<ModelDownloader>,
}

impl Engine {
    pub(super) fn new(app: &AppHandle) -> Self {
        Self {
            app: app.clone(),
            db: app.state::<DbState>().0.clone(),
            transcriber: app.state::<TranscriberState>().0.clone(),
            downloader: app.state::<DownloaderState>().0.clone(),
        }
    }
}

/// Transcribe 16 kHz mono audio with whichever model is selected.
///
/// `cancelled` is checked between chunks; `on_progress` gets the finished fraction.
async fn transcribe_samples(
    engine: &Engine,
    samples: Vec<f32>,
    language: Option<&str>,
    enable_speaker_detection: bool,
    cancelled: Option<&AtomicBool>,
    on_progress: impl Fn(f32),
) -> CommandResult<String> {
    if is_silent(&samples) {
        return Ok(String::new());
    }

    let settings = engine.db.get_settings().map_err(CommandError::Database)?;
    let language = language.unwrap_or(&settings.language);
    let cloud = cloud_transcription::parse_cloud_model_id(&settings.selected_model_id);
    if cloud.is_none() && settings.selected_model_id.starts_with("cloud:") {
        return Err(CommandError::Transcription(
            "The selected cloud model is not valid. Please pick a model again.".to_string(),
        ));
    }

    // The model or language may have changed since the last load, or that load may have failed.
    if cloud.is_none() {
        ensure_model_loaded(
            &engine.app,
            &engine.transcriber,
            &engine.downloader,
            settings.selected_model_id.clone(),
            language.to_string(),
        )
        .await?;
    }

    // Speaker numbers restart with every request, so keep those in one piece.
    let labels_speakers = enable_speaker_detection
        && cloud.is_some_and(|(provider, _)| provider.eq_ignore_ascii_case("deepgram"));
    let chunks: Vec<Vec<f32>> = if labels_speakers {
        vec![samples]
    } else {
        split_at_pauses(&samples, CHUNK_SAMPLES, CUT_SEARCH_SAMPLES)
            .into_iter()
            .map(<[f32]>::to_vec)
            .collect()
    };

    let total = chunks.len();
    let mut parts: Vec<String> = Vec::with_capacity(total);
    for (index, chunk) in chunks.into_iter().enumerate() {
        if cancelled.is_some_and(|c| c.load(Ordering::SeqCst)) {
            return Err(CommandError::Transcription(CANCELLED.to_string()));
        }

        let text = if let Some((provider, model)) = cloud {
            let wav_bytes = cloud_transcription::encode_samples_to_wav(&chunk)
                .map_err(CommandError::Recording)?;
            cloud_transcription::transcribe_with_cloud(
                &engine.db,
                provider,
                model,
                wav_bytes,
                language,
                enable_speaker_detection,
            )
            .await
            .map_err(CommandError::Transcription)?
        } else {
            let transcriber = engine.transcriber.clone();
            blocking(move || match lock(&transcriber).as_mut() {
                Some(t) => t.transcribe(&chunk).map_err(CommandError::Transcription),
                None => Err(CommandError::Transcription("No model loaded".to_string())),
            })
            .await?
        };

        let text = text.trim();
        if !text.is_empty() {
            parts.push(text.to_string());
        }
        on_progress((index + 1) as f32 / total as f32);
    }

    Ok(parts.join(" "))
}

/// True when no part of the audio is louder than the noise floor of a muted microphone.
/// Whisper invents words such as "you" or "Thank you" when it is given silence.
fn is_silent(samples: &[f32]) -> bool {
    const FRAME: usize = 480; // 30 ms
    const THRESHOLD: f32 = 0.0008; // about -62 dBFS
    samples.chunks(FRAME).all(|frame| {
        let energy: f32 = frame.iter().map(|s| s * s).sum();
        (energy / frame.len() as f32).sqrt() < THRESHOLD
    })
}

const CANCELLED: &str = "Transcription cancelled";

/// Stop the recorder and take its audio, which is empty when the hotkey was only tapped.
fn take_recording(recorder: &Mutex<Option<AudioRecorder>>) -> CommandResult<Vec<f32>> {
    match lock(recorder).as_mut() {
        Some(rec) => match rec.stop_recording() {
            Err(e) if e == "No audio recorded" => Ok(Vec::new()),
            Err(e) => {
                error!("Failed to stop recording: {}", e);
                Err(CommandError::Recording(e))
            }
            Ok(samples) => Ok(samples),
        },
        None => Err(CommandError::Recording(
            "No recorder initialized".to_string(),
        )),
    }
}

#[tauri::command]
pub async fn transcribe_audio(
    app: AppHandle,
    license_manager: State<'_, LicenseManagerState>,
    audio_samples: Vec<f32>,
) -> CommandResult<String> {
    let engine = Engine::new(&app);
    crate::ensure_app_access_verified(&engine.db, &license_manager.0).await?;
    transcribe_samples(&engine, audio_samples, None, false, None, |_| {}).await
}

#[tauri::command]
pub async fn record_and_transcribe(
    app: AppHandle,
    license_manager: State<'_, LicenseManagerState>,
    recorder: State<'_, RecorderState>,
) -> CommandResult<DictationResult> {
    let engine = Engine::new(&app);
    let recorder = recorder.0.clone();

    // Release the microphone before anything that can fail or take time.
    let samples = blocking(move || take_recording(&recorder)).await?;
    crate::ensure_app_access_verified(&engine.db, &license_manager.0).await?;

    let duration_ms = duration_ms(samples.len());
    if samples.len() < MIN_DICTATION_SAMPLES {
        return Ok(DictationResult::new(String::new(), duration_ms));
    }
    let text =
        transcribe_samples(&engine, samples, None, false, None, |_| {}).await?;
    Ok(DictationResult::new(text, duration_ms))
}

#[tauri::command]
pub async fn translate_text(
    _db: State<'_, DbState>,
    app: AppHandle,
    text: String,
    source_language: String,
    target_language: String,
    api_key: Option<String>,
) -> CommandResult<String> {
    if text.trim().is_empty() {
        return Ok(String::new());
    }

    if source_language == target_language {
        return Ok(text);
    }

    let sanitized =
        crate::utils::sanitize_text(&text, 100_000).map_err(CommandError::PostProcessing)?;
    if sanitized.is_empty() {
        return Ok(String::new());
    }

    let _ = app.emit(
        "translation-status",
        serde_json::json!({
            "status": "translating",
            "source": source_language,
            "target": target_language,
        }),
    );

    let client = cloud_transcription::build_http_client(30).map_err(CommandError::Transcription)?;
    let result = crate::translation::translate(
        &client,
        &sanitized,
        &source_language,
        &target_language,
        api_key.as_deref(),
    )
    .await
    .map_err(CommandError::Transcription)?;

    let _ = app.emit(
        "translation-status",
        serde_json::json!({
            "status": "complete",
            "source": source_language,
            "target": target_language,
        }),
    );

    info!(
        "MyMemory translation completed: {} chars -> {} chars",
        sanitized.len(),
        result.len()
    );
    Ok(result)
}

#[tauri::command]
pub async fn record_and_translate(
    app: AppHandle,
    license_manager: State<'_, LicenseManagerState>,
    recorder: State<'_, RecorderState>,
    source_language: String,
    target_language: String,
    api_key: Option<String>,
) -> CommandResult<DictationResult> {
    let engine = Engine::new(&app);
    let recorder = recorder.0.clone();

    let samples = blocking(move || take_recording(&recorder)).await?;
    crate::ensure_app_access_verified(&engine.db, &license_manager.0).await?;

    let duration_ms = duration_ms(samples.len());
    if samples.len() < MIN_DICTATION_SAMPLES {
        return Ok(DictationResult::new(String::new(), duration_ms));
    }
    let mut text = transcribe_samples(
        &engine,
        samples,
        Some(&source_language),
        false,
        None,
        |_| {},
    )
    .await?;

    if text.is_empty() {
        return Ok(DictationResult::new(text, duration_ms));
    }

    if source_language != target_language {
        let _ = app.emit(
            "translation-status",
            serde_json::json!({
                "status": "translating",
                "source": source_language,
                "target": target_language,
            }),
        );

        text = crate::translation::translate(
            &cloud_transcription::build_http_client(30).map_err(CommandError::Transcription)?,
            &text,
            &source_language,
            &target_language,
            api_key.as_deref(),
        )
        .await
        .map_err(CommandError::Transcription)?;

        let _ = app.emit(
            "translation-status",
            serde_json::json!({
                "status": "complete",
                "source": source_language,
                "target": target_language,
            }),
        );
    }

    Ok(DictationResult::new(text, duration_ms))
}

/// Stop the running file, URL or batch transcription at the next chunk.
#[tauri::command]
pub fn cancel_transcription(cancel: State<TranscriptionCancelState>) {
    cancel.0.store(true, Ordering::SeqCst);
}

#[derive(serde::Serialize, Clone)]
struct TranscriptionProgress {
    /// Position of the file in the batch, starting at 0.
    index: usize,
    total: usize,
    name: String,
    /// Finished part of this file, 0 to 1.
    fraction: f32,
}

#[derive(serde::Serialize, Clone)]
pub struct FileTranscription {
    path: String,
    name: String,
    text: Option<String>,
    error: Option<String>,
}

fn load_audio_path(file_path: &str) -> Result<Vec<f32>, String> {
    let safe_path = crate::utils::canonicalize_existing_file_path(file_path)?;

    if !path_has_extension(&safe_path, AUDIO_FILE_EXTENSIONS) {
        return Err(
            "Unsupported format. Please use WAV, MP3, M4A, MP4, MOV, OGG, Opus, FLAC, AAC, WebM or MKV."
                .to_string(),
        );
    }

    let metadata =
        std::fs::metadata(&safe_path).map_err(|e| format!("Cannot read file: {}", e))?;
    if metadata.len() > MAX_MEDIA_BYTES {
        return Err("File too large. Maximum size is 500MB.".to_string());
    }

    read_audio_file(&safe_path).map_err(|e| format!("Failed to read audio file: {}", e))
}

fn file_name(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_string()
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn transcribe_file(
    app: AppHandle,
    license_manager: State<'_, LicenseManagerState>,
    rate_limiter: State<'_, TranscriptionRateLimiter>,
    cancel: State<'_, TranscriptionCancelState>,
    file_path: String,
) -> CommandResult<String> {
    let engine = Engine::new(&app);
    let cancel = cancel.0.clone();

    crate::ensure_app_access_verified(&engine.db, &license_manager.0).await?;

    if !rate_limiter.0.check("transcribe_file") {
        return Err(CommandError::Transcription(
            "Rate limit exceeded. Please wait before transcribing another file.".to_string(),
        ));
    }

    cancel.store(false, Ordering::SeqCst);
    let name = file_name(&file_path);
    let samples =
        blocking(move || load_audio_path(&file_path).map_err(CommandError::Transcription)).await?;

    transcribe_samples(
        &engine,
        samples,
        None,
        false,
        Some(&cancel),
        |fraction| {
            let _ = app.emit(
                "transcription-progress",
                TranscriptionProgress {
                    index: 0,
                    total: 1,
                    name: name.clone(),
                    fraction,
                },
            );
        },
    )
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn transcribe_url(
    app: AppHandle,
    db: State<'_, DbState>,
    license_manager: State<'_, LicenseManagerState>,
    rate_limiter: State<'_, TranscriptionRateLimiter>,
    cancel: State<'_, TranscriptionCancelState>,
    url: String,
    enable_speaker_detection: bool,
) -> CommandResult<String> {
    let db = db.0.clone();
    let license_manager = license_manager.0.clone();
    let engine = Engine::new(&app);
    let rate_limiter = rate_limiter.0.clone();
    let cancel = cancel.0.clone();
    cancel.store(false, Ordering::SeqCst);

    crate::ensure_app_access_verified(&db, &license_manager).await?;

    if !rate_limiter.check("transcribe_url") {
        return Err(CommandError::Transcription(
            "Rate limit exceeded. Please wait before transcribing another URL.".to_string(),
        ));
    }

    let safe_url = sanitize_url(&url).map_err(CommandError::Transcription)?;
    crate::utils::validate_url_host(&safe_url)
        .await
        .map_err(CommandError::Transcription)?;
    let settings = db.get_settings().map_err(CommandError::Database)?;

    if let Some((provider, model)) =
        cloud_transcription::parse_cloud_model_id(&settings.selected_model_id)
    {
        // Deepgram can fetch a media file itself, but not a YouTube page.
        if provider.eq_ignore_ascii_case("deepgram") && !crate::utils::is_youtube_url(&safe_url) {
            let text = cloud_transcription::transcribe_with_cloud_url(
                &db,
                cloud_transcription::CloudTranscriptionUrlOptions {
                    provider: provider.to_string(),
                    model: model.to_string(),
                    url: safe_url.clone(),
                    language: settings.language.clone(),
                    enable_speaker_detection,
                },
            )
            .await
            .map_err(CommandError::Transcription)?;

            return Ok(text);
        }
    }

    let temp_path = if crate::utils::is_youtube_url(&safe_url) {
        extract_youtube_audio(&app, &safe_url)
            .await
            .map_err(CommandError::Transcription)?
    } else {
        download_url_to_temp(&app, &safe_url)
            .await
            .map_err(CommandError::Transcription)?
    };

    let samples = blocking(move || {
        let samples = read_audio_file(&temp_path);
        let _ = std::fs::remove_file(&temp_path);
        samples.map_err(|e| {
            CommandError::Transcription(format!(
                "Could not read the audio at that address: {}. Links must point straight to an audio \
                 or video file, or to a YouTube video.",
                e
            ))
        })
    })
    .await?;

    transcribe_samples(
        &engine,
        samples,
        None,
        enable_speaker_detection,
        Some(&cancel),
        |_| {},
    )
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn transcribe_files_batch(
    app: AppHandle,
    license_manager: State<'_, LicenseManagerState>,
    rate_limiter: State<'_, TranscriptionRateLimiter>,
    cancel: State<'_, TranscriptionCancelState>,
    file_paths: Vec<String>,
) -> CommandResult<Vec<FileTranscription>> {
    let engine = Engine::new(&app);
    let cancel = cancel.0.clone();

    crate::ensure_app_access_verified(&engine.db, &license_manager.0).await?;

    if file_paths.is_empty() {
        return Ok(Vec::new());
    }

    if !rate_limiter.0.check("transcribe_files_batch") {
        return Err(CommandError::Transcription(
            "Rate limit exceeded. Please wait before transcribing again.".to_string(),
        ));
    }

    cancel.store(false, Ordering::SeqCst);
    let total = file_paths.len();
    let mut results = Vec::with_capacity(total);

    // One bad file must not cost the others their result.
    for (index, path) in file_paths.into_iter().enumerate() {
        let name = file_name(&path);
        let report = |fraction: f32| {
            let _ = app.emit(
                "transcription-progress",
                TranscriptionProgress {
                    index,
                    total,
                    name: name.clone(),
                    fraction,
                },
            );
        };
        report(0.0);

        let outcome = if cancel.load(Ordering::SeqCst) {
            Err(CommandError::Transcription(CANCELLED.to_string()))
        } else {
            let source = path.clone();
            match blocking(move || load_audio_path(&source).map_err(CommandError::Transcription))
                .await
            {
                Ok(samples) => {
                    transcribe_samples(
                        &engine,
                        samples,
                        None,
                        false,
                        Some(&cancel),
                        report,
                    )
                    .await
                }
                Err(e) => Err(e),
            }
        };

        let (text, error) = match outcome {
            Ok(text) => (Some(text), None),
            Err(e) => {
                warn!("Could not transcribe {}: {}", name, e);
                let message = match e {
                    CommandError::Transcription(message) => message,
                    other => other.to_string(),
                };
                (None, Some(message))
            }
        };
        results.push(FileTranscription {
            path,
            name,
            text,
            error,
        });
    }

    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn long_audio_is_cut_in_the_pause() {
        // 10 s of tone with one silent second at 3.5 s, cut around 4 s looking back 2 s.
        let mut samples = vec![0.5f32; 160_000];
        samples[56_000..72_000].fill(0.0);
        let chunks = split_at_pauses(&samples, 64_000, 32_000);

        assert_eq!(chunks.iter().map(|c| c.len()).sum::<usize>(), samples.len());
        assert!((56_000..72_000).contains(&chunks[0].len()), "{}", chunks[0].len());
        assert!(chunks.iter().all(|c| c.len() <= 96_000));
    }

    #[test]
    fn muted_microphone_is_silence_but_a_quiet_voice_is_not() {
        let hiss: Vec<f32> = (0..16_000).map(|i| if i % 2 == 0 { 0.0003 } else { -0.0003 }).collect();
        assert!(is_silent(&hiss));
        assert!(is_silent(&[]));
        let mut quiet_word = hiss;
        for (i, s) in quiet_word[8_000..10_000].iter_mut().enumerate() {
            *s = 0.005 * (i as f32 * 0.2).sin();
        }
        assert!(!is_silent(&quiet_word));
    }

    #[test]
    fn short_audio_stays_in_one_piece() {
        assert_eq!(split_at_pauses(&[0.1; 1000], 64_000, 32_000).len(), 1);
        assert_eq!(split_at_pauses(&[], 64_000, 32_000).len(), 1);
    }

    #[test]
    fn file_names_from_windows_and_unix_paths() {
        assert_eq!(file_name("C:\\Users\\me\\Voice 1.m4a"), "Voice 1.m4a");
        assert_eq!(file_name("/home/me/a.ogg"), "a.ogg");
    }
}
