use lazy_static::lazy_static;
use regex::Regex;

/// Words before "new line" that make it part of a sentence rather than a command.
pub const LINE_BREAK_DETERMINERS: &[&str] = &[
    "a", "an", "the", "this", "that", "our", "your", "my", "his", "her", "their", "its", "another",
    "each", "every", "any", "some", "whole", "entire", "brand",
];

lazy_static! {
    pub static ref FUNCTION_PATTERN: Regex = Regex::new(
        r"(?i)\b(function|func|method|def)\s+([a-z]+(?:\s+[a-z]+)*)\b"
    ).unwrap();

    pub static ref FILE_PATH_PATTERN: Regex = Regex::new(
        r"(?i)\b([a-z][a-z0-9_-]*)\s+dot\s+(js|ts|tsx|jsx|rs|py|go|rb|java|cpp|c|h|hpp|css|scss|html|json|yaml|yml|toml|md|txt|sh|bash|sql|vue|svelte|astro)\b"
    ).unwrap();

    pub static ref FILE_WITH_PERIOD_PATTERN: Regex = Regex::new(
        r"(?i)\b([a-z][a-z0-9_-]*)\.([a-z]{1,5})\b"
    ).unwrap();

    pub static ref FILE_EXTENSIONS: Vec<&'static str> = vec![
        "js", "ts", "tsx", "jsx", "rs", "py", "go", "rb", "java", "cpp", "c",
        "h", "hpp", "css", "scss", "html", "json", "yaml", "yml", "toml", "md",
        "txt", "sh", "bash", "sql", "vue", "svelte", "astro", "env", "lock"
    ];

    pub static ref SLASH_PATTERN: Regex = Regex::new(r"(?i)\b(forward\s+)?slash\b").unwrap();

    pub static ref BACKSLASH_PATTERN: Regex = Regex::new(r"(?i)\bback\s*slash\b").unwrap();

    pub static ref UNDERSCORE_PATTERN: Regex = Regex::new(r"(?i)\bunderscore\b").unwrap();

    pub static ref HYPHEN_PATTERN: Regex = Regex::new(r"(?i)\b(hyphen|dash)\b").unwrap();

    pub static ref DOT_PATTERN: Regex = Regex::new(r"(?i)\b(dot|period)\b").unwrap();

    pub static ref COLON_PATTERN: Regex = Regex::new(r"(?i)\bcolon\b").unwrap();

    pub static ref SEMICOLON_PATTERN: Regex = Regex::new(r"(?i)\bsemi\s*colon\b").unwrap();

    pub static ref EQUALS_PATTERN: Regex = Regex::new(r"(?i)\b(equals?(\s+sign)?|equal\s+to)\b").unwrap();

    pub static ref ARROW_PATTERN: Regex = Regex::new(r"(?i)\b(fat\s+)?arrow\b").unwrap();

    pub static ref OPEN_PAREN_PATTERN: Regex = Regex::new(r"(?i)\bopen\s*(paren|parenthesis|bracket)\b").unwrap();

    pub static ref CLOSE_PAREN_PATTERN: Regex = Regex::new(r"(?i)\bclose\s*(paren|parenthesis|bracket)\b").unwrap();

    pub static ref OPEN_BRACE_PATTERN: Regex = Regex::new(r"(?i)\bopen\s*(brace|curly)\b").unwrap();

    pub static ref CLOSE_BRACE_PATTERN: Regex = Regex::new(r"(?i)\bclose\s*(brace|curly)\b").unwrap();

    pub static ref OPEN_SQUARE_PATTERN: Regex = Regex::new(r"(?i)\bopen\s*square(\s*bracket)?\b").unwrap();

    pub static ref CLOSE_SQUARE_PATTERN: Regex = Regex::new(r"(?i)\bclose\s*square(\s*bracket)?\b").unwrap();

    pub static ref NEWLINE_PATTERN: Regex = Regex::new(r"(?i)\bnew\s*line\b[.,!?]?").unwrap();

    pub static ref NEW_PARAGRAPH_PATTERN: Regex = Regex::new(r"(?i)\bnew\s*paragraph\b[.,!?]?").unwrap();

    pub static ref TAB_PATTERN: Regex = Regex::new(r"(?i)\btab\s+(character|key)\b").unwrap();

    pub static ref COMMAND_COMMA: Regex = Regex::new(r"(?i)\binsert\s+comma\b").unwrap();
    pub static ref COMMAND_PERIOD: Regex = Regex::new(r"(?i)\binsert\s+(period|full\s+stop)\b").unwrap();
    pub static ref COMMAND_QUESTION_MARK: Regex = Regex::new(r"(?i)\binsert\s+question\s*mark\b").unwrap();
    pub static ref COMMAND_EXCLAMATION: Regex = Regex::new(r"(?i)\binsert\s+(exclamation\s*(mark|point)?|bang)\b").unwrap();
    pub static ref COMMAND_APOSTROPHE: Regex = Regex::new(r"(?i)\binsert\s+apostrophe\b").unwrap();
    pub static ref COMMAND_QUOTE: Regex = Regex::new(r"(?i)\binsert\s+(double\s+)?quote\b").unwrap();
    pub static ref COMMAND_SINGLE_QUOTE: Regex = Regex::new(r"(?i)\binsert\s+single\s+quote\b").unwrap();
    pub static ref COMMAND_OPEN_QUOTE: Regex = Regex::new(r"(?i)\bopen\s+(double\s+)?quote\b").unwrap();
    pub static ref COMMAND_CLOSE_QUOTE: Regex = Regex::new(r"(?i)\bclose\s+(double\s+)?quote\b").unwrap();
    pub static ref COMMAND_ELLIPSIS: Regex = Regex::new(r"(?i)\binsert\s+ellipsis\b").unwrap();
    pub static ref COMMAND_AMPERSAND: Regex = Regex::new(r"(?i)\binsert\s+ampersand\b").unwrap();
    pub static ref COMMAND_AT_SIGN: Regex = Regex::new(r"(?i)\binsert\s+at\s*sign\b").unwrap();
    pub static ref COMMAND_HASH: Regex = Regex::new(r"(?i)\binsert\s+(hash|hashtag|pound\s*sign|number\s*sign)\b").unwrap();
    pub static ref COMMAND_PERCENT: Regex = Regex::new(r"(?i)\binsert\s+percent(\s*sign)?\b").unwrap();
    pub static ref COMMAND_DOLLAR: Regex = Regex::new(r"(?i)\binsert\s+dollar(\s*sign)?\b").unwrap();
    pub static ref COMMAND_ASTERISK: Regex = Regex::new(r"(?i)\binsert\s+(asterisk|star)\b").unwrap();
    pub static ref COMMAND_PLUS: Regex = Regex::new(r"(?i)\binsert\s+plus(\s*sign)?\b").unwrap();
    pub static ref COMMAND_MINUS: Regex = Regex::new(r"(?i)\binsert\s+minus(\s*sign)?\b").unwrap();
    pub static ref COMMAND_TILDE: Regex = Regex::new(r"(?i)\binsert\s+tilde\b").unwrap();
    pub static ref COMMAND_CARET: Regex = Regex::new(r"(?i)\binsert\s+caret\b").unwrap();
    pub static ref COMMAND_PIPE: Regex = Regex::new(r"(?i)\binsert\s+(pipe|vertical\s*bar)\b").unwrap();
    pub static ref COMMAND_LESS_THAN: Regex = Regex::new(r"(?i)\binsert\s+(less\s*than|left\s*angle(\s*bracket)?)\b").unwrap();
    pub static ref COMMAND_GREATER_THAN: Regex = Regex::new(r"(?i)\binsert\s+(greater\s*than|right\s*angle(\s*bracket)?)\b").unwrap();

    /// Every spoken key command, anchored to the start of the remaining clause.
    /// See `PostProcessor::process_key_commands` for when these apply.
    pub static ref KEY_COMMANDS: Vec<(Regex, &'static str)> = [
        (r"delete\s+that|scratch\s+that|remove\s+that|delete\s+last|scratch\s+last", "[[DELETE_LAST]]"),
        (r"undo(?:\s+(?:that|last|it))?", "[[UNDO]]"),
        (r"redo(?:\s+(?:that|last|it))?", "[[REDO]]"),
        (r"select\s+all(?:\s+text)?", "[[SELECT_ALL]]"),
        (r"copy(?:\s+(?:that|this|selection|it))?", "[[COPY]]"),
        (r"cut(?:\s+(?:that|this|selection|it))?", "[[CUT]]"),
        (r"paste(?:\s+(?:that|here|it))?", "[[PASTE]]"),
        (r"backspace|delete\s+character|remove\s+character", "[[BACKSPACE]]"),
        (r"forward\s+delete|delete\s+forward|delete\s+next\s+character|delete\s+key", "[[DELETE_FORWARD]]"),
        (r"delete\s+word|remove\s+word|backspace\s+word", "[[DELETE_WORD]]"),
        (r"delete\s+line|remove\s+line|clear\s+line", "[[DELETE_LINE]]"),
        (r"press\s+enter|hit\s+enter|enter(?:\s+key)?", "[[ENTER]]"),
        (r"press\s+tab|hit\s+tab|tab(?:\s+key)?", "[[TAB]]"),
        (r"press\s+escape|hit\s+escape|escape(?:\s+key)?", "[[ESCAPE]]"),
        (r"page\s+up|scroll\s+up\s+(?:a\s+)?page", "[[PAGE_UP]]"),
        (r"page\s+down|scroll\s+down\s+(?:a\s+)?page", "[[PAGE_DOWN]]"),
        (r"go\s+left|move\s+left|cursor\s+left|left\s+arrow", "[[LEFT]]"),
        (r"go\s+right|move\s+right|cursor\s+right|right\s+arrow", "[[RIGHT]]"),
        (r"go\s+up|move\s+up|cursor\s+up|up\s+arrow", "[[UP]]"),
        (r"go\s+down|move\s+down|cursor\s+down|down\s+arrow", "[[DOWN]]"),
        (r"select\s+left|extend\s+left|select\s+one\s+left", "[[SELECT_LEFT]]"),
        (r"select\s+right|extend\s+right|select\s+one\s+right", "[[SELECT_RIGHT]]"),
        (r"select\s+up|extend\s+up", "[[SELECT_UP]]"),
        (r"select\s+down|extend\s+down", "[[SELECT_DOWN]]"),
        (r"(?:select|extend)\s+(?:word\s+left|previous\s+word)", "[[SELECT_WORD_LEFT]]"),
        (r"(?:select|extend)\s+(?:word\s+right|next\s+word)", "[[SELECT_WORD_RIGHT]]"),
        (r"word\s+left|move\s+word\s+left|previous\s+word|back\s+word", "[[WORD_LEFT]]"),
        (r"word\s+right|move\s+word\s+right|next\s+word|forward\s+word", "[[WORD_RIGHT]]"),
        (r"select\s+to\s+(?:start|beginning)(?:\s+of\s+line)?", "[[SELECT_TO_START]]"),
        (r"select\s+to\s+end(?:\s+of\s+line)?", "[[SELECT_TO_END]]"),
        (r"(?:go|move)\s+to\s+(?:start|beginning)(?:\s+of\s+line)?|start\s+of\s+line|beginning\s+of\s+line|home(?:\s+key)?", "[[HOME]]"),
        (r"(?:go|move)\s+to\s+end(?:\s+of\s+line)?|end\s+of\s+line|end(?:\s+key)?", "[[END]]"),
    ]
    .into_iter()
    .map(|(pattern, token)| (Regex::new(&format!(r"(?i)^(?:{})\b", pattern)).unwrap(), token))
    .collect();

    /// Wording that nobody uses except as a command, so it works in the middle of a sentence.
    pub static ref EXPLICIT_KEY_COMMANDS: Vec<(Regex, &'static str)> = [
        (r"scratch\s+that", "[[DELETE_LAST]]"),
        (r"(?:press|hit)\s+enter", "[[ENTER]]"),
        (r"(?:press|hit)\s+tab", "[[TAB]]"),
        (r"(?:press|hit)\s+escape", "[[ESCAPE]]"),
    ]
    .into_iter()
    .map(|(pattern, token)| (Regex::new(&format!(r"(?i)\b(?:{})\b", pattern)).unwrap(), token))
    .collect();

    /// "example dot com" in ordinary dictation.
    pub static ref SPOKEN_ADDRESS_PATTERN: Regex = Regex::new(
        r"(?i)\b([a-z0-9][a-z0-9_-]*)\s+dot\s+(com|org|net|io|dev|co|app|ai|edu|gov|bd|js|ts|tsx|jsx|rs|py|css|html|json|yaml|yml|toml|md|txt|pdf|csv|docx|xlsx)\b"
    ).unwrap();

    /// Abbreviations that are not also English words ("rest", "spa", "ram", "dom", ...).
    pub static ref PROSE_ABBREV_PATTERN: Regex = Regex::new(
        r"(?i)\b(http|https|api|url|html|css|json|xml|sql|gui|cli|sdk|jwt|seo|cdn|dns|ssh|ssl|tls|ftp|tcp|udp|cpu|gpu|ssd|hdd|usb|pdf|csv|svg|png|jpg|gif|mp3|mp4|aws|gcp)\b"
    ).unwrap();

    pub static ref COMMAND_ALL_CAPS: Regex = Regex::new(r"(?i)\ball\s*caps\s+(.+?)(?:\s+end\s*caps|\s*$)").unwrap();
    pub static ref COMMAND_NO_CAPS: Regex = Regex::new(r"(?i)\bno\s*caps\s+(.+?)(?:\s+end\s*caps|\s*$)").unwrap();
    pub static ref COMMAND_CAP: Regex = Regex::new(r"(?i)\bcap\s+(\w+)").unwrap();

    pub static ref COMMAND_NO_SPACE: Regex = Regex::new(r"(?i)\bno\s*space\b").unwrap();
    pub static ref COMMAND_SPACE: Regex = Regex::new(r"(?i)\binsert\s+space\b").unwrap();

    pub static ref CAMEL_CASE_PATTERN: Regex = Regex::new(
        r"(?i)\bcamel\s*case\s+([a-z]+(?:\s+[a-z]+)*)\b"
    ).unwrap();

    pub static ref SNAKE_CASE_PATTERN: Regex = Regex::new(
        r"(?i)\bsnake\s*case\s+([a-z]+(?:\s+[a-z]+)*)\b"
    ).unwrap();

    pub static ref PASCAL_CASE_PATTERN: Regex = Regex::new(
        r"(?i)\bpascal\s*case\s+([a-z]+(?:\s+[a-z]+)*)\b"
    ).unwrap();

    pub static ref KEBAB_CASE_PATTERN: Regex = Regex::new(
        r"(?i)\bkebab\s*case\s+([a-z]+(?:\s+[a-z]+)*)\b"
    ).unwrap();

    pub static ref CONSTANT_CASE_PATTERN: Regex = Regex::new(
        r"(?i)\b(constant|screaming)\s*case\s+([a-z]+(?:\s+[a-z]+)*)\b"
    ).unwrap();

    pub static ref STRING_PATTERN: Regex = Regex::new(
        r#"(?i)\bstring\s+"?([^"]+)"?\b"#
    ).unwrap();

    pub static ref VARIABLE_PATTERN: Regex = Regex::new(
        r"(?i)\b(variable|var|const|let)\s+([a-z]+(?:\s+[a-z]+)*)\b"
    ).unwrap();

    pub static ref CLASS_PATTERN: Regex = Regex::new(
        r"(?i)\bclass\s+([a-z]+(?:\s+[a-z]+)*)\b"
    ).unwrap();

    pub static ref ABBREV_PATTERN: Regex = Regex::new(
        r"(?i)\b(http|https|api|url|html|css|json|xml|sql|gui|cli|sdk|ide|dom|ajax|rest|crud|orm|mvc|jwt|oauth|ssr|csr|pwa|spa|seo|cdn|dns|ssh|ssl|tls|ftp|tcp|udp|ip|os|cpu|gpu|ram|ssd|hdd|usb|pdf|csv|svg|png|jpg|gif|mp3|mp4|avi|exe|dll|aws|gcp)\b"
    ).unwrap();

    pub static ref FILE_MENTION_PATTERN: Regex = Regex::new(
        r"(?i)\b(in|the|file|from|to|open|edit|fix|update|check|see|look at|modify|change|review|refactor|at|mention)\s+([a-z][a-z0-9_-]*)\s+dot\s+(js|ts|tsx|jsx|rs|py|go|rb|java|cpp|c|h|hpp|css|scss|html|json|yaml|yml|toml|md|txt|sh|sql|vue|svelte|astro|env|config|lock|gitignore|dockerignore|makefile)\b"
    ).unwrap();

    pub static ref STANDALONE_FILE_MENTION_PATTERN: Regex = Regex::new(
        r"(?i)\b([a-z][a-z0-9_-]*)\s+dot\s+(js|ts|tsx|jsx|rs|py|go|rb|java|cpp|c|h|hpp|css|scss|html|json|yaml|yml|toml|md|txt|sh|sql|vue|svelte|astro|env|config|lock|gitignore|makefile)\b"
    ).unwrap();

    pub static ref PATH_FILE_MENTION_PATTERN: Regex = Regex::new(
        r"(?i)\b(in|the|file|from|to|open|edit|fix|update|check|see|look at|modify|change|review|refactor)\s+([a-z][a-z0-9_/-]*)\s+([a-z][a-z0-9_-]*)\s+dot\s+(js|ts|tsx|jsx|rs|py|go|rb|java|cpp|c|h|hpp|css|scss|html|json|yaml|yml|toml|md|txt|sh|sql|vue|svelte|astro)\b"
    ).unwrap();
}
