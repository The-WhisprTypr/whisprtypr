use std::path::Path;
use transcribe_rs::onnx::cohere::{CohereModel, CohereParams};
use transcribe_rs::onnx::Quantization;

pub struct CohereTranscriber {
    pub(crate) model: CohereModel,
    pub(crate) language: String,
    pub(crate) model_id: String,
}

impl CohereTranscriber {
    pub fn new(model_id: &str, model_path: &str, language: &str) -> Result<Self, String> {
        super::configure_ort_acceleration();
        let model = CohereModel::load(Path::new(model_path), &Quantization::Int8)
            .map_err(|e| format!("Failed to load Cohere Transcribe: {}", e))?;
        Ok(Self {
            model,
            language: language.to_string(),
            model_id: model_id.to_string(),
        })
    }

    pub fn transcribe(&mut self, audio_samples: &[f32]) -> Result<String, String> {
        let params = CohereParams {
            language: Some(self.language.clone()),
            ..Default::default()
        };
        super::in_pieces(audio_samples, |piece| {
            self.model
                .transcribe_with(piece, &params)
                .map(|result| result.text)
                .map_err(|e| format!("Cohere transcription failed: {}", e))
        })
    }

    pub fn set_language(&mut self, language: &str) {
        self.language = language.to_string();
    }
}
