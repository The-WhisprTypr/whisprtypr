use regex::Regex;
use std::collections::HashMap;

pub mod casing;
pub mod fillers;
pub mod language;
pub mod patterns;
pub mod punctuation;
pub mod snippets;

pub use casing::*;
pub use patterns::*;

#[derive(Debug, Clone, Default)]
pub struct VocabularyEntry {
    pub spoken: String,
    pub written: String,
}

impl VocabularyEntry {
    pub fn new(spoken: impl Into<String>, written: impl Into<String>) -> Self {
        Self {
            spoken: spoken.into(),
            written: written.into(),
        }
    }
}

/// Which parts of the pipeline to run on a piece of dictated text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessOptions {
    /// Turn phrases such as "press enter" or "undo that" into `[[ENTER]]` / `[[UNDO]]` markers.
    pub key_commands: bool,
    /// Treat the text as source code: "function get user", "open index dot ts", "camel case ...".
    /// Off for ordinary dictation, where "class", "colon" and "let" are just words.
    pub code: bool,
}

pub struct PostProcessor {
    keywords: HashMap<String, String>,
    file_extensions: Vec<&'static str>,
    vocabulary: Vec<(Regex, String)>,
    /// Dictation language, when punctuation is said out loud.
    spoken_punctuation: Option<String>,
    /// Dictation language, when "um" and the like are taken out.
    fillers: Option<String>,
}

impl PostProcessor {
    pub fn new() -> Self {
        let mut keywords = HashMap::new();

        // Only words that are never the start of an ordinary sentence: "If", "This" or "For"
        // would otherwise lose their capital letter.
        let kw_list = [
            "const", "var", "struct", "enum", "async", "await", "typeof", "instanceof", "null",
            "undefined", "nil", "true", "false", "class", "bool", "boolean", "int", "println",
        ];

        for kw in kw_list {
            keywords.insert(kw.to_lowercase(), kw.to_string());
        }

        Self {
            keywords,
            file_extensions: vec![
                "js", "ts", "tsx", "jsx", "rs", "py", "go", "rb", "java", "cpp", "c", "h", "hpp",
                "css", "scss", "sass", "less", "html", "htm", "json", "yaml", "yml", "toml", "xml",
                "md", "txt", "sh", "bash", "zsh", "fish", "sql", "vue", "svelte", "astro", "php",
                "swift", "kt", "scala", "ex", "exs", "erl", "hs", "ml", "fs", "clj", "lisp", "r",
                "jl", "lua", "pl", "pm",
            ],
            vocabulary: Vec::new(),
            spoken_punctuation: None,
            fillers: None,
        }
    }

    pub fn with_vocabulary(entries: &[VocabularyEntry]) -> Self {
        let mut pp = Self::new();
        pp.set_vocabulary(entries);
        pp
    }

    /// Write a comma for "comma", in the given language or "auto".
    pub fn spoken_punctuation(mut self, language: Option<&str>) -> Self {
        self.spoken_punctuation = language.map(str::to_string);
        self
    }

    /// Take out fillers and stumbles, in the given language or "auto".
    pub fn without_fillers(mut self, language: Option<&str>) -> Self {
        self.fillers = language.map(str::to_string);
        self
    }

    pub fn set_vocabulary(&mut self, entries: &[VocabularyEntry]) {
        let mut compiled: Vec<(Regex, String)> = entries
            .iter()
            .filter(|e| !e.spoken.trim().is_empty() && !e.written.is_empty())
            .filter_map(|e| {
                let escaped = regex::escape(e.spoken.trim());
                let pattern = format!(r"(?i)\b{}\b", escaped);
                Regex::new(&pattern).ok().map(|re| (re, e.written.clone()))
            })
            .collect();

        compiled.sort_by(|a, b| b.0.as_str().len().cmp(&a.0.as_str().len()));
        self.vocabulary = compiled;
    }

    fn apply_vocabulary(&self, text: &str) -> (String, Vec<(String, String)>) {
        if self.vocabulary.is_empty() {
            return (text.to_string(), Vec::new());
        }
        let mut result = text.to_string();
        let mut restore_map: Vec<(String, String)> = Vec::new();
        for (i, (pattern, replacement)) in self.vocabulary.iter().enumerate() {
            let placeholder = format!("\u{E000}VOCAB{}\u{E000}", i);
            restore_map.push((placeholder.clone(), replacement.clone()));
            result = pattern
                .replace_all(&result, placeholder.as_str())
                .to_string();
        }
        (result, restore_map)
    }

    /// Run everything, including key commands and code formatting.
    pub fn process(&self, text: &str) -> String {
        self.process_with(
            text,
            ProcessOptions {
                key_commands: true,
                code: true,
            },
        )
    }

    pub fn process_with(&self, text: &str, options: ProcessOptions) -> String {
        let mut text = text.to_string();
        if let Some(language) = &self.fillers {
            text = fillers::remove(&text, language);
        }
        let mut result = self.process_text_commands(&text);
        if let Some(language) = &self.spoken_punctuation {
            result = punctuation::apply(&result, language);
        }
        if options.code {
            result = COMMAND_CAP
                .replace_all(&result, |caps: &regex::Captures| capitalize(&caps[1]))
                .to_string();
        }
        if options.key_commands {
            result = self.process_key_commands(&result);
        }

        let (vocab_result, restore_map) = self.apply_vocabulary(&result);
        result = vocab_result;

        if options.code {
            result = self.process_explicit_casing(&result);
            result = self.process_functions(&result);
            result = self.process_file_mentions(&result);
            result = self.process_file_paths(&result);

            result = self.process_variables(&result);
            result = self.process_classes(&result);
            result = self.process_symbols(&result);
        } else {
            result = SPOKEN_ADDRESS_PATTERN
                .replace_all(&result, |caps: &regex::Captures| {
                    format!("{}.{}", &caps[1], caps[2].to_lowercase())
                })
                .to_string();
        }

        result = self.fix_sentence_casing(&result);

        let abbreviations: &Regex = if options.code {
            &ABBREV_PATTERN
        } else {
            &PROSE_ABBREV_PATTERN
        };
        result = self.process_abbreviations(&result, abbreviations);
        if options.code {
            result = self.process_keywords(&result);
        }
        result = self.cleanup_whitespace(&result);

        for (placeholder, replacement) in &restore_map {
            result = result.replace(placeholder, replacement);
        }

        result
    }

    pub fn extract_voice_commands(&self, text: &str) -> String {
        let mut result = self.process_key_commands(&self.process_text_commands(text));
        let (vocab_result, restore_map) = self.apply_vocabulary(&result);
        result = vocab_result;
        for (placeholder, replacement) in &restore_map {
            result = result.replace(placeholder, replacement);
        }
        result
    }

    /// Phrases that insert text or change its case. They never press a key, so they are safe
    /// even when voice commands are switched off.
    fn process_text_commands(&self, text: &str) -> String {
        let mut result = text.to_string();

        result = COMMAND_ALL_CAPS
            .replace_all(&result, |caps: &regex::Captures| caps[1].to_uppercase())
            .to_string();

        result = COMMAND_NO_CAPS
            .replace_all(&result, |caps: &regex::Captures| caps[1].to_lowercase())
            .to_string();

        result = replace_line_break(&result, &NEW_PARAGRAPH_PATTERN, "\n\n");
        result = replace_line_break(&result, &NEWLINE_PATTERN, "\n");

        result = COMMAND_ELLIPSIS.replace_all(&result, "...").to_string();
        result = COMMAND_QUESTION_MARK.replace_all(&result, "?").to_string();
        result = COMMAND_EXCLAMATION.replace_all(&result, "!").to_string();
        result = COMMAND_OPEN_QUOTE.replace_all(&result, "\"").to_string();
        result = COMMAND_CLOSE_QUOTE.replace_all(&result, "\"").to_string();
        result = COMMAND_SINGLE_QUOTE.replace_all(&result, "'").to_string();
        result = COMMAND_QUOTE.replace_all(&result, "\"").to_string();
        result = COMMAND_APOSTROPHE.replace_all(&result, "'").to_string();
        result = COMMAND_COMMA.replace_all(&result, ",").to_string();
        result = COMMAND_PERIOD.replace_all(&result, ".").to_string();

        result = COMMAND_AMPERSAND.replace_all(&result, "&").to_string();
        result = COMMAND_AT_SIGN.replace_all(&result, "@").to_string();
        result = COMMAND_HASH.replace_all(&result, "#").to_string();
        result = COMMAND_PERCENT.replace_all(&result, "%").to_string();
        result = COMMAND_DOLLAR.replace_all(&result, "$").to_string();
        result = COMMAND_ASTERISK.replace_all(&result, "*").to_string();
        result = COMMAND_PLUS.replace_all(&result, "+").to_string();
        result = COMMAND_MINUS.replace_all(&result, "-").to_string();
        result = COMMAND_TILDE.replace_all(&result, "~").to_string();
        result = COMMAND_CARET.replace_all(&result, "^").to_string();
        result = COMMAND_PIPE.replace_all(&result, "|").to_string();
        result = COMMAND_LESS_THAN.replace_all(&result, "<").to_string();
        result = COMMAND_GREATER_THAN.replace_all(&result, ">").to_string();

        result = COMMAND_NO_SPACE.replace_all(&result, "").to_string();
        result = COMMAND_SPACE.replace_all(&result, " ").to_string();

        result
    }

    /// Turn spoken key commands into markers.
    ///
    /// A command counts only when it is said on its own: it has to fill a whole clause (between
    /// punctuation, line breaks or the ends of the text). "I am going home" and "copy this to
    /// Anna" therefore stay as they are. Explicit wording ("press enter", "scratch that") works
    /// anywhere.
    fn process_key_commands(&self, text: &str) -> String {
        let mut result = String::with_capacity(text.len());
        let mut clause_start = 0;
        for (index, c) in text.char_indices() {
            if matches!(c, '.' | ',' | '!' | '?' | ';' | '\n' | '\u{0964}') {
                let end = index + c.len_utf8();
                push_clause(&mut result, &text[clause_start..index], &text[index..end]);
                clause_start = end;
            }
        }
        push_clause(&mut result, &text[clause_start..], "");
        result
    }

    fn process_explicit_casing(&self, text: &str) -> String {
        let mut result = text.to_string();

        result = CAMEL_CASE_PATTERN
            .replace_all(&result, |caps: &regex::Captures| to_camel_case(&caps[1]))
            .to_string();

        result = SNAKE_CASE_PATTERN
            .replace_all(&result, |caps: &regex::Captures| to_snake_case(&caps[1]))
            .to_string();

        result = PASCAL_CASE_PATTERN
            .replace_all(&result, |caps: &regex::Captures| to_pascal_case(&caps[1]))
            .to_string();

        result = KEBAB_CASE_PATTERN
            .replace_all(&result, |caps: &regex::Captures| to_kebab_case(&caps[1]))
            .to_string();

        result = CONSTANT_CASE_PATTERN
            .replace_all(&result, |caps: &regex::Captures| to_constant_case(&caps[2]))
            .to_string();

        result
    }

    fn process_functions(&self, text: &str) -> String {
        FUNCTION_PATTERN
            .replace_all(text, |caps: &regex::Captures| {
                let name = to_camel_case(&caps[2]);
                format!("{}()", name)
            })
            .to_string()
    }

    fn process_file_mentions(&self, text: &str) -> String {
        let mut result = text.to_string();

        result = FILE_MENTION_PATTERN
            .replace_all(&result, |caps: &regex::Captures| {
                let preposition = &caps[1];
                let filename = caps[2].to_lowercase();
                let ext = caps[3].to_lowercase();
                format!("{} @{}.{}", preposition, filename, ext)
            })
            .to_string();

        result = STANDALONE_FILE_MENTION_PATTERN
            .replace_all(&result, |caps: &regex::Captures| {
                let filename = caps[1].to_lowercase();
                let ext = caps[2].to_lowercase();
                format!("@{}.{}", filename, ext)
            })
            .to_string();

        result
    }

    fn process_file_paths(&self, text: &str) -> String {
        let mut result = FILE_PATH_PATTERN
            .replace_all(text, |caps: &regex::Captures| {
                format!("@{}.{}", caps[1].to_lowercase(), caps[2].to_lowercase())
            })
            .to_string();

        result = FILE_WITH_PERIOD_PATTERN
            .replace_all(&result, |caps: &regex::Captures| {
                let filename = &caps[1];
                let ext = caps[2].to_lowercase();

                if FILE_EXTENSIONS.contains(&ext.as_str()) {
                    format!("@{}.{}", filename.to_lowercase(), ext)
                } else {
                    format!("{}.{}", filename, &caps[2])
                }
            })
            .to_string();

        result = result.replace("@@", "@");

        result
    }

    fn process_variables(&self, text: &str) -> String {
        VARIABLE_PATTERN
            .replace_all(text, |caps: &regex::Captures| {
                let keyword = caps[1].to_lowercase();
                let name = to_camel_case(&caps[2]);
                format!("{} {}", keyword, name)
            })
            .to_string()
    }

    fn process_classes(&self, text: &str) -> String {
        CLASS_PATTERN
            .replace_all(text, |caps: &regex::Captures| {
                let name = to_pascal_case(&caps[1]);
                format!("class {}", name)
            })
            .to_string()
    }

    fn process_symbols(&self, text: &str) -> String {
        let mut result = text.to_string();

        result = SEMICOLON_PATTERN.replace_all(&result, ";").to_string();
        result = BACKSLASH_PATTERN.replace_all(&result, "\\").to_string();
        result = SLASH_PATTERN.replace_all(&result, "/").to_string();
        result = UNDERSCORE_PATTERN.replace_all(&result, "_").to_string();
        result = HYPHEN_PATTERN.replace_all(&result, "-").to_string();
        result = COLON_PATTERN.replace_all(&result, ":").to_string();
        result = ARROW_PATTERN.replace_all(&result, "=>").to_string();
        result = EQUALS_PATTERN.replace_all(&result, "=").to_string();

        result = OPEN_PAREN_PATTERN.replace_all(&result, "(").to_string();
        result = CLOSE_PAREN_PATTERN.replace_all(&result, ")").to_string();
        result = OPEN_BRACE_PATTERN.replace_all(&result, "{").to_string();
        result = CLOSE_BRACE_PATTERN.replace_all(&result, "}").to_string();
        result = OPEN_SQUARE_PATTERN.replace_all(&result, "[").to_string();
        result = CLOSE_SQUARE_PATTERN.replace_all(&result, "]").to_string();

        result = TAB_PATTERN.replace_all(&result, "\t").to_string();

        result = self.process_standalone_dots(&result);

        result
    }

    fn process_standalone_dots(&self, text: &str) -> String {
        let mut lines_result = Vec::new();

        for line in text.split('\n') {
            let mut line_result = String::new();
            let words: Vec<&str> = line.split_whitespace().collect();

            for (i, word) in words.iter().enumerate() {
                if i > 0 {
                    line_result.push(' ');
                }

                let lower = word.to_lowercase();
                if lower == "dot" || lower == "period" {
                    let next_is_ext = words
                        .get(i + 1)
                        .map(|w| self.file_extensions.contains(&w.to_lowercase().as_str()))
                        .unwrap_or(false);

                    if next_is_ext {
                        line_result.push_str(word);
                    } else {
                        line_result.push('.');
                    }
                } else {
                    line_result.push_str(word);
                }
            }

            lines_result.push(line_result);
        }

        lines_result.join("\n")
    }

    fn process_abbreviations(&self, text: &str, pattern: &Regex) -> String {
        let mut result = String::new();
        let mut last_end = 0;

        for cap in pattern.captures_iter(text) {
            let m = cap.get(1).unwrap();
            let start = m.start();

            let is_file_ext = matches!(text[..start].chars().last(), Some('@' | '.'));

            result.push_str(&text[last_end..start]);

            if is_file_ext {
                result.push_str(&m.as_str().to_lowercase());
            } else {
                result.push_str(&m.as_str().to_uppercase());
            }

            last_end = m.end();
        }

        result.push_str(&text[last_end..]);
        result
    }

    fn process_keywords(&self, text: &str) -> String {
        let mut result = String::new();
        let mut last_end = 0;

        for (i, c) in text.char_indices() {
            if c.is_alphabetic()
                && (i == 0
                    || !text[..i]
                        .chars()
                        .last()
                        .map(|p| p.is_alphanumeric())
                        .unwrap_or(false))
            {
                let word_start = i;
                let word_end = text[i..]
                    .char_indices()
                    .find(|(_, c)| !c.is_alphanumeric())
                    .map(|(j, _)| i + j)
                    .unwrap_or(text.len());

                let word = &text[word_start..word_end];
                let lower = word.to_lowercase();

                if let Some(proper_case) = self.keywords.get(&lower) {
                    result.push_str(&text[last_end..word_start]);
                    result.push_str(proper_case);
                    last_end = word_end;
                }
            }
        }

        result.push_str(&text[last_end..]);

        if result.is_empty() {
            text.to_string()
        } else {
            result
        }
    }

    fn fix_sentence_casing(&self, text: &str) -> String {
        let mut result = String::new();
        let mut capitalize_next = true;
        let chars: Vec<char> = text.chars().collect();

        for (i, &c) in chars.iter().enumerate() {
            if capitalize_next && c.is_alphabetic() {
                result.push(c.to_uppercase().next().unwrap_or(c));
                capitalize_next = false;
            } else {
                result.push(c);
                if c == '.' || c == '!' || c == '?' {
                    let before_is_alnum = i > 0
                        && chars
                            .get(i - 1)
                            .map(|ch| ch.is_alphanumeric())
                            .unwrap_or(false);
                    let after_is_alnum = chars
                        .get(i + 1)
                        .map(|ch| ch.is_alphanumeric())
                        .unwrap_or(false);

                    if c == '.' && before_is_alnum && after_is_alnum {
                        capitalize_next = false;
                    } else {
                        capitalize_next = true;
                    }
                }
            }
        }

        result
    }

    fn cleanup_whitespace(&self, text: &str) -> String {
        let mut result = String::new();
        let mut prev_was_space = false;

        for c in text.chars() {
            if c.is_whitespace() && c != '\n' && c != '\t' {
                if !prev_was_space {
                    result.push(' ');
                    prev_was_space = true;
                }
            } else {
                result.push(c);
                prev_was_space = false;
            }
        }

        result.trim().to_string()
    }
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str()),
        None => String::new(),
    }
}

/// Replace "new line" / "new paragraph" unless the phrase is part of a sentence, as in
/// "a new line of products".
fn replace_line_break(text: &str, pattern: &Regex, replacement: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut last_end = 0;
    for m in pattern.find_iter(text) {
        let previous = text[..m.start()]
            .split_whitespace()
            .next_back()
            .unwrap_or("")
            .to_lowercase();
        let next = text[m.end()..].split_whitespace().next().unwrap_or("");
        let is_phrase = LINE_BREAK_DETERMINERS.contains(&previous.as_str())
            || next.eq_ignore_ascii_case("of");
        if !is_phrase {
            result.push_str(text[last_end..m.start()].trim_end_matches(' '));
            result.push_str(replacement);
            let rest = &text[m.end()..];
            last_end = m.end() + (rest.len() - rest.trim_start_matches(' ').len());
        }
    }
    result.push_str(&text[last_end..]);
    result
}

/// Append one clause to `out`, replaced by markers when it consists only of key commands.
fn push_clause(out: &mut String, clause: &str, delimiter: &str) {
    if let Some(tokens) = clause_as_commands(clause) {
        let leading = &clause[..clause.len() - clause.trim_start().len()];
        out.push_str(leading);
        out.push_str(&tokens);
        // The recogniser ends a spoken command with punctuation; only a line break was asked for.
        if delimiter == "\n" {
            out.push('\n');
        }
        return;
    }

    let mut rest = clause.to_string();
    for (pattern, token) in EXPLICIT_KEY_COMMANDS.iter() {
        rest = pattern.replace_all(&rest, *token).to_string();
    }
    let ends_with_command = rest.trim_end().ends_with("]]");
    out.push_str(&rest);
    if !ends_with_command || delimiter == "\n" {
        out.push_str(delimiter);
    }
}

/// `Some(markers)` when the whole clause is a list of key commands, e.g. "select all and copy".
fn clause_as_commands(clause: &str) -> Option<String> {
    let mut rest = clause.trim();
    if rest.is_empty() {
        return None;
    }
    let mut tokens = String::new();
    while !rest.is_empty() {
        let (length, token) = KEY_COMMANDS
            .iter()
            .filter_map(|(pattern, token)| pattern.find(rest).map(|m| (m.end(), *token)))
            .max_by_key(|(length, _)| *length)?;
        tokens.push_str(token);
        rest = rest[length..].trim_start();
        for joiner in ["and then ", "and ", "then "] {
            if let Some(prefix) = rest.get(..joiner.len()) {
                if prefix.eq_ignore_ascii_case(joiner) {
                    rest = rest[joiner.len()..].trim_start();
                    break;
                }
            }
        }
    }
    Some(tokens)
}

impl Default for PostProcessor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_camel_case() {
        let pp = PostProcessor::new();
        assert_eq!(pp.process("camel case hello world"), "HelloWorld");
        assert_eq!(
            pp.process("use camel case get user data"),
            "Use getUserData"
        );
    }

    #[test]
    fn test_snake_case() {
        let pp = PostProcessor::new();
        assert_eq!(pp.process("snake case hello world"), "Hello_world");
        assert_eq!(pp.process("use snake case hello world"), "Use hello_world");
    }

    #[test]
    fn test_file_paths() {
        let pp = PostProcessor::new();
        assert_eq!(pp.process("open index dot ts"), "Open @index.ts");
        assert_eq!(pp.process("main dot rs"), "@Main.rs");
    }

    #[test]
    fn test_file_mentions() {
        let pp = PostProcessor::new();
        assert_eq!(
            pp.process("fix bug in index dot ts"),
            "Fix bug in @index.ts"
        );
        assert_eq!(pp.process("check the app dot tsx"), "Check the @app.tsx");
        assert_eq!(pp.process("edit main dot rs"), "Edit @main.rs");
        assert_eq!(pp.process("refactor utils dot py"), "Refactor @utils.py");
    }

    #[test]
    fn test_function() {
        let pp = PostProcessor::new();
        assert_eq!(pp.process("function get user"), "GetUser()");
        assert_eq!(pp.process("call function get user"), "Call getUser()");
    }

    #[test]
    fn test_symbols() {
        let pp = PostProcessor::new();
        let result = pp.process("hello slash world");
        assert!(result.contains("/"));
        let result = pp.process("a equals b");
        assert!(result.contains("="));
    }

    #[test]
    fn test_keywords() {
        let pp = PostProcessor::new();
        let result = pp.process("this is true and false");
        assert!(result.contains("true"), "Expected 'true' in '{}'", result);
        assert!(result.contains("false"), "Expected 'false' in '{}'", result);
    }

    #[test]
    fn test_voice_commands() {
        let pp = PostProcessor::new();

        let result = pp.process("hello new line world");
        assert!(
            result.contains('\n'),
            "Expected newline character in '{}'",
            result
        );

        let result = pp.process("hello new paragraph world");
        assert!(
            result.contains("\n\n"),
            "Expected double newline in '{}'",
            result
        );
    }

    #[test]
    fn test_voice_commands_with_whisper_punctuation() {
        let pp = PostProcessor::new();

        let result = pp.process("say hello world!");
        assert!(result.contains("!"), "Expected '!' in '{}'", result);

        let result = pp.process("type hello world?");
        assert!(result.contains("?"), "Expected '?' in '{}'", result);
    }
}
