//! Saved texts: say "insert signature" and the whole signature is written.

use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snippet {
    /// What the user says.
    pub phrase: String,
    /// What is written, exactly as it was saved.
    pub text: String,
}

/// A dictation, cut where snippets were asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Part {
    Text { text: String },
    Snippet { text: String },
}

/// The phrase with any spacing and marks between its words, and the marks a recogniser adds.
fn pattern(phrase: &str) -> Option<String> {
    let words: Vec<String> = phrase
        .split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '’')
        .filter(|w| !w.is_empty())
        .map(regex::escape)
        .collect();
    (!words.is_empty()).then(|| words.join(r"[\s,.\-]+"))
}

/// Cut `text` at every phrase. Longer phrases win over shorter ones.
pub fn split(text: &str, snippets: &[Snippet]) -> Vec<Part> {
    let mut known: Vec<(String, &Snippet)> = snippets
        .iter()
        .filter(|s| !s.text.is_empty())
        .filter_map(|s| pattern(&s.phrase).map(|p| (p, s)))
        .collect();
    known.sort_by_key(|(p, _)| std::cmp::Reverse(p.len()));
    let any: Vec<String> = known.iter().map(|(p, _)| format!("({p})")).collect();
    let finder = Regex::new(&format!(r"(?i)[ \t]*(?:^|\b)(?:{})(?:\b|$)[.,!?;:…।]*[ \t]*", any.join("|")));
    let (false, Ok(finder)) = (known.is_empty(), finder) else {
        return vec![Part::Text { text: text.to_string() }];
    };

    let mut parts = Vec::new();
    let mut from = 0;
    for found in finder.captures_iter(text) {
        let whole = found.get(0).unwrap();
        let Some(which) = (0..known.len()).find(|i| found.get(i + 1).is_some()) else {
            continue;
        };
        push_text(&mut parts, &text[from..whole.start()]);
        parts.push(Part::Snippet { text: known[which].1.text.clone() });
        from = whole.end();
    }
    push_text(&mut parts, &text[from..]);
    parts
}

fn push_text(parts: &mut Vec<Part>, text: &str) {
    if !text.trim().is_empty() {
        parts.push(Part::Text { text: text.trim().to_string() });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snippets() -> Vec<Snippet> {
        [
            ("insert signature", "Best regards,\nShejan"),
            ("insert signature short", "S."),
            ("my address", "12 Station Road"),
            ("ঠিকানা দাও", "নওগাঁ"),
        ]
        .map(|(phrase, text)| Snippet { phrase: phrase.into(), text: text.into() })
        .to_vec()
    }
    fn text(t: &str) -> Part {
        Part::Text { text: t.into() }
    }
    fn saved(t: &str) -> Part {
        Part::Snippet { text: t.into() }
    }

    #[test]
    fn phrases_become_the_saved_text() {
        assert_eq!(split("Thanks for your help. Insert signature.", &snippets()), [text("Thanks for your help."), saved("Best regards,\nShejan")]);
        assert_eq!(split("Send it to my address please", &snippets()), [text("Send it to"), saved("12 Station Road"), text("please")]);
        assert_eq!(split("insert, signature short", &snippets()), [saved("S.")]);
        assert_eq!(split("ঠিকানা দাও।", &snippets()), [saved("নওগাঁ")]);
    }

    #[test]
    fn other_words_stay() {
        for other in ["I signed it", "insert signatures", "tommy address"] {
            assert_eq!(split(other, &snippets()), [text(other)]);
        }
        assert_eq!(split("hello", &[]), [text("hello")]);
    }
}
