//! Cuts a conversation into phrases at the pauses between them.

const RATE: usize = 16_000;
const FRAME: usize = 480; // 30 ms
/// Silence after which somebody has finished.
const PAUSE: usize = RATE * 7 / 10;
/// Kept around what was said.
const MARGIN: usize = RATE / 4;
/// Nobody wants to wait longer than this to read along.
const LONGEST: usize = RATE * 14;
/// Shorter sounds are clicks and coughs.
const SHORTEST_FRAMES: usize = 7;
/// New sound needed before an unfinished phrase is shown again.
const PEEK: usize = RATE * 5 / 2;

pub struct Phrases {
    audio: Vec<f32>,
    levels: Vec<f32>,
    /// Quietest recent level, which is this room.
    noise: f32,
    /// Where `audio` starts in the meeting, in samples.
    start: usize,
    peeked: usize,
}

pub struct Phrase {
    /// In samples since the meeting began.
    pub start: usize,
    pub audio: Vec<f32>,
}

impl Default for Phrases {
    fn default() -> Self {
        Self { audio: Vec::new(), levels: Vec::new(), noise: f32::MAX, start: 0, peeked: 0 }
    }
}

impl Phrases {
    pub fn push(&mut self, samples: &[f32]) {
        self.audio.extend_from_slice(samples);
        while (self.levels.len() + 1) * FRAME <= self.audio.len() {
            let from = self.levels.len() * FRAME;
            let frame = &self.audio[from..from + FRAME];
            let level = (frame.iter().map(|s| s * s).sum::<f32>() / FRAME as f32).sqrt();
            // Computer sound is perfectly silent between words; that says nothing about the room.
            let level = level.max(0.0002);
            self.noise = if level < self.noise { level } else { self.noise * 1.002 };
            self.levels.push(level);
        }
    }

    /// Time without any sound. Whatever was heard before has to be taken out first.
    pub fn skip(&mut self, samples: usize) {
        self.start += samples;
    }

    fn is_speech(&self, level: f32) -> bool {
        level > (self.noise * 3.0).clamp(0.0015, 0.02)
    }

    fn drop_until(&mut self, sample: usize) {
        let frames = (sample / FRAME).min(self.levels.len());
        self.audio.drain(..frames * FRAME);
        self.levels.drain(..frames);
        self.start += frames * FRAME;
        self.peeked = 0;
    }

    fn cut(&mut self, from: usize, to: usize) -> Phrase {
        let from = from.saturating_sub(MARGIN);
        let phrase = Phrase { start: self.start + from, audio: self.audio[from..to.min(self.audio.len())].to_vec() };
        self.drop_until(to);
        phrase
    }

    /// The next finished phrase. `over`: no more sound will come.
    pub fn next(&mut self, over: bool) -> Option<Phrase> {
        loop {
            let Some(first) = self.levels.iter().position(|l| self.is_speech(*l)) else {
                // Nothing but silence. Keep a little: a word may just begin.
                let keep = if over { 0 } else { MARGIN };
                self.drop_until(self.audio.len().saturating_sub(keep));
                return None;
            };
            let quiet_end = self.levels.iter().rev().take_while(|l| !self.is_speech(**l)).count();
            let last = self.levels.len() - quiet_end;
            let spoken = self.levels[first..last].iter().filter(|l| self.is_speech(**l)).count();

            // A pause inside: somebody went on before we looked.
            let mut run = 0;
            let inner = (first..last).find_map(|i| {
                run = if self.is_speech(self.levels[i]) { 0 } else { run + 1 };
                (run * FRAME >= PAUSE).then(|| i + 1 - run)
            });
            let end = match inner {
                Some(end) => end,
                None if over || quiet_end * FRAME >= PAUSE => last,
                None if (last - first) * FRAME >= LONGEST => self.breath(first, last),
                None => return None,
            };
            let long_enough = inner.map_or(spoken, |end| self.levels[first..end].iter().filter(|l| self.is_speech(**l)).count()) >= SHORTEST_FRAMES;
            let phrase = self.cut(first * FRAME, (end * FRAME + MARGIN).min(self.levels.len() * FRAME));
            if long_enough {
                return Some(phrase);
            }
        }
    }

    /// The quietest place in the later part of a phrase that does not end.
    fn breath(&self, first: usize, last: usize) -> usize {
        let from = first + (last - first) * 2 / 3;
        (from..last)
            .min_by(|a, b| {
                let around = |i: usize| self.levels[i.saturating_sub(2)..(i + 3).min(last)].iter().sum::<f32>();
                around(*a).total_cmp(&around(*b))
            })
            .unwrap_or(last)
    }

    /// What is being said right now, if there is enough new of it to look again.
    pub fn peek(&mut self) -> Option<&[f32]> {
        let first = self.levels.iter().position(|l| self.is_speech(*l))? * FRAME;
        if self.audio.len() < first + RATE || self.audio.len() < self.peeked + PEEK {
            return None;
        }
        self.peeked = self.audio.len();
        Some(&self.audio[first.saturating_sub(MARGIN)..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sound(seconds: f32, loud: bool) -> Vec<f32> {
        (0..(seconds * RATE as f32) as usize).map(|i| if loud { (i as f32 * 0.3).sin() * 0.2 } else { (i as f32 * 0.7).sin() * 0.0003 }).collect()
    }

    /// Feeds sound in small steps and collects (start, length) in tenths of a second.
    fn phrases(parts: &[(f32, bool)], step: usize) -> Vec<(usize, usize)> {
        let all: Vec<f32> = parts.iter().flat_map(|(s, loud)| sound(*s, *loud)).collect();
        let mut phrases = Phrases::default();
        let mut found = Vec::new();
        let tenths = |p: Phrase| ((p.start + 800) / 1600, (p.audio.len() + 800) / 1600);
        for chunk in all.chunks(step) {
            phrases.push(chunk);
            while let Some(p) = phrases.next(false) {
                found.push(tenths(p));
            }
        }
        while let Some(p) = phrases.next(true) {
            found.push(tenths(p));
        }
        found
    }

    #[test]
    fn phrases_end_at_pauses_and_know_when_they_began() {
        let talk = [(2.0, false), (3.0, true), (1.5, false), (2.0, true), (0.3, false), (1.0, true), (2.0, false)];
        for step in [3200, 160_000] {
            let found = phrases(&talk, step);
            assert_eq!(found.len(), 2, "{found:?}");
            assert!((17..=18).contains(&found[0].0) && (62..=63).contains(&found[1].0), "{found:?}");
            assert!((34..=36).contains(&found[0].1), "{found:?}");
        }
    }

    #[test]
    fn endless_talk_is_cut_and_clicks_are_ignored() {
        let found = phrases(&[(0.5, false), (40.0, true)], 1600);
        assert!(found.len() >= 3 && found.iter().all(|(_, length)| *length <= 150), "{found:?}");
        assert!(phrases(&[(2.0, false), (0.1, true), (2.0, false)], 1600).is_empty());
        assert!(phrases(&[(30.0, false)], 1600).is_empty());
    }

    #[test]
    fn silence_does_not_pile_up() {
        let mut phrases = Phrases::default();
        for _ in 0..100 {
            phrases.push(&vec![0.0; RATE]);
            assert!(phrases.next(false).is_none());
        }
        assert!(phrases.audio.len() < RATE && phrases.start > 98 * RATE);
    }
}
