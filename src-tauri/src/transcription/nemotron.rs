//! NVIDIA Nemotron 3.5 ASR (OpenMDW 1.1), made for speech that is still going on: it hears 0.56
//! seconds at a time and remembers what came before.

use super::onnx::{best, failed, load, Pieces};
use ort::session::{Session, SessionInputValue};
use ort::value::{DynValue, Tensor};
use rustfft::{num_complex::Complex, FftPlanner};
use std::path::Path;

const MELS: usize = 128;
const FFT: usize = 512;
const WINDOW: usize = 400;
const HOP: usize = 160;
/// Frames of sound per step, and the ones before them that it wants to hear again.
const STEP: usize = 56;
const BEFORE: usize = 9;
/// Also the token it starts with.
const BLANK: usize = 13_087;
/// It holds back the last words until it hears that nothing follows.
const SILENCE_AFTER: usize = 16_000 * 3 / 4;
/// "auto" in the model's list of languages.
const ANY_LANGUAGE: i64 = 101;

fn language_number(language: &str) -> i64 {
    match language {
        "en" => 0,
        "es" => 2,
        "zh" => 4,
        "hi" => 6,
        "ar" => 7,
        "fr" => 8,
        "de" => 9,
        "ja" => 10,
        "ru" => 11,
        "pt" => 12,
        "ko" => 14,
        "it" => 15,
        "nl" => 16,
        "pl" => 17,
        "tr" => 18,
        "uk" => 19,
        "ro" => 20,
        "el" => 21,
        "cs" => 22,
        "hu" => 23,
        "sv" => 24,
        "da" => 25,
        "fi" => 26,
        "no" => 103,
        "sk" => 28,
        "hr" => 29,
        "bg" => 30,
        "lt" => 31,
        "vi" => 33,
        "et" => 60,
        "lv" => 61,
        "sl" => 62,
        _ => ANY_LANGUAGE,
    }
}

pub struct NemotronTranscriber {
    encoder: Session,
    decoder: Session,
    vocab: Vec<String>,
    mel: Mel,
    pub(crate) language: String,
    pub(crate) model_id: String,
}

impl NemotronTranscriber {
    pub fn new(model_id: &str, model_path: &str, language: &str) -> Result<Self, String> {
        let dir = Path::new(model_path);
        let tokenizer = std::fs::read(dir.join("tokenizer.model")).map_err(|e| format!("Failed to read the vocabulary: {e}"))?;
        let vocab = sentencepiece_pieces(&tokenizer);
        if vocab.len() != BLANK {
            return Err(format!("The vocabulary is damaged: {} of {BLANK} pieces", vocab.len()));
        }
        Ok(Self {
            encoder: load(dir, "encoder.int8.onnx")?,
            decoder: load(dir, "decoder_joint.int8.onnx")?,
            vocab,
            mel: Mel::new(),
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

    fn transcribe_piece(&mut self, samples: &[f32]) -> Result<String, String> {
        let missing = || "The speech model has an unknown layout".to_string();
        let zeros = |shape: [usize; 4]| Tensor::from_array((shape, vec![0f32; shape.iter().product()])).map_err(failed);
        let state = || Tensor::from_array(([2usize, 1, 640], vec![0f32; 2 * 640])).map_err(failed);

        let mut padded = samples.to_vec();
        padded.resize(samples.len() + SILENCE_AFTER, 0.0);
        let frames = self.mel.frames(&padded);
        let silent = vec![quiet(); MELS];

        let mut channel: DynValue = zeros([24, 1, 56, 1024])?.into_dyn();
        let mut time: DynValue = zeros([24, 1, 1024, 8])?.into_dyn();
        let mut channel_len: DynValue = Tensor::from_array(([1usize], vec![0i64])).map_err(failed)?.into_dyn();
        let (mut state1, mut state2): (DynValue, DynValue) = (state()?.into_dyn(), state()?.into_dyn());
        let mut last = BLANK as i32;
        let mut pieces = Pieces::default();

        for start in (0..frames.len()).step_by(STEP) {
            let length = BEFORE + STEP;
            // Band after band, as the model wants it.
            let mut signal = vec![0f32; MELS * length];
            for place in 0..length {
                let frame = match (start + place).checked_sub(BEFORE) {
                    Some(at) => frames.get(at).unwrap_or(&silent),
                    None => continue, // Nothing came before the first step.
                };
                for (band, value) in frame.iter().enumerate() {
                    signal[band * length + place] = *value;
                }
            }
            let inputs: Vec<(&str, SessionInputValue)> = vec![
                ("processed_signal", Tensor::from_array(([1, MELS, length], signal)).map_err(failed)?.into()),
                ("processed_signal_length", Tensor::from_array(([1usize], vec![length as i64])).map_err(failed)?.into()),
                ("cache_last_channel", channel.into()),
                ("cache_last_time", time.into()),
                ("cache_last_channel_len", channel_len.into()),
                ("prompt_index", Tensor::from_array(([1usize], vec![language_number(&self.language)])).map_err(failed)?.into()),
            ];
            let mut heard = self.encoder.run(inputs).map_err(failed)?;
            channel = heard.remove("cache_last_channel_next").ok_or_else(missing)?;
            time = heard.remove("cache_last_time_next").ok_or_else(missing)?;
            channel_len = heard.remove("cache_last_channel_len_next").ok_or_else(missing)?;
            let (shape, encoded) = heard["encoded"].try_extract_tensor::<f32>().map_err(failed)?;
            let (width, steps) = (shape[1] as usize, shape[2] as usize);

            for step in 0..steps {
                let sound: Vec<f32> = (0..width).map(|i| encoded[i * steps + step]).collect();
                // Several pieces can belong to one moment, but not endlessly many.
                for _ in 0..10 {
                    let inputs: Vec<(&str, SessionInputValue)> = vec![
                        ("encoder_outputs", Tensor::from_array(([1, width, 1], sound.clone())).map_err(failed)?.into()),
                        ("targets", Tensor::from_array(([1usize, 1], vec![last])).map_err(failed)?.into()),
                        ("target_length", Tensor::from_array(([1usize], vec![1i32])).map_err(failed)?.into()),
                        ("input_states_1", (&state1).into()),
                        ("input_states_2", (&state2).into()),
                    ];
                    let mut outputs = self.decoder.run(inputs).map_err(failed)?;
                    let token = {
                        let scores = outputs["outputs"].try_extract_tensor::<f32>().map_err(failed)?.1;
                        best(&scores[scores.len().saturating_sub(BLANK + 1)..])
                    };
                    if token == BLANK {
                        break;
                    }
                    state1 = outputs.remove("output_states_1").ok_or_else(missing)?;
                    state2 = outputs.remove("output_states_2").ok_or_else(missing)?;
                    last = token as i32;
                    // It also names the language after a sentence: "<en-US>".
                    if let Some(piece) = self.vocab.get(token).filter(|piece| !is_tag(piece)) {
                        pieces.push(piece);
                    }
                }
            }
        }
        Ok(tidy(&pieces.text()))
    }
}

fn is_tag(piece: &str) -> bool {
    piece.len() > 2 && piece.starts_with('<') && piece.ends_with('>') && !piece.starts_with("<0x")
}

/// One space between words, and a capital at the start, which it sometimes forgets.
fn tidy(text: &str) -> String {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |first| first.to_uppercase().chain(chars).collect())
}

/// The pieces in a SentencePiece file, which is a protobuf: field 1 is a piece, and its field 1
/// the text.
fn sentencepiece_pieces(file: &[u8]) -> Vec<String> {
    let mut pieces = Vec::new();
    for (field, content) in Fields(file) {
        if field == 1 {
            let text = Fields(content).find(|(field, _)| *field == 1).map_or(&[][..], |(_, text)| text);
            pieces.push(String::from_utf8_lossy(text).into_owned());
        }
    }
    pieces
}

/// The fields of a protobuf message. Numbers come without content.
struct Fields<'a>(&'a [u8]);

impl<'a> Fields<'a> {
    fn number(&mut self) -> Option<u64> {
        let mut number = 0u64;
        for shift in (0..64).step_by(7) {
            let (byte, rest) = self.0.split_first()?;
            self.0 = rest;
            number |= u64::from(byte & 127) << shift;
            if byte & 128 == 0 {
                return Some(number);
            }
        }
        None
    }

    fn take(&mut self, count: usize) -> Option<&'a [u8]> {
        let (content, rest) = (self.0.get(..count)?, self.0.get(count..)?);
        self.0 = rest;
        Some(content)
    }
}

impl<'a> Iterator for Fields<'a> {
    type Item = (u64, &'a [u8]);

    fn next(&mut self) -> Option<Self::Item> {
        let key = self.number()?;
        let content = match key & 7 {
            0 => self.number().map(|_| &[][..]),
            1 => self.take(8),
            2 => self.number().and_then(|length| self.take(length as usize)),
            5 => self.take(4),
            _ => None,
        }?;
        Some((key >> 3, content))
    }
}

/// Sound as NVIDIA's models want it: how loud each of 128 bands is, every 10 ms.
struct Mel {
    window: Vec<f32>,
    /// For each band: the first frequency and the weights from there.
    bands: Vec<(usize, Vec<f32>)>,
    fft: std::sync::Arc<dyn rustfft::Fft<f32>>,
}

fn quiet() -> f32 {
    2f32.powi(-24).ln()
}

impl Mel {
    fn new() -> Self {
        // Slaney's scale: even up to 1000 Hz, then logarithmic.
        let step = (6.4f64).ln() / 27.0;
        let to_mel = |hz: f64| if hz < 1000.0 { hz * 3.0 / 200.0 } else { 15.0 + (hz / 1000.0).ln() / step };
        let to_hz = |mel: f64| if mel < 15.0 { mel * 200.0 / 3.0 } else { 1000.0 * ((mel - 15.0) * step).exp() };
        let edges: Vec<f64> = (0..MELS + 2).map(|i| to_hz(to_mel(8000.0) * i as f64 / (MELS + 1) as f64)).collect();
        let bands = edges
            .windows(3)
            .map(|edge| {
                let weights: Vec<f32> = (0..=FFT / 2)
                    .map(|bin| {
                        let hz = bin as f64 * 16_000.0 / FFT as f64;
                        let rise = (hz - edge[0]) / (edge[1] - edge[0]);
                        let fall = (edge[2] - hz) / (edge[2] - edge[1]);
                        (rise.min(fall).max(0.0) * 2.0 / (edge[2] - edge[0])) as f32
                    })
                    .collect();
                let first = weights.iter().position(|w| *w > 0.0).unwrap_or(0);
                let end = weights.iter().rposition(|w| *w > 0.0).map_or(first, |i| i + 1);
                (first, weights[first..end].to_vec())
            })
            .collect();
        let window = (0..WINDOW)
            .map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / (WINDOW - 1) as f32).cos())
            .collect();
        Self { window, bands, fft: FftPlanner::new().plan_fft_forward(FFT) }
    }

    fn frames(&self, samples: &[f32]) -> Vec<Vec<f32>> {
        // Brings out the high sounds.
        let sharp = |i: usize| samples[i] - if i > 0 { 0.97 * samples[i - 1] } else { 0.0 };
        let mut buffer = vec![Complex::new(0f32, 0.0); FFT];
        (0..samples.len() / HOP + 1)
            .map(|frame| {
                buffer.fill(Complex::new(0.0, 0.0));
                for (i, weight) in self.window.iter().enumerate() {
                    // The window is centred on the frame.
                    let at = (frame * HOP + i).checked_sub(WINDOW / 2);
                    if let Some(at) = at.filter(|at| *at < samples.len()) {
                        buffer[i + (FFT - WINDOW) / 2].re = sharp(at) * weight;
                    }
                }
                self.fft.process(&mut buffer);
                self.bands
                    .iter()
                    .map(|(first, weights)| {
                        let energy: f32 = weights.iter().zip(&buffer[*first..]).map(|(w, c)| w * c.norm_sqr()).sum();
                        (energy + 2f32.powi(-24)).ln()
                    })
                    .collect()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sentencepiece_file_is_read() {
        // Two pieces, "ab" with a score, and "c", then another field.
        let file = [10, 9, 10, 2, b'a', b'b', 21, 0, 0, 0, 0, 10, 3, 10, 1, b'c', 18, 2, 8, 1];
        assert_eq!(sentencepiece_pieces(&file), ["ab", "c"]);
        assert!(sentencepiece_pieces(&[10, 200]).is_empty(), "cut off");
    }

    #[test]
    fn a_tone_lands_in_its_band() {
        let tone: Vec<f32> = (0..16_000).map(|i| (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / 16_000.0).sin()).collect();
        let frames = Mel::new().frames(&tone);
        assert_eq!(frames.len(), 101);
        let loudest = best(&frames[50]);
        assert!((41..46).contains(&loudest), "{loudest}");
        assert!((Mel::new().frames(&[0.0; 1600])[3][7] - quiet()).abs() < 0.01);
    }

    #[test]
    fn tags_go_and_the_start_is_a_capital() {
        assert!(is_tag("<en-US>") && !is_tag("<0x0A>") && !is_tag("<"));
        assert_eq!(tidy(" können  wir"), "Können wir");
        assert_eq!(tidy(""), "");
    }
}
