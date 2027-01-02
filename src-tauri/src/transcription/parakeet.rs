//! NVIDIA's Parakeet and the models made from it.

use super::onnx::{best, failed, Pieces};
use ort::session::{Session, SessionInputValue};
use ort::value::{DynValue, Tensor};
use std::path::Path;
use transcribe_rs::onnx::session::create_session;
use transcribe_rs::{set_ort_accelerator, OrtAccelerator};

pub fn configure_ort_acceleration() {
    let accelerator = std::env::var("WHISPRTYPR_ORT_ACCELERATOR")
        .ok()
        .and_then(|value| value.parse::<OrtAccelerator>().ok())
        .unwrap_or_else(default_ort_accelerator);

    set_ort_accelerator(accelerator);
    log::info!(
        "Using ONNX Runtime accelerator preference: {} (compiled: {:?})",
        accelerator,
        OrtAccelerator::available()
    );
}

fn default_ort_accelerator() -> OrtAccelerator {
    #[cfg(target_os = "windows")]
    {
        OrtAccelerator::DirectMl
    }

    #[cfg(target_os = "macos")]
    {
        OrtAccelerator::CoreMl
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        OrtAccelerator::Auto
    }
}

/// Silence before the first word, which these models want to hear.
const LEAD: usize = 16_000 / 4;
/// Pieces that can belong to one moment.
const MAX_PER_STEP: usize = 10;

pub struct ParakeetTranscriber {
    features: Session,
    encoder: Session,
    decoder: Session,
    vocab: Vec<String>,
    blank: usize,
    pub(crate) language: String,
    pub(crate) model_id: String,
}

impl ParakeetTranscriber {
    pub fn new(model_id: &str, model_path: &str, language: &str) -> Result<Self, String> {
        configure_ort_acceleration();
        let dir = Path::new(model_path);
        // Ultra comes in a format that graphics cards do not take.
        let ultra = model_id == "parakeet-ultra";
        let load = |file: &str| {
            if ultra {
                return super::onnx::load(dir, file);
            }
            create_session(&dir.join(file)).map_err(|e| format!("Failed to load {file}: {e}"))
        };
        let vocab: Vec<String> = std::fs::read_to_string(dir.join("vocab.txt"))
            .map_err(|e| format!("Failed to read the vocabulary: {e}"))?
            .lines()
            .map(|line| line.rsplit_once(' ').map_or(line, |(piece, _)| piece).to_string())
            .collect();
        let blank = vocab.iter().position(|piece| piece == "<blk>").ok_or("The vocabulary is damaged")?;
        Ok(Self {
            features: load("nemo128.onnx")?,
            encoder: load(if ultra { "encoder-model.onnx" } else { "encoder-model.int8.onnx" })?,
            decoder: load(if ultra { "decoder_joint-model.onnx" } else { "decoder_joint-model.int8.onnx" })?,
            vocab,
            blank,
            language: language.to_string(),
            model_id: model_id.to_string(),
        })
    }

    pub fn transcribe(&mut self, audio_samples: &[f32]) -> Result<String, String> {
        super::in_pieces(audio_samples, |piece| self.transcribe_piece(piece))
    }

    fn transcribe_piece(&mut self, samples: &[f32]) -> Result<String, String> {
        let missing = || "The speech model has an unknown layout".to_string();
        let mut audio = vec![0f32; LEAD];
        audio.extend_from_slice(samples);
        let length = audio.len();
        let mut sound = self
            .features
            .run(ort::inputs![
                "waveforms" => Tensor::from_array(([1, length], audio)).map_err(failed)?,
                "waveforms_lens" => Tensor::from_array(([1usize], vec![length as i64])).map_err(failed)?,
            ])
            .map_err(failed)?;
        let features = sound.remove("features").ok_or_else(missing)?;
        let features_len = sound.remove("features_lens").ok_or_else(missing)?;
        let heard = self
            .encoder
            .run(ort::inputs!["audio_signal" => features, "length" => features_len])
            .map_err(failed)?;
        let (shape, encoded) = heard["outputs"].try_extract_tensor::<f32>().map_err(failed)?;
        let (width, steps) = (shape[1] as usize, shape[2] as usize);
        let end = heard["encoded_lengths"].try_extract_tensor::<i64>().map_err(failed)?.1[0] as usize;

        let state = || Tensor::from_array(([2usize, 1, 640], vec![0f32; 2 * 640])).map_err(failed);
        let (mut state1, mut state2): (DynValue, DynValue) = (state()?.into_dyn(), state()?.into_dyn());
        let mut last = self.blank as i32;
        let mut pieces = Pieces::default();
        let (mut step, mut here) = (0, 0);
        while step < end.min(steps) {
            let moment: Vec<f32> = (0..width).map(|i| encoded[i * steps + step]).collect();
            let inputs: Vec<(&str, SessionInputValue)> = vec![
                ("encoder_outputs", Tensor::from_array(([1, width, 1], moment)).map_err(failed)?.into()),
                ("targets", Tensor::from_array(([1usize, 1], vec![last])).map_err(failed)?.into()),
                ("target_length", Tensor::from_array(([1usize], vec![1i32])).map_err(failed)?.into()),
                ("input_states_1", (&state1).into()),
                ("input_states_2", (&state2).into()),
            ];
            let mut outputs = self.decoder.run(inputs).map_err(failed)?;
            let (token, duration) = {
                let scores = outputs["outputs"].try_extract_tensor::<f32>().map_err(failed)?.1;
                let (words, durations) = scores.split_at_checked(self.vocab.len()).ok_or_else(missing)?;
                (best(words), best(durations))
            };
            if token != self.blank {
                state1 = outputs.remove("output_states_1").ok_or_else(missing)?;
                state2 = outputs.remove("output_states_2").ok_or_else(missing)?;
                last = token as i32;
                here += 1;
                if let Some(piece) = self.vocab.get(token).filter(|piece| !(piece.starts_with("<|") || *piece == "<unk>")) {
                    pieces.push(piece);
                }
            }
            (step, here) = next_step(step, here, duration, token == self.blank);
        }
        Ok(pieces.text())
    }

    pub fn set_language(&mut self, language: &str) {
        self.language = language.to_string();
    }
}

/// These models say with every piece how much of the sound it covers. Without that they hear the
/// same sound again, drop marks, and sometimes get lost in a loop.
fn next_step(step: usize, here: usize, duration: usize, blank: bool) -> (usize, usize) {
    match duration {
        0 if blank || here >= MAX_PER_STEP => (step + 1, 0),
        0 => (step, here),
        _ => (step + duration, 0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_always_gets_to_the_end() {
        assert_eq!(next_step(5, 1, 3, false), (8, 0));
        assert_eq!(next_step(5, 1, 0, false), (5, 1), "another piece of the same moment");
        assert_eq!(next_step(5, 0, 0, true), (6, 0));
        assert_eq!(next_step(5, MAX_PER_STEP, 0, false), (6, 0));
    }
}
