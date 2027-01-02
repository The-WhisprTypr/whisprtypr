//! What the engines share that are not in transcribe-rs.

use ort::session::Session;
use std::path::Path;

pub fn load(dir: &Path, file: &str) -> Result<Session, String> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).div_ceil(2).clamp(2, 8);
    Session::builder()
        .and_then(|b| Ok(b.with_intra_threads(threads)?))
        .and_then(|mut b| b.commit_from_file(dir.join(file)))
        .map_err(|e| format!("Failed to load {file}: {e}"))
}

pub fn failed(e: ort::Error) -> String {
    format!("The speech model stopped: {e}")
}

/// Position of the highest number.
pub fn best(scores: &[f32]) -> usize {
    scores.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |(i, _)| i)
}

/// Collects the pieces of a tokenizer, some of which are single bytes ("<0xE4>").
#[derive(Default)]
pub struct Pieces(Vec<u8>);

impl Pieces {
    pub fn push(&mut self, piece: &str) {
        let byte = piece.strip_prefix("<0x").and_then(|p| p.strip_suffix('>')).and_then(|p| u8::from_str_radix(p, 16).ok());
        match byte {
            Some(byte) => self.0.push(byte),
            None => self.0.extend_from_slice(piece.replace('▁', " ").as_bytes()),
        }
    }

    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.0).trim().to_string()
    }
}
