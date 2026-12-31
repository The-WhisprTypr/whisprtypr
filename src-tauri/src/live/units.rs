//! Words as the live text compares them.

/// A word, or a single character in scripts written without spaces.
#[derive(Clone, Debug, PartialEq)]
pub struct Unit {
    pub text: String,
    /// Written directly after the one before it.
    joined: bool,
    /// Lower case, without punctuation.
    key: String,
}

impl Unit {
    fn new(text: String, joined: bool) -> Self {
        let key = text
            .chars()
            .filter(|c| !is_punctuation(*c))
            .flat_map(char::to_lowercase)
            .collect();
        Self { text, joined, key }
    }

    /// Take the punctuation after the word from another reading of it.
    pub fn set_ending(&mut self, other: &Unit) {
        let ending = other.text.trim_end_matches(is_punctuation).len();
        self.clear_ending();
        self.text.push_str(&other.text[ending..]);
    }

    pub fn clear_ending(&mut self) {
        self.text.truncate(self.text.trim_end_matches(is_punctuation).len());
    }
}

pub fn is_punctuation(c: char) -> bool {
    // Not `!is_alphanumeric()`: that would also strip the vowel signs of Bangla and Hindi.
    c.is_ascii_punctuation()
        || matches!(c,
            '\u{2010}'..='\u{2027}' | '\u{2030}'..='\u{205E}' | '\u{3001}'..='\u{3011}'
            | '।' | '॥' | '¿' | '¡' | '«' | '»' | '؟' | '،' | '؛' | '۔' | '！' | '，' | '？' | '：' | '；' | '．')
}

/// Scripts without spaces between words.
fn stands_alone(c: char) -> bool {
    matches!(c,
        '\u{0E00}'..='\u{0EFF}' // Thai, Lao
        | '\u{1000}'..='\u{109F}' // Burmese
        | '\u{1780}'..='\u{17FF}' // Khmer
        | '\u{3040}'..='\u{30FF}' // Japanese kana
        | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}') // Han
}

pub fn split(text: &str) -> Vec<Unit> {
    let mut units: Vec<Unit> = Vec::new();
    for word in text.split_whitespace() {
        let mut pieces: Vec<String> = Vec::new();
        let mut open = false;
        for c in word.chars() {
            if stands_alone(c) {
                pieces.push(c.to_string());
                open = false;
            } else if is_punctuation(c) && !pieces.is_empty() {
                pieces.last_mut().expect("not empty").push(c);
            } else if open {
                pieces.last_mut().expect("open").push(c);
            } else {
                pieces.push(c.to_string());
                open = true;
            }
        }
        for (i, piece) in pieces.into_iter().enumerate() {
            let unit = Unit::new(piece, i > 0);
            match units.last_mut() {
                // A mark on its own, such as a dash, belongs to the word before it.
                Some(last) if unit.key.is_empty() => {
                    if !unit.joined {
                        last.text.push(' ');
                    }
                    last.text.push_str(&unit.text);
                }
                None if unit.key.is_empty() => {}
                _ => units.push(unit),
            }
        }
    }
    units
}

pub fn join<'a>(units: impl IntoIterator<Item = &'a Unit>) -> String {
    let mut text = String::new();
    for unit in units {
        if !text.is_empty() && !unit.joined {
            text.push(' ');
        }
        text.push_str(&unit.text);
    }
    text
}

pub fn same(a: &Unit, b: &Unit) -> bool {
    a.key == b.key
}

/// How many words of `words` are another reading of `known`. `None` when they have little in
/// common.
pub fn align(known: &[Unit], words: &[Unit]) -> Option<usize> {
    // Edit distance between all of `known` and every start of `words`; halves count as 1.
    let mut row: Vec<u32> = (0..=words.len() as u32).map(|i| i * 2).collect();
    for a in known {
        let mut diagonal = row[0];
        row[0] += 2;
        for (j, b) in words.iter().enumerate() {
            let replace = diagonal + if same(a, b) { 0 } else if similar(&a.key, &b.key) { 1 } else { 2 };
            diagonal = row[j + 1];
            row[j + 1] = replace.min(row[j] + 2).min(diagonal + 2);
        }
    }
    let (at, distance) = row
        .into_iter()
        .enumerate()
        .min_by_key(|(at, distance)| (*distance, at.abs_diff(known.len())))?;
    (distance as usize <= known.len().max(1)).then_some(at)
}

/// The text ends with the same words three times over, which speech models do when they get stuck.
pub fn ends_in_loop(words: &[Unit]) -> bool {
    ends_with_repeats(words, 3, 6)
}

/// The text ends with the same words twice. People do say things twice, so this alone is no proof.
pub fn ends_with_echo(words: &[Unit]) -> bool {
    ends_with_repeats(words, 2, 6)
}

fn ends_with_repeats(words: &[Unit], times: usize, min_length: usize) -> bool {
    (1..=words.len() / times).any(|period| {
        let length = period * times;
        let tail = &words[words.len() - length..];
        length >= min_length && tail.iter().zip(&tail[period..]).all(|(a, b)| same(a, b))
    })
}

/// Like `align` for a reading that misses the first of the known words.
pub fn align_end(known: &[Unit], words: &[Unit]) -> Option<usize> {
    (1..known.len().saturating_sub(1)).find_map(|skip| {
        let known = &known[skip..];
        // Stricter than `align`, since any two short texts have some word in common.
        let at = align(known, words)?;
        let matching = known.iter().zip(words).filter(|(a, b)| same(a, b)).count();
        (at > 0 && matching * 4 >= known.len() * 3).then_some(at)
    })
}

/// Mostly the same letters in the same order: "color" and "colour", "ভগ্নাংশ" and "ভগ্নাংস".
fn similar(a: &str, b: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let end = a[start..].iter().rev().zip(b[start..].iter().rev()).take_while(|(x, y)| x == y).count();
    (start + end) * 5 >= a.len().max(b.len()) * 3
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(known: &str, words: &str) -> Option<usize> {
        align(&split(known), &split(words))
    }

    #[test]
    fn text_survives_splitting() {
        for text in ["And so, my fellow Americans.", "你好，世界。", "দশমিক সংখ্যাকে কল্পনা করতে পারে।", "well - yes"] {
            assert_eq!(join(&split(text)), text);
        }
    }

    #[test]
    fn finds_where_the_new_words_start() {
        assert_eq!(at("", "and so"), Some(0));
        assert_eq!(at("and so", "And so, my fellow"), Some(2));
        assert_eq!(at("and so my", "And so my"), Some(3));
        // one word heard differently, one dropped, one added
        assert_eq!(at("the color of money", "The colour of money is"), Some(4));
        assert_eq!(at("i am going home now", "I'm going home now and"), Some(4));
        assert_eq!(at("we want this", "well we want this today"), Some(4));
    }

    #[test]
    fn rejects_a_reading_of_something_else() {
        assert_eq!(at("ask not what your country can do", "thank you"), None);
    }

    #[test]
    fn a_reading_can_miss_the_beginning() {
        let known = split("many banks are short of money so now the reason is clear");
        assert_eq!(align_end(&known, &split("So now the reason is clear, there")), Some(6));
        assert_eq!(align_end(&known, &split("thank you all")), None);
    }

    #[test]
    fn a_stuck_model_is_recognised() {
        assert!(ends_in_loop(&split("Your country. A little bit of a little bit of a little bit of a")));
        assert!(!ends_in_loop(&split("no no no, that is not what I said, no no no")));
        assert!(ends_with_echo(&split("And so my fellow. And so my fellow.")));
        assert!(!ends_with_echo(&split("Ask what you can do for you, ask what you can do for me")));
    }

    #[test]
    fn the_mark_after_a_word_can_change() {
        let mut word = split("Americans!").remove(0);
        word.set_ending(&split("americans,")[0]);
        assert_eq!(word.text, "Americans,");
    }
}
