//! Punctuation said out loud: "Komma", "point d'interrogation", "nueva línea".

use super::language;
use lazy_static::lazy_static;
use regex::Regex;

struct Language {
    code: &'static str,
    /// What is said, as a regular expression, and what is written.
    marks: &'static [(&'static str, &'static str)],
    /// After one of these the word is a word: "the period", "ein Punkt".
    articles: &'static [&'static str],
}

const LANGUAGES: &[Language] = &[
    Language {
        code: "en",
        marks: &[
            (r"question mark", "?"), (r"exclamation (?:mark|point)", "!"), (r"semicolon|semi colon", ";"),
            (r"colon", ":"), (r"comma", ","), (r"period|full stop", "."),
            (r"open parenthesis|open bracket", "("), (r"close parenthesis|close bracket", ")"),
            (r"open quotes?", "“"), (r"close quotes?", "”"),
        ],
        articles: &["a", "an", "the", "this", "that", "each", "every", "no", "any", "one", "of", "in", "my", "our", "your", "his", "her", "their", "for", "insert"],
    },
    Language {
        code: "de",
        marks: &[
            (r"neuer absatz", "\n\n"), (r"neue zeile", "\n"), (r"fragezeichen", "?"), (r"ausrufe?zeichen", "!"),
            (r"strichpunkt|semikolon", ";"), (r"doppelpunkt", ":"), (r"komma", ","), (r"punkt", "."),
            (r"klammer auf", "("), (r"klammer zu", ")"), (r"anführungszeichen (?:auf|unten)", "„"), (r"anführungszeichen (?:zu|oben)", "“"),
        ],
        articles: &["der", "die", "das", "den", "dem", "des", "ein", "eine", "einen", "einem", "einer", "kein", "keinen", "jeder", "jeden", "dieser", "diesen", "diesem", "zum", "vom", "am", "im", "auf", "erster", "nächster", "nächsten", "ersten", "letzten", "mein", "unser", "ihr"],
    },
    Language {
        code: "fr",
        marks: &[
            (r"nouveau paragraphe", "\n\n"), (r"nouvelle ligne|à la ligne|retour à la ligne", "\n"),
            (r"point d['’] ?interrogation", "?"), (r"point d['’] ?exclamation", "!"), (r"points de suspension", "…"),
            (r"point[- ]virgule", ";"), (r"deux[- ]points", ":"), (r"virgule", ","), (r"point", "."),
            (r"ouvrir la parenthèse|ouvrez la parenthèse|parenthèse ouvrante", "("), (r"fermer la parenthèse|fermez la parenthèse|parenthèse fermante", ")"),
            (r"ouvrir les guillemets|ouvrez les guillemets", "«"), (r"fermer les guillemets|fermez les guillemets", "»"),
        ],
        articles: &["le", "la", "les", "l", "un", "une", "des", "du", "de", "ce", "cette", "ces", "au", "aux", "mon", "ma", "notre", "votre", "son", "sa", "quel", "quelle", "chaque", "aucun", "à", "ne", "premier", "dernier", "dernière", "premières"],
    },
    Language {
        code: "es",
        marks: &[
            (r"punto y aparte", ".\n\n"), (r"nuevo párrafo", "\n\n"), (r"nueva línea", "\n"), (r"puntos suspensivos", "…"),
            (r"abrir interrogación|abre interrogación", "¿"), (r"cerrar interrogación|cierra interrogación|signo de interrogación", "?"),
            (r"abrir exclamación|abre exclamación", "¡"), (r"cerrar exclamación|cierra exclamación|signo de exclamación", "!"),
            (r"punto y coma", ";"), (r"dos puntos", ":"), (r"coma", ","), (r"punto y seguido|punto", "."),
            (r"abrir paréntesis|abre paréntesis", "("), (r"cerrar paréntesis|cierra paréntesis", ")"),
            (r"abrir comillas|abre comillas", "«"), (r"cerrar comillas|cierra comillas", "»"),
        ],
        articles: &["el", "la", "los", "las", "un", "una", "unos", "este", "esta", "ese", "esa", "del", "al", "de", "en", "mi", "nuestro", "su", "cada", "ningún", "qué", "a", "primer", "último", "que"],
    },
    Language {
        code: "it",
        marks: &[
            (r"nuovo paragrafo", "\n\n"), (r"nuova riga|a capo", "\n"), (r"punto interrogativo|punto di domanda", "?"),
            (r"punto esclamativo", "!"), (r"puntini di sospensione", "…"), (r"punto e virgola", ";"), (r"due punti", ":"),
            (r"virgola", ","), (r"punto", "."), (r"apri parentesi|aperta parentesi", "("), (r"chiudi parentesi|chiusa parentesi", ")"),
            (r"apri virgolette|aperte virgolette", "«"), (r"chiudi virgolette|chiuse virgolette", "»"),
        ],
        articles: &["il", "lo", "la", "i", "gli", "le", "un", "una", "uno", "questo", "questa", "quel", "quella", "del", "della", "al", "alla", "nel", "dal", "sul", "di", "a", "mio", "nostro", "suo", "ogni", "nessun", "che", "primo", "ultimo"],
    },
    Language {
        code: "pt",
        marks: &[
            (r"novo parágrafo", "\n\n"), (r"nova linha", "\n"), (r"ponto de interrogação", "?"), (r"ponto de exclamação", "!"),
            (r"reticências", "…"), (r"ponto e vírgula", ";"), (r"dois pontos", ":"), (r"vírgula", ","), (r"ponto final|ponto", "."),
            (r"abrir parênteses|abre parênteses", "("), (r"fechar parênteses|fecha parênteses", ")"),
            (r"abrir aspas|abre aspas", "“"), (r"fechar aspas|fecha aspas", "”"),
        ],
        articles: &["o", "a", "os", "as", "um", "uma", "este", "esta", "esse", "essa", "do", "da", "ao", "no", "na", "de", "em", "meu", "nosso", "seu", "cada", "nenhum", "que", "primeiro", "último"],
    },
    Language {
        code: "nl",
        marks: &[
            (r"nieuwe alinea", "\n\n"), (r"nieuwe regel", "\n"), (r"vraagteken", "?"), (r"uitroepteken", "!"),
            (r"punt[- ]?komma", ";"), (r"dubbele punt", ":"), (r"komma", ","), (r"punt", "."),
            (r"haakje openen", "("), (r"haakje sluiten", ")"), (r"aanhalingstekens? openen", "“"), (r"aanhalingstekens? sluiten", "”"),
        ],
        articles: &["de", "het", "een", "dit", "dat", "deze", "die", "geen", "elk", "elke", "ieder", "op", "van", "mijn", "ons", "onze", "zijn", "haar", "eerste", "laatste", "volgende", "welk"],
    },
    Language {
        code: "pl",
        marks: &[
            (r"nowy akapit", "\n\n"), (r"nowa linia|nowy wiersz", "\n"), (r"znak zapytania|pytajnik", "?"), (r"wykrzyknik", "!"),
            (r"wielokropek", "…"), (r"średnik", ";"), (r"dwukropek", ":"), (r"przecinek", ","), (r"kropka", "."),
            (r"otwórz nawias", "("), (r"zamknij nawias", ")"), (r"otwórz cudzysłów", "„"), (r"zamknij cudzysłów", "”"),
        ],
        articles: &["ten", "ta", "to", "jeden", "jedna", "każdy", "każda", "żaden", "mój", "moja", "nasz", "nasza", "pierwszy", "ostatni", "ostatnia", "czerwona", "mała"],
    },
    Language {
        code: "ru",
        marks: &[
            (r"новый абзац", "\n\n"), (r"новая строка|с новой строки", "\n"), (r"вопросительный знак|знак вопроса", "?"),
            (r"восклицательный знак", "!"), (r"многоточие", "…"), (r"точка с запятой", ";"), (r"двоеточие", ":"),
            (r"запятая", ","), (r"точка", "."), (r"открыть скобку|открывающая скобка", "("), (r"закрыть скобку|закрывающая скобка", ")"),
            (r"открыть кавычки", "«"), (r"закрыть кавычки", "»"),
        ],
        articles: &["эта", "этот", "это", "та", "одна", "один", "каждая", "моя", "наша", "первая", "последняя", "самая", "главная", "следующая"],
    },
];

/// Languages in which punctuation can be said out loud.
pub fn languages() -> impl Iterator<Item = &'static str> {
    LANGUAGES.iter().map(|l| l.code)
}

struct Rules {
    language: &'static Language,
    pattern: Regex,
    marks: Vec<(Regex, &'static str)>,
}

lazy_static! {
    static ref RULES: Vec<Rules> = LANGUAGES
        .iter()
        .map(|language| {
            // Recognisers put marks of their own around a word said alone: "Hallo, Komma, wie".
            let any: Vec<&str> = language.marks.iter().map(|(said, _)| *said).collect();
            Rules {
                language,
                pattern: Regex::new(&format!(r"(?i)[ \t]*[,.;:!?…]*[ \t]*\b({})\b[,.;:!?…]*[ \t]*", any.join("|"))).unwrap(),
                marks: language
                    .marks
                    .iter()
                    .map(|(said, mark)| (Regex::new(&format!(r"(?i)^(?:{said})$")).unwrap(), *mark))
                    .collect(),
            }
        })
        .collect();
}

fn rules(code: &str) -> Option<&'static Rules> {
    RULES.iter().find(|r| r.language.code == code)
}

/// Phrases of several words, which live typing must not type before they are complete.
pub fn phrases(chosen: &str) -> Vec<String> {
    LANGUAGES
        .iter()
        .filter(|l| l.code == chosen || chosen == "auto")
        .flat_map(|l| l.marks.iter().flat_map(|(said, _)| said.split('|')))
        .filter(|said| said.contains(' ') && !said.contains(['(', '[', '?']))
        .map(str::to_string)
        .collect()
}

/// Replace spoken punctuation in `text`. `chosen` is the dictation language or "auto".
pub fn apply(text: &str, chosen: &str) -> String {
    let Some(rules) = language::resolve(chosen, text).and_then(rules) else {
        return text.to_string();
    };
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    for found in rules.pattern.captures_iter(text) {
        let (whole, said) = (found.get(0).unwrap(), found.get(1).unwrap());
        let Some(mark) = rules.marks.iter().find(|(p, _)| p.is_match(said.as_str())).map(|(_, mark)| *mark) else {
            continue;
        };
        // "Was ist das Fragezeichen": at the end of a sentence these are always marks.
        let ends = matches!(mark, "?" | "!")
            && (text[whole.end()..].is_empty() || text[said.end()..].starts_with(['.', '?', '!', '\n']));
        if !ends && is_a_word(&text[..whole.start()], &text[whole.start()..said.start()], rules.language.articles) {
            continue;
        }
        out.push_str(&text[from..whole.start()]);
        if mark.starts_with('\n') || opens(mark, rules.language.code) {
            // These end or start something, so what came before keeps its own mark.
            out.push_str(text[whole.start()..said.start()].trim());
        }
        place(&mut out, mark, rules.language.code);
        from = whole.end();
    }
    let rest = &text[from..];
    if from > 0 && (rest.is_empty() || rest.starts_with('\n')) {
        out.truncate(out.trim_end_matches(' ').len());
    }
    out.push_str(rest);
    out
}

/// Words that come between an article and "point" or "period" in an ordinary sentence.
const ADJECTIVES: &[&str] = &[
    "good", "main", "trial", "first", "last", "next", "same", "long", "short", "time", "important", "whole",
    "guter", "guten", "wichtiger", "wichtigen", "erster", "ersten", "letzten", "nächster", "nächsten",
    "bon", "premier", "dernier", "seul", "buen", "primer", "último", "gran", "buon", "primo", "ultimo", "bom", "primeiro",
    "goed", "eerste", "laatste", "belangrijk", "dobry", "ważny", "ostatni", "главная", "последняя", "следующая", "важная",
];

/// "the last period" is about a period. A pause before it ("the end. Period.") says otherwise.
fn is_a_word(before: &str, between: &str, articles: &[&str]) -> bool {
    if !between.trim().is_empty() {
        return false;
    }
    let mut words = before
        .rsplit(['.', ',', '!', '?', ';', ':', '\n'])
        .next()
        .unwrap_or(before)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .rev()
        .map(str::to_lowercase);
    let Some(last) = words.next() else { return false };
    articles.contains(&last.as_str())
        || (ADJECTIVES.contains(&last.as_str()) && words.next().is_some_and(|w| articles.contains(&w.as_str())))
}

/// Brackets and quotes that open something.
fn opens(mark: &str, language: &str) -> bool {
    matches!(mark, "(" | "„" | "«" | "¿" | "¡") || (mark == "“" && language != "de")
}

fn place(out: &mut String, mark: &str, language: &str) {
    if opens(mark, language) {
        if !out.is_empty() && !out.ends_with([' ', '\n']) {
            out.push(' ');
        }
        out.push_str(mark);
        if mark == "«" && language == "fr" {
            out.push(' ');
        }
        return;
    }
    out.truncate(out.trim_end_matches(' ').len());
    if mark.contains('\n') {
        out.push_str(mark);
        return;
    }
    // French puts a space before these.
    if language == "fr" && matches!(mark, "?" | "!" | ";" | ":" | "»") {
        out.push(' ');
    }
    out.push_str(mark);
    out.push(' ');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_are_written_in_every_language() {
        for (language, said, written) in [
            ("en", "hello comma how are you question mark", "hello, how are you?"),
            ("de", "Hallo Komma wie geht es dir Fragezeichen", "Hallo, wie geht es dir?"),
            ("fr", "Bonjour virgule comment vas-tu point d'interrogation", "Bonjour, comment vas-tu ?"),
            ("es", "abrir interrogación cómo estás signo de interrogación", "¿cómo estás?"),
            ("it", "Ciao virgola come stai punto interrogativo", "Ciao, come stai?"),
            ("pt", "Olá vírgula tudo bem ponto de interrogação", "Olá, tudo bem?"),
            ("nl", "Hallo komma hoe gaat het vraagteken", "Hallo, hoe gaat het?"),
            ("pl", "Cześć przecinek co słychać znak zapytania", "Cześć, co słychać?"),
            ("de", "Was ist das Fragezeichen", "Was ist das?"),
            ("ru", "Привет запятая как дела вопросительный знак", "Привет, как дела?"),
            ("de", "Erstens Doppelpunkt ja neue Zeile zweitens nein Punkt", "Erstens: ja\nzweitens nein."),
            ("fr", "il a dit ouvrir les guillemets oui fermer les guillemets", "il a dit « oui »"),
            ("de", "er sagte Anführungszeichen auf ja Anführungszeichen zu", "er sagte „ja“"),
            ("en", "I want a coffee period", "I want a coffee."),
            ("en", "see open bracket page two close bracket period", "see (page two)."),
        ] {
            assert_eq!(apply(said, language), written);
        }
    }

    #[test]
    fn marks_the_recogniser_added_disappear() {
        assert_eq!(apply("Hallo, Komma, wie geht es dir, Fragezeichen.", "de"), "Hallo, wie geht es dir?");
        assert_eq!(apply("Danke. Neue Zeile. Viele Grüße", "de"), "Danke.\nViele Grüße");
        assert_eq!(apply("Gracias. Punto. Nueva línea. Saludos", "es"), "Gracias.\nSaludos");
    }

    #[test]
    fn the_same_words_in_a_sentence_stay() {
        for (language, text) in [
            ("en", "the trial period ends on Monday"),
            ("en", "put a comma there"),
            ("de", "Das ist ein guter Punkt"),
            ("de", "Der Punkt ist klar"),
            ("fr", "C'est un bon point"),
            ("es", "Ese es el punto principal"),
            ("it", "Questo è un punto importante"),
            ("nl", "Dat is een goed punt"),
            ("ru", "Это главная точка"),
        ] {
            assert_eq!(apply(text, language), text);
        }
    }

    #[test]
    fn auto_follows_the_words_and_unknown_languages_are_left_alone() {
        assert_eq!(apply("Ich habe das nicht Komma aber wir haben es Punkt", "auto"), "Ich habe das nicht, aber wir haben es.");
        assert_eq!(apply("komma punkt", "ja"), "komma punkt");
        assert_eq!(apply("Hallo Komma", "auto"), "Hallo Komma");
    }
}
