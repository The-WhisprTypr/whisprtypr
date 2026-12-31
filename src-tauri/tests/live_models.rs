//! Live typing with real models, fed at speaking speed. Downloads gigabytes, so it runs only on
//! request:
//!
//!   LIVE_MODELS=parakeet-v3,qwen3-asr-0.6b LIVE_AUDIO=speech.wav \
//!     cargo test --release --test live_models -- --ignored --nocapture
//!
//! LIVE_AUDIO is 16 kHz mono WAV. LIVE_LANGUAGE (en) and LIVE_MODELS_DIR are optional.
//! LIVE_READINGS=1 prints everything the model said.

use std::path::PathBuf;
use std::time::{Duration, Instant};
use whisprtypr_lib::downloader::ModelDownloader;
use whisprtypr_lib::live::{format::Typist, Care, Live};
use whisprtypr_lib::transcription::{Transcriber, TINYASR_MODEL_ID};

const RATE: f64 = 16_000.0;

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split_whitespace()
        .map(|w| w.trim_matches(|c: char| c.is_ascii_punctuation() || c == '।').to_string())
        .filter(|w| !w.is_empty())
        .collect()
}

/// Number of words to change, add or remove to get from one text to the other.
fn differences(a: &[String], b: &[String]) -> usize {
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for x in a {
        let mut diagonal = row[0];
        row[0] += 1;
        for (j, y) in b.iter().enumerate() {
            let next = (diagonal + usize::from(x != y)).min(row[j] + 1).min(row[j + 1] + 1);
            diagonal = std::mem::replace(&mut row[j + 1], next);
        }
    }
    row[b.len()]
}

/// Dictate `audio` in real time. Returns the typed text and how much of it was there before the
/// speaker had finished.
fn dictate(model: &mut Transcriber, audio: &[f32]) -> (String, usize) {
    let mut live = Live::new();
    let mut typist = Typist::new([], |text: &str| text.to_string());
    let (mut fed, mut readings, mut busy) = (0, 0, 0.0);
    let mut before_end = 0;
    let started = Instant::now();
    let total = audio.len() as f64 / RATE;
    loop {
        let now = started.elapsed().as_secs_f64();
        let available = ((now * RATE) as usize).min(audio.len());
        live.push(&audio[fed..available]);
        fed = available;
        let ended = fed == audio.len();
        if ended {
            live.end();
        }
        let progressed = live
            .step(|samples, care| {
                let reading = Instant::now();
                let text = match care {
                    Care::Quick => model.transcribe_live(samples),
                    Care::Thorough => model.transcribe(samples),
                };
                readings += 1;
                busy += reading.elapsed().as_secs_f64();
                if std::env::var("LIVE_READINGS").is_ok() {
                    println!("      [{:.1} s] {text:?}", samples.len() as f64 / RATE);
                }
                text
            })
            .unwrap();
        let text = if ended && !progressed {
            typist.finish(&live.settled())
        } else {
            typist.next(&live.settled(), &live.heard())
        };
        let now = started.elapsed().as_secs_f64();
        if !text.is_empty() {
            println!("  {now:6.2} s {text:?}");
            if now < total {
                before_end = words(typist.typed()).len();
            }
        }
        if ended && !progressed {
            println!(
                "  done {:.2} s after the speech, {readings} readings of {:.2} s",
                now - total,
                busy / readings.max(1) as f64
            );
            return (typist.typed().to_string(), before_end);
        }
        if !progressed {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

#[tokio::test]
#[ignore = "downloads real models"]
async fn words_arrive_while_speaking() {
    let models = std::env::var("LIVE_MODELS").expect("LIVE_MODELS");
    let language = std::env::var("LIVE_LANGUAGE").unwrap_or_else(|_| "en".to_string());
    let once: Vec<f32> = hound::WavReader::open(std::env::var("LIVE_AUDIO").expect("LIVE_AUDIO"))
        .unwrap()
        .samples::<i16>()
        .map(|s| s.unwrap() as f32 / 32768.0)
        .collect();
    // Long enough to be cut into several phrases.
    let audio = once.repeat(3);

    let temp = tempfile::tempdir().unwrap();
    let dir = std::env::var("LIVE_MODELS_DIR").map_or(temp.path().to_path_buf(), PathBuf::from);
    let downloader = ModelDownloader::new(dir);

    let mut problems = Vec::new();
    for id in models.split(',') {
        println!("\n=== {id}");
        if !downloader.is_model_downloaded(id) {
            if id == TINYASR_MODEL_ID {
                downloader.download_tinyasr(&language, |_| {}).await.unwrap();
            } else {
                downloader.download_model(id, |_| {}).await.unwrap();
            }
        }
        let path = downloader.get_model_path(id);
        let mut model = Transcriber::new(id, &path.to_string_lossy(), &language).unwrap();
        model.warm_up().unwrap();
        let reading = Instant::now();
        let whole = model.transcribe(&audio).unwrap();
        println!("  whole recording in {:.2} s: {whole}", reading.elapsed().as_secs_f64());

        let (typed, before_end) = dictate(&mut model, &audio);
        println!("  typed: {typed}");
        let (typed, whole) = (words(&typed), words(&whole));
        let wrong = differences(&typed, &whole);
        println!(
            "  RESULT {id}: {wrong} of {} words differ, {before_end} typed before the end",
            whole.len()
        );
        if wrong * 10 > whole.len() || before_end == 0 {
            problems.push(id.to_string());
        }
        if std::env::var("LIVE_MODELS_DIR").is_err() {
            drop(model);
            downloader.delete_model(id).await.ok();
        }
    }
    assert!(problems.is_empty(), "live typing is not good enough with {problems:?}");
}
