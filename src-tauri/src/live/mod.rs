//! Live dictation: text that grows while the user speaks, with any model.
//!
//! None of the local models here streams, so the current phrase is transcribed again and again as
//! it gets longer. The end of each reading is a guess ("ask not" becomes "ask not what"), and what
//! has been typed into someone's document cannot safely be taken back. So a word counts as settled
//! only once two readings in a row agree on it, or once the speaker pauses.
//!
//! A model that needs seconds per reading cannot do that. It gets whole phrases, cut at pauses.

pub mod format;
mod units;

use std::time::Instant;
use units::{align, align_end, ends_in_loop, ends_with_echo, same, split, Unit};

const RATE: usize = 16_000;
const FRAME: usize = 480; // 30 ms

const fn seconds(tenths: usize) -> usize {
    RATE / 10 * tenths
}

/// New audio needed before the phrase is read again.
const STEP: usize = seconds(4);
/// Models hear very short clips badly.
const MIN_WINDOW: usize = seconds(10);
/// The first words of a phrase are heard wrong most often, so none are settled before this.
const MIN_CERTAIN: usize = seconds(18);
/// Silence after which everything said so far is settled.
const PAUSE: usize = seconds(5);
/// Silence after which the sentence is over and the next one starts afresh.
const LONG_PAUSE: usize = seconds(12);
/// Silence that is good enough to cut at when the phrase gets too long.
const SHORT_PAUSE: usize = seconds(2);
/// Phrase length at which a cut is looked for. Reading a longer one again costs too much.
const LONG_WINDOW: usize = seconds(120);
/// Whisper hears 30 seconds at once.
const MAX_WINDOW: usize = seconds(280);
/// Silence kept around speech.
const PADDING: usize = seconds(2);
/// Words at the end of a reading that are not trusted yet. The last one may be cut off, and models
/// like to guess an ending: "what you are" for "what your country".
const UNCERTAIN: usize = 2;
/// Words, or characters of scripts without spaces.
const MAX_WORDS_PER_SECOND: usize = 12;
/// After this many readings that continue nothing, what they say is taken as new.
const MAX_LOST: usize = 3;
/// A reading slower than this is too slow to do twice.
const SLOW_SECONDS: f64 = 1.8;

/// How to transcribe a piece of audio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Care {
    /// Fast; another reading follows, or the result is checked.
    Quick,
    /// The quick reading made no sense and there is no other one to fall back on.
    Thorough,
}

/// Turns audio that arrives bit by bit into text that only ever grows.
pub struct Live {
    /// Audio of the current phrase, and whether each frame of it holds speech.
    window: Vec<f32>,
    levels: Vec<f32>,
    /// Quietest and loudest recent levels, to tell speech from this room's noise.
    noise: f32,
    /// Words of finished phrases, then the settled ones of this phrase.
    settled: Vec<Unit>,
    phrase_start: usize,
    /// The phrase starts with words settled before the last cut, which may not be in it after all.
    carried: bool,
    /// The rest of the last reading.
    guess: Vec<Unit>,
    /// Readings in a row that do not continue what is settled.
    lost: usize,
    /// Window length at the last reading.
    read_until: usize,
    /// Everything in the window is settled and nothing was said since.
    idle: bool,
    /// Typical time one reading takes.
    cost: f64,
    ended: bool,
}

impl Default for Live {
    fn default() -> Self {
        Self::new()
    }
}

impl Live {
    pub fn new() -> Self {
        Self {
            window: Vec::new(),
            levels: Vec::new(),
            noise: f32::MAX,
            settled: Vec::new(),
            phrase_start: 0,
            carried: false,
            guess: Vec::new(),
            lost: 0,
            read_until: 0,
            idle: true,
            cost: 0.0,
            ended: false,
        }
    }

    pub fn push(&mut self, samples: &[f32]) {
        self.window.extend_from_slice(samples);
        while (self.levels.len() + 1) * FRAME <= self.window.len() {
            let start = self.levels.len() * FRAME;
            let frame = &self.window[start..start + FRAME];
            let level = (frame.iter().map(|s| s * s).sum::<f32>() / FRAME as f32).sqrt();
            // Follow quieter levels at once and louder ones slowly (doubling takes 10 s).
            self.noise = if level < self.noise { level } else { self.noise * 1.002 };
            self.levels.push(level);
        }
    }

    /// No more audio will come.
    pub fn end(&mut self) {
        self.ended = true;
    }

    /// Words that will not change any more.
    pub fn settled(&self) -> String {
        let mut text = units::join(&self.settled);
        // "Americans." may still turn into "Americans, ask not".
        if !self.finished_phrase() {
            text.truncate(text.trim_end_matches(units::is_punctuation).len());
        }
        text
    }

    /// The settled words followed by the current guess at the rest.
    pub fn heard(&self) -> String {
        units::join(self.settled.iter().chain(&self.guess))
    }

    /// The speaker has stopped for so long that the sentence is over.
    pub fn paused(&self) -> bool {
        self.finished_phrase() && !self.has_speech(0..self.levels.len())
    }

    fn finished_phrase(&self) -> bool {
        self.phrase_start == self.settled.len()
    }

    fn is_speech(&self, level: f32) -> bool {
        // -62 dBFS is the noise floor of a muted microphone.
        level > (self.noise * 3.0).clamp(0.0008, 0.02)
    }

    fn has_speech(&self, frames: std::ops::Range<usize>) -> bool {
        // 0.12 s, longer than a click
        self.levels[frames].iter().filter(|l| self.is_speech(**l)).count() >= 4
    }

    /// Length of the silence at the end of the window.
    fn trailing_silence(&self) -> usize {
        self.levels.iter().rev().take_while(|l| !self.is_speech(**l)).count() * FRAME
    }

    /// The middle of the longest silence of at least `min` in this part of the window.
    fn best_pause(&self, from: usize, to: usize, min: usize) -> Option<usize> {
        let mut best: Option<(usize, usize)> = None;
        let mut start = None;
        for frame in from / FRAME..=(to / FRAME).min(self.levels.len()) {
            let silent = frame < (to / FRAME).min(self.levels.len()) && !self.is_speech(self.levels[frame]);
            match (silent, start) {
                (true, None) => start = Some(frame),
                (false, Some(s)) => {
                    let length = frame - s;
                    if length * FRAME >= min && best.map_or(true, |(l, _)| length >= l) {
                        best = Some((length, (s + frame) / 2 * FRAME));
                    }
                    start = None;
                }
                _ => {}
            }
        }
        best.map(|(_, middle)| middle)
    }

    fn quietest(&self, from: usize, to: usize) -> usize {
        (from / FRAME..(to / FRAME).min(self.levels.len()))
            .min_by(|a, b| self.levels[*a].total_cmp(&self.levels[*b]))
            .map_or(to, |frame| frame * FRAME + FRAME / 2)
    }

    fn drop_audio(&mut self, until: usize) {
        let frames = (until / FRAME).min(self.levels.len());
        self.window.drain(..frames * FRAME);
        self.levels.drain(..frames);
        self.read_until = 0;
        self.phrase_start = self.settled.len();
        self.carried = false;
        self.guess.clear();
        self.lost = 0;
        self.idle = true;
    }

    /// Do at most one reading if one is due. Returns false when there is nothing to do yet.
    pub fn step(
        &mut self,
        mut transcribe: impl FnMut(&[f32], Care) -> Result<String, String>,
    ) -> Result<bool, String> {
        let length = self.window.len();
        let silence = self.trailing_silence();
        let unread = self.levels.len().min(self.read_until / FRAME)..self.levels.len();
        if self.has_speech(unread.clone()) {
            self.idle = false;
        }

        if self.idle {
            // Keep a little silence, so that the start of the next word is not lost.
            if self.ended || silence >= LONG_PAUSE || self.finished_phrase() {
                let keep = if self.ended { 0 } else { seconds(5) };
                if length > keep {
                    self.drop_audio(length - keep);
                }
            }
            return Ok(false);
        }

        let slow = self.cost > SLOW_SECONDS;

        // Too long to read again and again: finish the part before a pause.
        let long = if slow {
            LONG_WINDOW.max((self.cost * 1.5 * RATE as f64) as usize).min(MAX_WINDOW)
        } else {
            LONG_WINDOW
        };
        if length > long {
            let from = seconds(20);
            let to = length.min(MAX_WINDOW) - seconds(8);
            let pause = self.best_pause(from, to, SHORT_PAUSE);
            let cut = pause
                .unwrap_or_else(|| self.quietest(to.saturating_sub(seconds(40)).max(from), to));
            self.finish_phrase(cut, &mut transcribe)?;
            if pause.is_none() && self.finished_phrase() {
                // Cut off in the middle of a sentence, which the model ends with a full stop.
                if let Some(last) = self.settled.last_mut() {
                    last.clear_ending();
                }
            }
            return Ok(true);
        }

        if self.ended {
            self.finish_phrase(length, &mut transcribe)?;
            return Ok(true);
        }

        if slow {
            // One reading per phrase, and never more work than there is time for.
            if silence >= PAUSE && length as f64 / RATE as f64 >= self.cost {
                self.finish_phrase(length, &mut transcribe)?;
                return Ok(true);
            }
            return Ok(false);
        }

        if silence >= PAUSE {
            let words = self.read(length - silence + PADDING, &mut transcribe)?;
            self.settle(words, true);
            self.read_until = length;
            self.idle = true;
            return Ok(true);
        }

        let step = STEP.max((self.cost * RATE as f64) as usize);
        if length < MIN_WINDOW || length < self.read_until + step {
            return Ok(false);
        }
        let words = self.read(length, &mut transcribe)?;
        if length < MIN_CERTAIN && self.finished_phrase() {
            self.guess = words;
        } else {
            self.settle(words, false);
        }
        self.read_until = length;
        Ok(true)
    }

    /// Settle everything up to `cut` and go on with the audio after it.
    fn finish_phrase(
        &mut self,
        cut: usize,
        transcribe: impl FnMut(&[f32], Care) -> Result<String, String>,
    ) -> Result<(), String> {
        let mut phrase_end = None;
        if self.has_speech(0..(cut / FRAME).min(self.levels.len())) {
            let words = self.read(cut, transcribe)?;
            // Words after the cut may be settled already; they belong to the next phrase.
            phrase_end = align(&words, &self.settled[self.phrase_start..])
                .map(|count| self.phrase_start + count)
                .filter(|end| *end < self.settled.len());
            if phrase_end.is_none() {
                self.settle(words, true);
            }
        }
        self.drop_audio(cut);
        if let Some(phrase_end) = phrase_end {
            self.phrase_start = phrase_end;
            self.carried = true;
        }
        Ok(())
    }

    fn read(
        &mut self,
        until: usize,
        mut transcribe: impl FnMut(&[f32], Care) -> Result<String, String>,
    ) -> Result<Vec<Unit>, String> {
        let first = self.levels.iter().position(|l| self.is_speech(*l)).unwrap_or(0) * FRAME;
        let audio = &self.window[first.saturating_sub(PADDING).min(until)..until.min(self.window.len())];
        let mut padded = Vec::new();
        let audio = if audio.len() < MIN_WINDOW {
            // A single short word. Silence after it is what the models expect.
            padded.extend_from_slice(audio);
            padded.resize(MIN_WINDOW, 0.0);
            &padded[..]
        } else {
            audio
        };
        let started = Instant::now();
        let text = transcribe(audio, Care::Quick)?;
        let took = started.elapsed().as_secs_f64();
        self.cost = if self.cost == 0.0 { took } else { self.cost * 0.6 + took * 0.4 };
        let words = split(&text);
        let before = || self.settled[self.phrase_start..].iter().chain(&self.guess);
        let added = words.len().saturating_sub(before().count());
        let news = until.saturating_sub(self.read_until) / RATE;
        // Nobody speaks this fast, so the model made it up.
        if words.len() > audio.len() / RATE * MAX_WORDS_PER_SECOND + 8
            || ends_in_loop(&words)
            || (self.read_until > 0 && added > news * MAX_WORDS_PER_SECOND + 4 && ends_with_echo(&words))
        {
            // What was heard a moment ago is better.
            if before().next().is_some() {
                return Ok(before().cloned().collect());
            }
            return Ok(split(&transcribe(audio, Care::Thorough)?));
        }
        Ok(words)
    }

    /// Take over what a new reading of the phrase adds. `all`: nothing more will be heard.
    fn settle(&mut self, words: Vec<Unit>, all: bool) {
        let known = &self.settled[self.phrase_start..];
        let at = match align(known, &words).or_else(|| align_end(known, &words)) {
            Some(at) => at,
            None if words.is_empty() => {
                if all {
                    let guess = std::mem::take(&mut self.guess);
                    self.settled.extend(guess);
                }
                return;
            }
            None if self.carried || self.lost + 1 >= MAX_LOST => {
                self.phrase_start = self.settled.len();
                0
            }
            None => {
                // A model that lost track for a moment. Wait for the next reading.
                self.lost += 1;
                if all {
                    let guess = std::mem::take(&mut self.guess);
                    self.settled.extend(guess);
                }
                return;
            }
        };
        self.carried = false;
        self.lost = 0;

        // The newest reading knows best which mark follows the last settled word.
        if at > 0 {
            if let Some(last) = self.settled[self.phrase_start..].last_mut() {
                if same(last, &words[at - 1]) {
                    last.set_ending(&words[at - 1]);
                }
            }
        }

        let rest = &words[at..];
        let agreed = if all {
            rest.len()
        } else {
            rest.iter()
                .zip(&self.guess)
                .take_while(|(a, b)| same(a, b))
                .count()
                .min(rest.len().saturating_sub(UNCERTAIN))
        };
        self.settled.extend_from_slice(&rest[..agreed]);
        self.guess = rest[agreed..].to_vec();
    }
}

#[cfg(test)]
mod tests;
