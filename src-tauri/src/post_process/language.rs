//! A rough guess at the language of a dictation, for people whose dictation language is "auto".

/// Very common words that are rare or absent in the other languages of this list.
const COMMON: &[(&str, &[&str])] = &[
    ("en", &["the", "and", "is", "you", "to", "of", "that", "it", "we", "are", "with", "this", "have", "my", "be", "not", "what"]),
    ("de", &["der", "die", "das", "und", "ist", "ich", "nicht", "wir", "mit", "ein", "eine", "zu", "auf", "für", "sie", "es", "den", "dem", "haben"]),
    ("fr", &["le", "les", "est", "et", "je", "nous", "vous", "pas", "une", "des", "du", "pour", "dans", "avec", "ce", "sur", "il", "c'est"]),
    ("es", &["el", "los", "las", "y", "es", "que", "en", "una", "para", "con", "por", "pero", "muy", "esto", "del", "yo", "está"]),
    ("it", &["il", "gli", "è", "che", "di", "non", "una", "per", "sono", "della", "questo", "ma", "anche", "ho", "abbiamo", "nel"]),
    ("pt", &["o", "os", "é", "que", "não", "uma", "para", "com", "você", "isso", "mas", "em", "do", "da", "eu", "muito", "está"]),
    ("nl", &["de", "het", "een", "en", "is", "ik", "niet", "wij", "met", "van", "dat", "voor", "op", "zijn", "maar", "we", "ook"]),
    ("pl", &["i", "jest", "nie", "się", "że", "na", "to", "z", "do", "jak", "ale", "mam", "już", "tak", "jestem", "dla"]),
    ("ru", &["и", "в", "не", "на", "я", "что", "это", "мы", "как", "но", "с", "для", "он", "она", "у", "вы"]),
];

/// The language of `text`, if the words leave little doubt.
pub fn guess(text: &str) -> Option<&'static str> {
    let text = text.to_lowercase();
    let words: Vec<&str> = text
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
        .collect();
    let mut scores: Vec<(usize, &'static str)> = COMMON
        .iter()
        .map(|(language, common)| (words.iter().filter(|w| common.contains(w)).count(), *language))
        .collect();
    scores.sort_by(|a, b| b.0.cmp(&a.0));
    (scores[0].0 >= 2 && scores[0].0 > scores[1].0).then_some(scores[0].1)
}

/// The language to format `text` in: the chosen one, or a guess when that is "auto".
pub fn resolve<'a>(chosen: &'a str, text: &str) -> Option<&'a str> {
    match chosen {
        "" | "auto" => guess(text),
        chosen => Some(chosen),
    }
}

#[cfg(test)]
mod tests {
    use super::guess;

    #[test]
    fn tells_languages_apart() {
        for (language, text) in [
            ("en", "This is what we have to do"),
            ("de", "Ich habe das nicht auf dem Tisch"),
            ("fr", "Je pense que nous avons une réunion dans le bureau"),
            ("es", "El informe está en la mesa y es para los clientes"),
            ("it", "Questo è il documento che abbiamo per gli ospiti"),
            ("pt", "Eu não sei o que você quer com isso"),
            ("nl", "Ik heb het niet met de trein van gisteren"),
            ("pl", "To jest dobre ale nie mam czasu na to"),
            ("ru", "Я не знаю что это и как"),
        ] {
            assert_eq!(guess(text), Some(language), "{text}");
        }
        assert_eq!(guess("Hallo"), None);
        assert_eq!(guess(""), None);
    }
}
