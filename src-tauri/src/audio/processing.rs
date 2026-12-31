use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::sync::Mutex;

use crate::audio::resample::Resampler;

pub fn mix_audio_sources(primary: &[f32], secondary: &[f32]) -> Vec<f32> {
    let len = primary.len().max(secondary.len());
    let mut mixed = Vec::with_capacity(len);

    for index in 0..len {
        let a = primary.get(index).copied().unwrap_or(0.0);
        let b = secondary.get(index).copied().unwrap_or(0.0);
        mixed.push(((a + b) * 0.5).clamp(-1.0, 1.0));
    }

    mixed
}

pub fn process_audio_data(
    data: &[f32],
    channels: usize,
    resampler: &mut Resampler,
    samples: &Arc<Mutex<Vec<f32>>>,
    is_recording: &AtomicBool,
) {
    let mono: Vec<f32> = if channels > 1 {
        data.chunks(channels)
            .map(|chunk| chunk.iter().sum::<f32>() / channels as f32)
            .collect()
    } else {
        data.to_vec()
    };

    let mut resampled = Vec::with_capacity(mono.len());
    resampler.process(&mono, &mut resampled);

    let mut samples = samples.lock().unwrap();
    let remaining = super::MAX_RECORDING_SAMPLES.saturating_sub(samples.len());
    if remaining == 0 {
        is_recording.store(false, Ordering::SeqCst);
        return;
    }

    if resampled.len() >= remaining {
        samples.extend_from_slice(&resampled[..remaining]);
        is_recording.store(false, Ordering::SeqCst);
    } else {
        samples.extend(resampled);
    }
}
