//! Takes out "um", "äh" and words said twice by accident. Plain rules: no model, no network.

use super::language;
use lazy_static::lazy_static;
use regex::Regex;

/// Sounds that are never a word in their language. "um" is one in German and Portuguese, and
/// "er" in German, so each list is used for its own language only.
const FILLERS: &[(&str, &str)] = &[
    ("en", r"u+m+|u+h+m*|erm+|hmm+|mhm+"),
    ("de", r"ä+h+m*|ö+h+m*|hmm+|ehm+"),
    ("fr", r"e+u+h+|hmm+|heu+"),
    ("es", r"e+h+m+|hmm+|mmm+"),
    ("it", r"e+h+m+|hmm+|uhm+"),
    ("pt", r"hmm+|ã+h*m+|é{3,}"),
    ("nl", r"u+h+m*|e+h+m+|hmm+"),
    ("pl", r"y{2,}|e{3,}|hmm+|ehm+"),
    ("ru", r"э{2,}м*|э+м+|хм+|мм+"),
];

/// Little words people stumble over. "had had", "very very" and "no no" can be meant.
const STUMBLES: &[(&str, &[&str])] = &[
    ("en", &["i", "the", "a", "an", "and", "to", "we", "it", "is", "in", "of", "you", "my", "so", "but", "they", "he", "she", "this", "for", "with", "if", "because", "can"]),
    ("de", &["ich", "und", "das", "ein", "eine", "wir", "ist", "zu", "mit", "aber", "dass", "es"]),
    ("fr", &["je", "le", "la", "et", "un", "une", "il", "on", "de", "que", "est", "mais"]),
    ("es", &["yo", "el", "la", "y", "un", "una", "de", "que", "en", "es", "pero", "los"]),
    ("it", &["io", "il", "la", "e", "un", "una", "di", "che", "è", "ma"]),
    ("pt", &["eu", "o", "a", "e", "um", "uma", "de", "que", "é", "mas"]),
    ("nl", &["ik", "de", "het", "een", "en", "we", "is", "van", "maar", "dat"]),
    ("pl", &["ja", "i", "w", "na", "z", "to", "że", "ale"]),
    ("ru", &["я", "и", "в", "на", "мы", "с", "что", "но"]),
];

lazy_static! {
    static ref PATTERNS: Vec<(&'static str, Regex)> = FILLERS
        .iter()
        .map(|(code, sounds)| (*code, Regex::new(&format!(r"(?i)(^|[\s,])(?:{sounds})\b([,.…]*)")).unwrap()))
        .collect();
    static ref SPACES: Regex = Regex::new(r"[ \t]{2,}").unwrap();
}

pub fn remove(text: &str, chosen: &str) -> String {
    let Some(code) = language::resolve(chosen, text) else {
        return text.to_string();
    };
    let Some((_, pattern)) = PATTERNS.iter().find(|(c, _)| *c == code) else {
        return text.to_string();
    };

    let mut result = text.to_string();
    // Twice, because "um, uh" share the space between them.
    for _ in 0..2 {
        result = pattern
            .replace_all(&result, |found: &regex::Captures| {
                // Keep the end of a sentence: "I don't know, um. Maybe".
                let end = if found[2].contains('.') && !found[1].is_empty() { "." } else { "" };
                let space = if found[1].starts_with('\n') { "\n" } else { "" };
                format!("{space}{end}")
            })
            .to_string();
    }
    if result != text {
        result = SPACES.replace_all(&result, " ").trim().replace(",.", ".").replace("\n ", "\n");
        if text.trim_start().starts_with(|c: char| c.is_uppercase()) {
            result = capitalise(&result);
        }
    }
    let stumbles = STUMBLES.iter().find(|(c, _)| *c == code).map_or(&[][..], |(_, words)| words);
    drop_repeats(&result, stumbles)
}

fn capitalise(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
}

/// "I I think" becomes "I think". Words with a mark between them stay.
fn drop_repeats(text: &str, stumbles: &[&str]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut previous = String::new();
    for piece in text.split_inclusive([' ', '\n']) {
        let word = piece.trim_end().to_lowercase();
        let bare = word.trim_end_matches([',', '.']);
        if !previous.is_empty() && previous == bare && stumbles.contains(&bare) {
            // The second one may carry the comma or the line break.
            out.truncate(out.trim_end_matches(' ').len());
            out.push_str(&piece[piece.trim_end().trim_end_matches([',', '.']).len()..]);
        } else {
            out.push_str(piece);
        }
        previous = if piece.ends_with(' ') { word } else { String::new() };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::remove;

    #[test]
    fn fillers_and_stumbles_go() {
        for (language, said, written) in [
            ("en", "Um, so I I think, uh, we should go", "So I think, we should go"),
            ("en", "I don't know, um. Maybe", "I don't know. Maybe"),
            ("en", "um uh hello", "hello"),
            ("en", "go to the the shop", "go to the shop"),
            ("de", "Ähm, ich ich habe äh keine Zeit", "Ich habe keine Zeit"),
            ("fr", "Euh, je pense que euh oui", "Je pense que oui"),
            ("ru", "Эм я думаю", "Я думаю"),
        ] {
            assert_eq!(remove(said, language), written);
        }
    }

    #[test]
    fn real_words_stay() {
        for (language, text) in [
            ("en", "He had had enough, no, no, no"),
            ("en", "The umbrella is in the hummus drawer"),
            ("de", "Er kommt um acht"),
            ("pt", "Eu quero um café"),
            ("auto", "um um"),
            ("bn", "আমি আমি যাব"),
        ] {
            assert_eq!(remove(text, language), text);
        }
    }

    #[test]
    fn lines_stay_lines() {
        assert_eq!(remove("one\num two\nthree", "en"), "one\ntwo\nthree");
    }
}
