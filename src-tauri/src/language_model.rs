//! Runs a small language model on this computer, one word after another. ONNX Runtime does the
//! work, which the speech models use already. AI clean-up and translation are built on this.

use ort::session::{Session, SessionInputValue};
use ort::value::{DynValue, Tensor};
use std::borrow::Cow;
use std::path::Path;
use tokenizers::Tokenizer;

/// How much less likely a token gets once it was written. Tencent's recommendation.
const REPEATED: f32 = 1.05;

/// What a model remembers of the part of a prompt that never changes, so that it is read once.
pub struct Opening {
    pub tokens: usize,
    /// Shape and numbers of every cache.
    caches: Vec<(Vec<i64>, Vec<f32>)>,
}

impl Opening {
    pub fn caches(&self) -> Result<Vec<DynValue>, String> {
        self.caches
            .iter()
            .map(|(shape, numbers)| Ok(Tensor::from_array((shape.clone(), numbers.clone())).map_err(stopped)?.into_dyn()))
            .collect()
    }
}

pub struct LanguageModel {
    session: Session,
    tokenizer: Tokenizer,
    layers: usize,
    heads: usize,
    head_size: usize,
    /// The "model_type" of its config.
    pub kind: String,
}

impl LanguageModel {
    /// `weights`: the name of the ONNX file in `dir`.
    pub fn load(dir: &Path, weights: &str) -> Result<Self, String> {
        let config: serde_json::Value = std::fs::read(dir.join("config.json"))
            .map_err(|e| e.to_string())
            .and_then(|json| serde_json::from_slice(&json).map_err(|e| e.to_string()))
            .map_err(|e| format!("The built-in AI cannot be read: {e}"))?;
        let number = |key: &str| config[key].as_u64().map(|n| n as usize);
        let (Some(layers), Some(heads), Some(all_heads), Some(size)) = (
            number("num_hidden_layers"),
            number("num_key_value_heads"),
            number("num_attention_heads"),
            number("hidden_size"),
        ) else {
            return Err("The built-in AI has an unknown layout".to_string());
        };
        let tokenizer = Tokenizer::from_file(dir.join("tokenizer.json")).map_err(|e| format!("The built-in AI cannot be read: {e}"))?;
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).div_ceil(2).clamp(2, 8);
        let session = Session::builder()
            .and_then(|b| Ok(b.with_intra_threads(threads)?))
            .and_then(|mut b| b.commit_from_file(dir.join(weights)))
            .map_err(|e| format!("The built-in AI could not start: {e}"))?;
        Ok(Self {
            session,
            layers,
            heads,
            head_size: number("head_dim").unwrap_or(size / all_heads.max(1)),
            kind: config["model_type"].as_str().unwrap_or_default().to_string(),
            tokenizer,
        })
    }

    /// The number of a special token, if this model knows it.
    pub fn token(&self, name: &str) -> Option<u32> {
        self.tokenizer.token_to_id(name)
    }

    pub fn encode(&self, text: &str) -> Result<Vec<i64>, String> {
        self.tokenizer
            .encode(text, false)
            .map(|e| e.get_ids().iter().map(|id| i64::from(*id)).collect())
            .map_err(|e| format!("The built-in AI cannot read this text: {e}"))
    }

    pub fn decode(&self, tokens: &[u32]) -> Result<String, String> {
        self.tokenizer
            .decode(tokens, true)
            .map(|t| t.trim().to_string())
            .map_err(|e| format!("The built-in AI answered nonsense: {e}"))
    }

    /// Read the unchanging start of a prompt.
    pub fn open(&mut self, text: &str) -> Result<Opening, String> {
        let tokens = self.encode(text)?;
        let count = tokens.len();
        let mut caches = self.empty_caches()?;
        self.read(tokens, 0, &mut caches, &[])?;
        let copies = caches
            .iter()
            .map(|cache| {
                let (shape, numbers) = cache.try_extract_tensor::<f32>().map_err(stopped)?;
                Ok((shape.to_vec(), numbers.to_vec()))
            })
            .collect::<Result<_, String>>()?;
        Ok(Opening { tokens: count, caches: copies })
    }

    /// What it remembers before it has read anything.
    fn empty_caches(&self) -> Result<Vec<DynValue>, String> {
        (0..self.layers * 2)
            .map(|_| {
                let empty = Tensor::<f32>::new(self.session.allocator(), [1usize, self.heads, 0, self.head_size]).map_err(stopped)?;
                Ok(empty.into_dyn())
            })
            .collect()
    }

    fn cache_names(&self) -> Vec<String> {
        (0..self.layers).flat_map(|layer| ["key", "value"].map(|part| format!("{layer}.{part}"))).collect()
    }

    /// Read `tokens`, which follow the `seen` ones in `caches`. Returns the next token, a little
    /// less likely one of `written` if there are any: small models stutter.
    pub fn read(&mut self, tokens: Vec<i64>, seen: usize, caches: &mut Vec<DynValue>, written: &[u32]) -> Result<u32, String> {
        let names = self.cache_names();
        let wants = |name: &str| self.session.inputs().iter().any(|i| i.name() == name);
        let (positions, one_result) = (wants("position_ids"), wants("num_logits_to_keep"));
        let count = tokens.len();
        let all = seen + count;
        let mut inputs: Vec<(Cow<str>, SessionInputValue)> =
            vec![("attention_mask".into(), Tensor::from_array(([1, all], vec![1i64; all])).map_err(stopped)?.into())];
        if positions {
            let places: Vec<i64> = (seen as i64..all as i64).collect();
            inputs.push(("position_ids".into(), Tensor::from_array(([1, count], places)).map_err(stopped)?.into()));
        }
        if one_result {
            inputs.push(("num_logits_to_keep".into(), Tensor::from_array(([0usize; 0], vec![1i64])).map_err(stopped)?.into()));
        }
        inputs.push(("input_ids".into(), Tensor::from_array(([1, count], tokens)).map_err(stopped)?.into()));
        inputs.extend(names.iter().zip(caches.drain(..)).map(|(name, value)| (format!("past_key_values.{name}").into(), value.into())));

        let mut outputs = self.session.run(inputs).map_err(stopped)?;
        let token = {
            let (shape, scores) = outputs["logits"].try_extract_tensor::<f32>().map_err(stopped)?;
            let words = shape[shape.len() - 1] as usize;
            let mut last = scores[scores.len() - words..].to_vec();
            let mut done = written.to_vec();
            done.sort_unstable();
            done.dedup();
            for token in done {
                if let Some(score) = last.get_mut(token as usize) {
                    *score = if *score > 0.0 { *score / REPEATED } else { *score * REPEATED };
                }
            }
            last.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |(i, _)| i as u32)
        };
        for name in &names {
            caches.push(outputs.remove(format!("present.{name}")).ok_or("The built-in AI has an unknown layout")?);
        }
        Ok(token)
    }
}

fn stopped(e: ort::Error) -> String {
    format!("The built-in AI stopped: {e}")
}
