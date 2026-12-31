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
use whisprtypr_lib::utils::is_model_language_supported;

const RATE: f64 = 16_000.0;

fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split_whitespace()
        .flat_map(|w| w.split(['-', '–', '—', '’', '\'']))
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric() && !('\u{0980}'..='\u{09FF}').contains(&c) || c == '।').to_string())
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

/// Recordings with a known text: MODEL_CLIPS/<language>/<name>.wav and .txt
fn clips(language: &str) -> Vec<(Vec<f32>, String)> {
    let dir = PathBuf::from(std::env::var("MODEL_CLIPS").expect("MODEL_CLIPS")).join(language);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map(|entries| entries.map(|e| e.unwrap().path()).collect())
        .unwrap_or_default();
    files.retain(|f| f.extension().is_some_and(|e| e == "wav"));
    files.sort();
    files
        .iter()
        .map(|f| {
            let samples = whisprtypr_lib::utils::read_audio_file(f).unwrap();
            (samples, std::fs::read_to_string(f.with_extension("txt")).unwrap())
        })
        .collect()
}

/// The most memory this process has used, where Linux tells.
fn peak_memory() -> String {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| Some(status.split("VmHWM:").nth(1)?.lines().next()?.trim().to_string()))
        .unwrap_or_else(|| "unknown".to_string())
}

async fn load(downloader: &ModelDownloader, id: &str, language: &str) -> Transcriber {
    if id == TINYASR_MODEL_ID {
        downloader.download_tinyasr(language, |_| {}).await.unwrap();
    } else if !downloader.is_model_downloaded(id) {
        downloader.download_model(id, |_| {}).await.unwrap();
        assert!(downloader.is_model_downloaded(id), "{id} is not complete");
    }
    let path = downloader.get_model_path(id);
    let mut model = Transcriber::new(id, &path.to_string_lossy(), language).unwrap();
    model.warm_up().unwrap();
    model
}

/// Prints how many words each model gets wrong and how long it takes, in every language it
/// supports of those in MODEL_LANGUAGES (en,bn,fr).
#[tokio::test]
#[ignore = "downloads real models"]
async fn every_model_transcribes_well() {
    let models = std::env::var("LIVE_MODELS").expect("LIVE_MODELS");
    let languages = std::env::var("MODEL_LANGUAGES").unwrap_or_else(|_| "en,bn,fr".to_string());
    let temp = tempfile::tempdir().unwrap();
    let dir = std::env::var("LIVE_MODELS_DIR").map_or(temp.path().to_path_buf(), PathBuf::from);
    let downloader = ModelDownloader::new(dir);

    for id in models.split(',') {
        for language in languages.split(',') {
            let clips = clips(language);
            if clips.is_empty() || !is_model_language_supported(id, language) {
                continue;
            }
            let loading = Instant::now();
            let mut model = load(&downloader, id, language).await;
            println!("\n=== {id} {language}, ready after {:.0} s", loading.elapsed().as_secs_f64());

            let (mut wrong, mut total, mut seconds, mut busy) = (0, 0, 0.0, 0.0);
            for (index, (samples, expected)) in clips.iter().enumerate() {
                let started = Instant::now();
                let text = model.transcribe(samples).unwrap();
                busy += started.elapsed().as_secs_f64();
                seconds += samples.len() as f64 / RATE;
                let expected = words(expected);
                wrong += differences(&words(&text), &expected);
                total += expected.len();
                if index < 3 {
                    println!("  said:  {}\n  heard: {text}", expected.join(" "));
                }
            }

            // All clips in one recording: some models stop writing in the middle.
            let pause = vec![0.0; RATE as usize / 2];
            let long: Vec<f32> = clips.iter().flat_map(|(s, _)| [&s[..], &pause[..]].concat()).collect();
            let expected: Vec<String> = clips.iter().flat_map(|(_, t)| words(t)).collect();
            let long_wrong = differences(&words(&model.transcribe(&long).unwrap()), &expected);

            let live: Vec<f32> = clips.iter().take(3).flat_map(|(s, _)| [&s[..], &pause[..]].concat()).collect();
            let expected: Vec<String> = clips.iter().take(3).flat_map(|(_, t)| words(t)).collect();
            let (typed, before_end) = dictate(&mut model, &live);
            let live_wrong = differences(&words(&typed), &expected);
            println!("  typed live: {typed}");

            println!(
                "SCORE {id} {language}: {:.1}% wrong, {:.2} s per second of speech, \
                 {:.1}% wrong in one {:.0} s recording, live {:.1}% wrong with {before_end} of {} words before the end, \
                 {} memory",
                100.0 * wrong as f64 / total as f64,
                busy / seconds,
                100.0 * long_wrong as f64 / total as f64,
                long.len() as f64 / RATE,
                100.0 * live_wrong as f64 / expected.len() as f64,
                expected.len(),
                peak_memory(),
            );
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
        let mut model = load(&downloader, id, &language).await;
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
