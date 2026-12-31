//! Decides what to type next, given text that was typed already and cannot be changed.

use super::units::{self, Unit};

/// Applies formatting to live text and hands out only what has to be added at the cursor.
pub struct Typist<F: Fn(&str) -> String> {
    format: F,
    /// Phrases of several words that formatting replaces.
    phrases: Vec<Vec<Unit>>,
    typed: String,
}

/// Spoken marks of three words. Two-word phrases need no list: see `next`.
const SPOKEN_MARKS: &[&str] = &[
    "insert question mark",
    "insert exclamation mark",
    "insert exclamation point",
    "insert double quote",
    "insert single quote",
];

impl<F: Fn(&str) -> String> Typist<F> {
    /// `vocabulary`: the spoken side of the custom vocabulary.
    pub fn new<'a>(vocabulary: impl IntoIterator<Item = &'a str>, format: F) -> Self {
        let phrases = SPOKEN_MARKS
            .iter()
            .copied()
            .chain(vocabulary)
            .map(units::split)
            .filter(|words| words.len() > 1)
            .collect();
        Self { format, phrases, typed: String::new() }
    }

    /// Everything handed out so far.
    pub fn typed(&self) -> &str {
        &self.typed
    }

    /// What to type now. `heard` is `settled` plus the current guess at what follows.
    ///
    /// Formatting looks at several words at once ("new line", "question mark", vocabulary), so a
    /// settled word waits while the words after it would change what it turns into.
    pub fn next(&mut self, settled: &str, heard: &str) -> String {
        let settled = self.without_open_phrase(settled);
        let full = (self.format)(&settled);
        let ahead = (self.format)(heard);
        let mut safe = common_prefix(&full, &ahead);
        if safe < full.len() {
            // Do not stop inside a word.
            safe = full[..safe].rfind(char::is_whitespace).unwrap_or(0);
        }
        self.advance(&full[..safe])
    }

    /// What is left to type once `settled` is complete.
    pub fn finish(&mut self, settled: &str) -> String {
        let full = (self.format)(settled);
        self.advance(&full)
    }

    /// Leave out words at the end that may be the start of a phrase.
    fn without_open_phrase(&self, settled: &str) -> String {
        let words = units::split(settled);
        let open = self
            .phrases
            .iter()
            .filter_map(|phrase| {
                (1..phrase.len().min(words.len() + 1)).rev().find(|&count| {
                    let tail = &words[words.len() - count..];
                    tail.iter().zip(phrase).all(|(a, b)| units::same(a, b))
                })
            })
            .max()
            .unwrap_or(0);
        units::join(&words[..words.len() - open])
    }

    fn advance(&mut self, target: &str) -> String {
        let added = match target.strip_prefix(self.typed.as_str()) {
            Some(rest) => rest.to_string(),
            None if self.typed.starts_with(target) => String::new(),
            None => {
                // Formatting changed something before the cursor. Go on from the same word.
                let typed = units::split(&self.typed);
                let words = units::split(target);
                match units::align(&typed, &words) {
                    Some(at) if at < words.len() => format!(" {}", units::join(&words[at..])),
                    _ => String::new(),
                }
            }
        };
        self.typed.push_str(&added);
        added
    }
}

fn common_prefix(a: &str, b: &str) -> usize {
    a.char_indices()
        .zip(b.chars())
        .find(|((_, x), y)| x != y)
        .map_or(a.len().min(b.len()), |((at, _), _)| at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::post_process::{PostProcessor, ProcessOptions, VocabularyEntry};

    fn format(text: &str) -> String {
        let vocabulary = [VocabularyEntry::new("whisper typer pro", "WhisprTypr")];
        PostProcessor::with_vocabulary(&vocabulary)
            .process_with(text, ProcessOptions { key_commands: false, code: false })
    }

    /// Feeds the words one by one, each settled as soon as the next one is heard.
    fn dictate(text: &str) -> (Vec<String>, String) {
        let words: Vec<&str> = text.split(' ').collect();
        let mut typist = Typist::new(["whisper typer pro"], format);
        let mut steps = Vec::new();
        for i in 1..words.len() {
            steps.push(typist.next(&words[..i].join(" "), &words[..=i].join(" ")));
        }
        steps.push(typist.finish(text));
        steps.retain(|s| !s.is_empty());
        (steps, typist.typed().to_string())
    }

    #[test]
    fn words_are_added_one_by_one() {
        let (steps, typed) = dictate("and so my fellow Americans");
        assert_eq!(steps, ["And", " so", " my", " fellow", " Americans"]);
        assert_eq!(typed, "And so my fellow Americans");
    }

    #[test]
    fn phrases_that_become_something_else_are_not_typed_early() {
        assert_eq!(dictate("hello new line world").1, "Hello\nworld");
        assert_eq!(dictate("I use whisper typer pro daily").1, "I use WhisprTypr daily");
        for text in ["one new paragraph two", "write to me at example dot com today", "add a comma here", "is it insert question mark yes"] {
            assert_eq!(dictate(text).1, format(text));
        }
    }

    #[test]
    fn never_repeats_or_loses_words_when_formatting_changes_typed_text() {
        let mut typist = Typist::new([], |t: &str| t.replace("two", if t.contains("four") { "2" } else { "two" }));
        let mut typed = typist.next("one two three", "one two three x");
        typed += &typist.finish("one two three four");
        assert_eq!(typed, "one two three four");
    }
}
