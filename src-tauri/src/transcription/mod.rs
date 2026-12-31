pub mod cohere;
pub mod models;
pub mod parakeet;
pub mod qwen3;
pub mod tinyasr;
pub mod whisper;

pub use cohere::CohereTranscriber;
pub use models::{
    get_directory_files, get_file_sha256, get_model_filename, get_model_url, get_parakeet_files,
    get_qwen3_asr_files, get_weight_sizes, ParakeetFile, LOCAL_MODEL_IDS,
};
pub use parakeet::configure_ort_acceleration;
pub use parakeet::ParakeetTranscriber;
pub use qwen3::qwen3_language_name;
pub use tinyasr::{
    tinyasr_languages, tinyasr_pack, tinyasr_pack_filename, TinyAsrTranscriber, TINYASR_BASE_URL,
    TINYASR_DEFAULT_LANGUAGE, TINYASR_MODEL_ID, TINYASR_VAD_FILE,
};
pub use whisper::WhisperTranscriber;

use qwen3::Qwen3AsrTranscriber;

/// Pieces of 12 to 28 seconds: long enough to hold a pause between two sentences.
const PIECE_SAMPLES: usize = 16_000 * 28;
const PIECE_SEARCH: usize = 16_000 * 16;
const LAST_PIECE: usize = 16_000 * 29;

/// Transcribe long audio piece by piece, cut at pauses.
///
/// The models are trained on up to 30 seconds. Given more, Parakeet and Whisper skip whole
/// sentences, and Qwen3 and Cohere stop after a number of words.
fn in_pieces(
    audio_samples: &[f32],
    mut transcribe: impl FnMut(&[f32]) -> Result<String, String>,
) -> Result<String, String> {
    if audio_samples.is_empty() {
        return Err("No audio samples to transcribe".to_string());
    }
    let mut parts: Vec<String> = Vec::new();
    for piece in crate::utils::split_at_pauses(audio_samples, PIECE_SAMPLES, PIECE_SEARCH, LAST_PIECE) {
        if crate::utils::is_silent(piece) {
            continue;
        }
        let text = transcribe(piece)?;
        if !text.trim().is_empty() {
            parts.push(text.trim().to_string());
        }
    }
    Ok(parts.join(" "))
}

pub enum Transcriber {
    Whisper(WhisperTranscriber),
    Parakeet(ParakeetTranscriber),
    Qwen3Asr(Box<Qwen3AsrTranscriber>),
    TinyAsr(Box<TinyAsrTranscriber>),
    Cohere(Box<CohereTranscriber>),
}

impl Transcriber {
    pub fn new(model_id: &str, model_path: &str, language: &str) -> Result<Self, String> {
        if model_id.starts_with("qwen3-asr-") {
            Ok(Self::Qwen3Asr(Box::new(Qwen3AsrTranscriber::new(
                model_id, model_path, language,
            )?)))
        } else if model_id == TINYASR_MODEL_ID {
            Ok(Self::TinyAsr(Box::new(TinyAsrTranscriber::new(
                model_id, model_path, language,
            )?)))
        } else if model_id.starts_with("cohere-") {
            Ok(Self::Cohere(Box::new(CohereTranscriber::new(
                model_id, model_path, language,
            )?)))
        } else if model_id.starts_with("parakeet-") {
            Ok(Self::Parakeet(ParakeetTranscriber::new(
                model_id, model_path, language,
            )?))
        } else {
            Ok(Self::Whisper(WhisperTranscriber::new(
                model_id, model_path, language,
            )?))
        }
    }

    pub fn transcribe(&mut self, audio_samples: &[f32]) -> Result<String, String> {
        match self {
            Self::Whisper(transcriber) => transcriber.transcribe(audio_samples),
            Self::Parakeet(transcriber) => transcriber.transcribe(audio_samples),
            Self::Qwen3Asr(transcriber) => transcriber.transcribe(audio_samples),
            Self::TinyAsr(transcriber) => transcriber.transcribe(audio_samples),
            Self::Cohere(transcriber) => transcriber.transcribe(audio_samples),
        }
    }

    /// For a phrase that is still being spoken: same words, sooner where the engine allows it.
    pub fn transcribe_live(&mut self, audio_samples: &[f32]) -> Result<String, String> {
        match self {
            Self::Whisper(transcriber) => transcriber.transcribe_live(audio_samples),
            _ => self.transcribe(audio_samples),
        }
    }

    pub fn warm_up(&mut self) -> Result<(), String> {
        let dummy: Vec<f32> = vec![0.0; 16_000];
        match self {
            Self::Whisper(transcriber) => transcriber.transcribe(&dummy).map(|_| ()),
            Self::Parakeet(transcriber) => transcriber.transcribe(&dummy).map(|_| ()),
            Self::Qwen3Asr(transcriber) => transcriber.transcribe(&dummy).map(|_| ()),
            Self::TinyAsr(transcriber) => transcriber.transcribe(&dummy).map(|_| ()),
            Self::Cohere(transcriber) => transcriber.transcribe(&dummy).map(|_| ()),
        }
    }

    pub fn set_language(&mut self, language: &str) {
        match self {
            Self::Whisper(transcriber) => transcriber.set_language(language),
            Self::Parakeet(transcriber) => transcriber.set_language(language),
            Self::Qwen3Asr(transcriber) => transcriber.set_language(language),
            Self::TinyAsr(transcriber) => transcriber.set_language(language),
            Self::Cohere(transcriber) => transcriber.set_language(language),
        }
    }

    pub fn language(&self) -> &str {
        match self {
            Self::Whisper(t) => &t.language,
            Self::Parakeet(t) => &t.language,
            Self::Qwen3Asr(t) => &t.language,
            Self::TinyAsr(t) => &t.language,
            Self::Cohere(t) => &t.language,
        }
    }

    pub fn model_id(&self) -> &str {
        match self {
            Self::Whisper(t) => &t.model_id,
            Self::Parakeet(t) => &t.model_id,
            Self::Qwen3Asr(t) => &t.model_id,
            Self::TinyAsr(t) => &t.model_id,
            Self::Cohere(t) => &t.model_id,
        }
    }
}
