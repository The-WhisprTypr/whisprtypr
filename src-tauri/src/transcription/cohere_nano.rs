//! Cohere Transcribe 2 Nano (Apache 2.0): an encoder that takes the sound as it is, and a small
//! decoder that writes one piece of a word after another.

use super::onnx::{best, failed, load, Pieces};
use ort::session::{Session, SessionInputValue};
use ort::value::{DynValue, Tensor};
use std::path::Path;

/// Pieces per second of speech. More is a loop.
const MAX_PER_SECOND: usize = 14;

pub struct CohereNanoTranscriber {
    encoder: Session,
    decoder: Session,
    vocab: Vec<String>,
    pub(crate) language: String,
    pub(crate) model_id: String,
}

impl CohereNanoTranscriber {
    pub fn new(model_id: &str, model_path: &str, language: &str) -> Result<Self, String> {
        let dir = Path::new(model_path);
        let vocab = std::fs::read_to_string(dir.join("vocab.txt"))
            .map_err(|e| format!("Failed to read the vocabulary: {e}"))?
            .lines()
            .map(|line| line.split_once('\t').map_or("", |(_, piece)| piece).to_string())
            .collect();
        Ok(Self {
            encoder: load(dir, "encoder.int8.onnx")?,
            decoder: load(dir, "decoder.int8.onnx")?,
            vocab,
            language: language.to_string(),
            model_id: model_id.to_string(),
        })
    }

    pub fn set_language(&mut self, language: &str) {
        self.language = language.to_string();
    }

    pub fn transcribe(&mut self, audio_samples: &[f32]) -> Result<String, String> {
        super::in_pieces(audio_samples, |piece| self.transcribe_piece(piece))
    }

    fn token(&self, piece: &str) -> Result<i64, String> {
        self.vocab
            .iter()
            .position(|p| p == piece)
            .map(|id| id as i64)
            .ok_or_else(|| format!("This model does not know {piece}"))
    }

    fn transcribe_piece(&mut self, samples: &[f32]) -> Result<String, String> {
        let language = format!("<|{}|>", self.language);
        let mut next = ["▁", "<|startofcontext|>", "<|startoftranscript|>", "<|pnc|>", "<|verbatim|>", &language]
            .iter()
            .map(|piece| self.token(piece))
            .collect::<Result<Vec<_>, _>>()?;
        let end = self.token("<|endoftext|>")? as usize;

        let wav = Tensor::from_array(([1, samples.len()], samples.to_vec())).map_err(failed)?;
        let mut heard = self.encoder.run(ort::inputs!["wav" => wav]).map_err(failed)?;
        let missing = || "The speech model has an unknown layout".to_string();
        let keys: DynValue = heard.remove("cross_k").ok_or_else(missing)?;
        let values: DynValue = heard.remove("cross_v").ok_or_else(missing)?;
        drop(heard);

        // One empty place, which the model ignores.
        let empty = || Tensor::from_array(([4usize, 1, 4, 1, 128], vec![0f32; 4 * 4 * 128])).map_err(failed);
        let (mut past_keys, mut past_values): (DynValue, DynValue) = (empty()?.into_dyn(), empty()?.into_dyn());
        let mut seen = 0i64;
        let mut pieces = Pieces::default();
        for _ in 0..samples.len() / 16_000 * MAX_PER_SECOND + 24 {
            let count = next.len();
            let inputs: Vec<(&str, SessionInputValue)> = vec![
                ("tokens", Tensor::from_array(([1, count], next)).map_err(failed)?.into()),
                ("offset", Tensor::from_array(([0usize; 0], vec![seen])).map_err(failed)?.into()),
                ("self_k", past_keys.into()),
                ("self_v", past_values.into()),
                ("cross_k", (&keys).into()),
                ("cross_v", (&values).into()),
            ];
            let mut outputs = self.decoder.run(inputs).map_err(failed)?;
            let token = best(outputs["logits"].try_extract_tensor::<f32>().map_err(failed)?.1);
            past_keys = outputs.remove("new_self_k").ok_or_else(missing)?;
            past_values = outputs.remove("new_self_v").ok_or_else(missing)?;
            if token == end {
                break;
            }
            if let Some(piece) = self.vocab.get(token).filter(|piece| !piece.starts_with("<|")) {
                pieces.push(piece);
            }
            seen += count as i64;
            next = vec![token as i64];
        }
        Ok(pieces.text())
    }
}
