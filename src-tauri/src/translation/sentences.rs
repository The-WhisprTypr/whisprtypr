//! Cuts speech that is still going on into pieces that can be translated for good.
//!
//! A translation that was typed cannot be taken back, and word by word it would be wrong: other
//! languages put the verb or the "not" somewhere else. So a sentence is translated once it is over.

/// A sentence without an end is cut at a comma after this many characters.
const LONG: usize = 160;

#[derive(Default)]
pub struct Sentences {
    /// Bytes of the settled text that were handed out.
    done: usize,
}

impl Sentences {
    /// The next piece of `settled`, which only ever grows. `over`: the speaker has paused, so what
    /// is there is complete.
    pub fn next(&mut self, settled: &str, over: bool) -> Option<String> {
        let rest = settled.get(self.done..)?;
        let end = if over { rest.len() } else { last_end(rest).or_else(|| long_cut(rest))? };
        let piece = rest[..end].trim();
        self.done += end;
        (!piece.is_empty()).then(|| piece.to_string())
    }
}

fn ends_sentence(c: char) -> bool {
    matches!(c, '.' | '!' | '?' | '…' | '。' | '！' | '？' | '।' | '॥' | '؟' | '۔')
}

/// After the last sentence that is followed by another word.
fn last_end(text: &str) -> Option<usize> {
    let mut end = None;
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let after = at + c.len_utf8();
        let Some(&(_, next)) = chars.peek() else { break };
        // "3.5" and "example.com" go on. Scripts without spaces have marks of their own.
        let over = next.is_whitespace() || matches!(c, '。' | '！' | '？');
        if ends_sentence(c) && over && !ends_sentence(next) && !is_short_form(&text[..at]) && !text[after..].trim().is_empty() {
            end = Some(after);
        }
    }
    end
}

/// "Dr." and "J." end no sentence.
fn is_short_form(before: &str) -> bool {
    let word = before.rsplit(|c: char| c.is_whitespace()).next().unwrap_or("");
    let letters = word.chars().filter(|c| c.is_alphabetic()).count();
    (letters == 1 && word.chars().count() == 1 && word.chars().all(|c| c.is_ascii_uppercase()) && word != "I")
        || ["dr", "mr", "mrs", "ms", "prof", "st", "vs", "no", "e.g", "i.e", "bzw", "z.b"].contains(&word.to_lowercase().as_str())
}

fn long_cut(text: &str) -> Option<usize> {
    if text.chars().count() < LONG {
        return None;
    }
    text.char_indices()
        .rfind(|(at, c)| matches!(c, ',' | ';' | '،' | '，' | '、') && *at >= text.len() / 3 && text[at + c.len_utf8()..].trim().len() > 1)
        .map(|(at, c)| at + c.len_utf8())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sentence_waits_until_it_is_over() {
        let mut sentences = Sentences::default();
        assert_eq!(sentences.next("Hello", false), None);
        assert_eq!(sentences.next("Hello there.", false), None, "may still go on");
        assert_eq!(sentences.next("Hello there. How are", false).as_deref(), Some("Hello there."));
        assert_eq!(sentences.next("Hello there. How are you", false), None);
        assert_eq!(sentences.next("Hello there. How are you?", true).as_deref(), Some("How are you?"));
        assert_eq!(sentences.next("Hello there. How are you?", true), None, "never twice");
        assert_eq!(sentences.next("Hello there. How are you? Fine", true).as_deref(), Some("Fine"));
    }

    #[test]
    fn numbers_addresses_and_short_forms_do_not_end_one() {
        for text in ["It costs 3.5 euros and", "Write to me at example.com today", "I saw Dr. Smith and", "Ask J. Miller about"] {
            assert_eq!(Sentences::default().next(text, false), None, "{text}");
        }
        assert_eq!(Sentences::default().next("It was me. Or I. Then", false).as_deref(), Some("It was me. Or I."));
    }

    #[test]
    fn other_scripts_and_long_sentences_are_cut_too() {
        assert_eq!(Sentences::default().next("你好。你在", false).as_deref(), Some("你好。"));
        assert_eq!(Sentences::default().next("আমি যাই। তুমি", false).as_deref(), Some("আমি যাই।"));
        let long = format!("{} and the end, which", "one two three four, ".repeat(10));
        let mut sentences = Sentences::default();
        let first = sentences.next(&long, false).unwrap();
        let rest = sentences.next(&long, true).unwrap();
        assert_eq!(format!("{first} {rest}").split_whitespace().collect::<Vec<_>>(), long.split_whitespace().collect::<Vec<_>>());
    }
}
