//! Decoding of the formats people actually have: phone voice notes, WhatsApp, screen recordings.

use std::path::{Path, PathBuf};
use whisprtypr_lib::utils::{path_has_extension, read_audio_file, AUDIO_FILE_EXTENSIONS};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// Strongest frequency of 16 kHz audio, measured by counting zero crossings.
fn pitch(samples: &[f32]) -> f32 {
    let middle = &samples[samples.len() / 4..samples.len() * 3 / 4];
    let crossings = middle
        .windows(2)
        .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
        .count();
    crossings as f32 / 2.0 / (middle.len() as f32 / 16_000.0)
}

#[test]
fn every_format_decodes_at_the_right_speed() {
    // Each file holds two seconds of a 440 Hz tone. Mono files read as stereo, or a wrong sample
    // rate, would change both the length and the pitch.
    for name in [
        "mono.m4a",
        "stereo.m4a",
        "mono.ogg", // Opus, as WhatsApp and Telegram send it
        "mono.webm",
        "video.mp4",
        "mono.flac",
        "mono.mp3",
    ] {
        let path = fixture(name);
        assert!(path_has_extension(&path, AUDIO_FILE_EXTENSIONS), "{name}");
        let samples = read_audio_file(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
        let seconds = samples.len() as f32 / 16_000.0;
        assert!((seconds - 2.0).abs() < 0.15, "{name}: {seconds} s");
        let pitch = pitch(&samples);
        assert!((pitch - 440.0).abs() < 5.0, "{name}: {pitch} Hz");
    }
}
