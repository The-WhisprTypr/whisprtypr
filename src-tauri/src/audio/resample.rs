//! Streaming sample-rate conversion with an anti-aliasing filter.
//!
//! Microphones usually deliver 44.1 or 48 kHz while every speech model wants 16 kHz. Dropping
//! samples without filtering first folds everything above 8 kHz back into the speech band as
//! noise, so this uses a windowed-sinc low-pass filter and keeps its position between blocks.

const PHASES: usize = 256;
/// Filter half-width, in periods of the lower of the two sample rates.
const HALF_WIDTH: f64 = 16.0;

pub struct Resampler {
    /// Source samples per output sample.
    step: f64,
    /// Filter half-width in source samples.
    half: usize,
    /// `PHASES + 1` rows of `2 * half` coefficients.
    table: Vec<f32>,
    /// Source samples still needed, starting `half` samples before the next output position.
    history: Vec<f32>,
    /// Next output position, relative to `history[half - 1]`.
    position: f64,
    passthrough: bool,
}

impl Resampler {
    pub fn new(source_rate: u32, target_rate: u32) -> Self {
        let step = source_rate as f64 / target_rate as f64;
        // Cut off a little below the Nyquist frequency of the slower side.
        let cutoff = (1.0 / step).min(1.0) * 0.94;
        let half = (HALF_WIDTH / cutoff).ceil() as usize;
        let taps = 2 * half;

        let mut table = Vec::with_capacity((PHASES + 1) * taps);
        for phase in 0..=PHASES {
            let offset = phase as f64 / PHASES as f64;
            let row: Vec<f64> = (0..taps)
                .map(|tap| {
                    let x = tap as f64 - (half as f64 - 1.0) - offset;
                    cutoff * sinc(cutoff * x) * window(x / half as f64)
                })
                .collect();
            let gain: f64 = row.iter().sum();
            table.extend(row.iter().map(|c| (c / gain) as f32));
        }

        Self {
            step,
            half,
            table,
            history: vec![0.0; half - 1],
            position: 0.0,
            passthrough: source_rate == target_rate,
        }
    }

    /// Convert the next block and append the result to `out`.
    pub fn process(&mut self, input: &[f32], out: &mut Vec<f32>) {
        if self.passthrough {
            out.extend_from_slice(input);
            return;
        }

        self.history.extend_from_slice(input);
        let taps = 2 * self.half;
        while self.position as usize + taps <= self.history.len() {
            let start = self.position as usize;
            let phase = (self.position - start as f64) * PHASES as f64;
            let row = phase as usize;
            let blend = (phase - row as f64) as f32;

            let samples = &self.history[start..start + taps];
            let a = &self.table[row * taps..(row + 1) * taps];
            let b = &self.table[(row + 1) * taps..(row + 2) * taps];
            let mut sum = 0.0f32;
            for i in 0..taps {
                sum += samples[i] * (a[i] + (b[i] - a[i]) * blend);
            }
            out.push(sum);
            self.position += self.step;
        }

        let used = (self.position as usize).min(self.history.len());
        self.history.drain(..used);
        self.position -= used as f64;
    }

    /// Push out the last samples still held by the filter.
    pub fn finish(&mut self, out: &mut Vec<f32>) {
        if !self.passthrough {
            let padding = vec![0.0; self.half];
            self.process(&padding, out);
        }
    }
}

/// Convert a whole recording at once.
#[cfg(test)]
pub fn resample(samples: &[f32], source_rate: u32, target_rate: u32) -> Vec<f32> {
    let mut out = Vec::with_capacity(
        (samples.len() as u64 * target_rate as u64 / source_rate.max(1) as u64) as usize + 1,
    );
    let mut resampler = Resampler::new(source_rate, target_rate);
    resampler.process(samples, &mut out);
    resampler.finish(&mut out);
    out
}

fn sinc(x: f64) -> f64 {
    if x.abs() < 1e-9 {
        1.0
    } else {
        let px = std::f64::consts::PI * x;
        px.sin() / px
    }
}

/// Blackman window over -1..1.
fn window(x: f64) -> f64 {
    if x.abs() >= 1.0 {
        return 0.0;
    }
    let px = std::f64::consts::PI * x;
    0.42 + 0.5 * px.cos() + 0.08 * (2.0 * px).cos()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(frequency: f32, rate: u32, seconds: f32) -> Vec<f32> {
        (0..(rate as f32 * seconds) as usize)
            .map(|i| (2.0 * std::f32::consts::PI * frequency * i as f32 / rate as f32).sin())
            .collect()
    }

    fn level(samples: &[f32]) -> f32 {
        let middle = &samples[samples.len() / 4..samples.len() * 3 / 4];
        (middle.iter().map(|s| s * s).sum::<f32>() / middle.len() as f32).sqrt()
    }

    #[test]
    fn keeps_speech_and_removes_what_16_khz_cannot_hold() {
        for rate in [44_100, 48_000] {
            let speech = level(&resample(&tone(1_000.0, rate, 1.0), rate, 16_000));
            assert!((speech - 0.707).abs() < 0.01, "{rate}: {speech}");
            // Would come back as a loud 4 kHz tone without a filter.
            let alias = level(&resample(&tone(12_000.0, rate, 1.0), rate, 16_000));
            assert!(alias < 0.002, "{rate}: {alias}");
        }
    }

    #[test]
    fn small_blocks_give_the_same_audio_as_one_big_block() {
        let input = tone(440.0, 44_100, 1.0);
        let whole = resample(&input, 44_100, 16_000);
        assert!((whole.len() as i64 - 16_000).abs() <= 1, "{}", whole.len());

        let mut resampler = Resampler::new(44_100, 16_000);
        let mut blocks = Vec::new();
        for block in input.chunks(441) {
            resampler.process(block, &mut blocks);
        }
        resampler.finish(&mut blocks);

        assert!(whole.len().abs_diff(blocks.len()) <= 1);
        assert!(whole.iter().zip(&blocks).all(|(a, b)| (a - b).abs() < 1e-5));
    }

    #[test]
    fn upsamples_phone_audio() {
        let out = resample(&tone(500.0, 8_000, 1.0), 8_000, 16_000);
        assert!((out.len() as i64 - 16_000).abs() <= 2);
        assert!((level(&out) - 0.707).abs() < 0.01);
    }
}
