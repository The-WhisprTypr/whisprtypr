use whisprtypr_lib::post_process::{PostProcessor, ProcessOptions, VocabularyEntry};

fn processor() -> PostProcessor {
    PostProcessor::new()
}

fn with_vocab(entries: &[(&str, &str)]) -> PostProcessor {
    let vocab: Vec<VocabularyEntry> = entries
        .iter()
        .map(|(s, w)| VocabularyEntry::new(*s, *w))
        .collect();
    PostProcessor::with_vocabulary(&vocab)
}

#[test]
fn processes_programming_case_commands() {
    let pp = processor();

    assert_eq!(pp.process("camel case user profile id"), "UserProfileId");
    assert_eq!(pp.process("snake case user profile id"), "User_profile_id");
    assert_eq!(pp.process("pascal case user profile id"), "UserProfileId");
    assert_eq!(pp.process("kebab case user profile id"), "User-profile-id");
    assert_eq!(
        pp.process("constant case user profile id"),
        "USER_PROFILE_ID"
    );

    assert_eq!(
        pp.process("use camel case user profile id"),
        "Use userProfileId"
    );
    assert_eq!(
        pp.process("use snake case user profile id"),
        "Use user_profile_id"
    );
}

#[test]
fn processes_code_constructs() {
    let pp = processor();

    assert_eq!(pp.process("function get user name"), "GetUserName()");
    assert_eq!(
        pp.process("call function get user name"),
        "Call getUserName()"
    );
    assert_eq!(
        pp.process("variable current user id"),
        "Variable currentUserId"
    );
    assert_eq!(
        pp.process("class user profile service"),
        "class UserProfileService"
    );
}

#[test]
fn processes_file_mentions_and_paths_before_sentence_casing() {
    let pp = processor();

    assert_eq!(pp.process("open index dot ts"), "Open @index.ts");
    assert_eq!(pp.process("build dot rs"), "@Build.rs");
    assert_eq!(
        pp.process("fix bug in index dot ts"),
        "Fix bug in @index.ts"
    );
}

#[test]
fn processes_symbols_and_spacing_commands() {
    let pp = processor();

    assert_eq!(
        pp.process("foo underscore bar equals value semicolon"),
        "Foo _ bar = value ;"
    );
    assert_eq!(
        pp.process("insert at sign example dot com"),
        "@ Example . Com"
    );
    assert_eq!(pp.process("hello no space world"), "Hello world");
}

#[test]
fn processes_voice_action_commands() {
    let pp = processor();

    assert_eq!(pp.process("delete that"), "[[DELETE_LAST]]");
    assert_eq!(pp.process("undo that"), "[[UNDO]]");
    assert_eq!(pp.process("redo last"), "[[REDO]]");
    assert_eq!(pp.process("select all text"), "[[SELECT_ALL]]");
    assert_eq!(pp.process("copy that"), "[[COPY]]");
    assert_eq!(pp.process("cut that"), "[[CUT]]");
    assert_eq!(pp.process("paste here"), "[[PASTE]]");
}

#[test]
fn processes_newlines_and_punctuation_commands() {
    let pp = processor();

    assert_eq!(pp.process("hello insert comma world"), "Hello , world");
    assert_eq!(pp.process("hello insert question mark"), "Hello ?");
    assert_eq!(pp.process("first new line second"), "First\nsecond");
    assert_eq!(pp.process("first new paragraph second"), "First\n\nsecond");
}

#[test]
fn preserves_common_technical_abbreviations() {
    let pp = processor();

    assert_eq!(pp.process("call the api url"), "Call the API URL");
    assert_eq!(pp.process("parse json and html"), "Parse JSON and HTML");
}

#[test]
fn custom_vocabulary_replaces_known_terms() {
    let pp = with_vocab(&[
        ("next js", "Next.js"),
        ("tauri", "Tauri"),
        ("wave e", "Whisprtypr"),
    ]);

    assert_eq!(pp.process("i love next js"), "I love Next.js");
    assert_eq!(
        pp.process("built with tauri and react"),
        "Built with Tauri and react"
    );
    assert_eq!(pp.process("wave e is great"), "Whisprtypr is great");
}

#[test]
fn custom_vocabulary_is_case_insensitive_and_word_boundary_aware() {
    let pp = with_vocab(&[("oauth", "OAuth")]);

    // Exact and case-variant forms both get replaced.
    assert_eq!(pp.process("use oauth here"), "Use OAuth here");
    assert_eq!(pp.process("OAUTH is tricky"), "OAuth is tricky");

    // Substring matches inside larger tokens are NOT replaced.
    assert_eq!(
        pp.process("oauthenticator was wrong"),
        "Oauthenticator was wrong"
    );
}

#[test]
fn custom_vocabulary_prefers_longer_phrases() {
    let pp = with_vocab(&[("js", "JS"), ("next js", "Next.js")]);

    // The two-word phrase wins over the single-word entry that happens
    // to be a substring of it.
    assert_eq!(pp.process("we use next js here"), "We use Next.js here");
    // Single-word entries still match standalone occurrences.
    assert_eq!(pp.process("plain js rocks"), "Plain JS rocks");
}

#[test]
fn custom_vocabulary_skips_empty_entries() {
    let pp = with_vocab(&[("", "ignored"), ("   ", "ignored"), ("real", "Real")]);

    assert_eq!(pp.process("that is real"), "That is Real");
}

#[test]
fn custom_vocabulary_preserves_canonical_written_form() {
    let pp = with_vocab(&[("k eight s", "k8s")]);

    // The user's canonical written form is preserved verbatim, even
    // when the surrounding text would otherwise influence casing.
    assert_eq!(pp.process("deploy to k eight s"), "Deploy to k8s");
}

#[test]
fn custom_vocabulary_runs_in_voice_command_extractor() {
    let pp = with_vocab(&[("wave e", "Whisprtypr")]);

    let result = pp.extract_voice_commands("wave e scratch that");
    assert!(result.contains("Whisprtypr"), "got: {:?}", result);
    assert!(
        result.contains("[[DELETE_LAST]]"),
        "expected DELETE_LAST marker in {:?}",
        result
    );
}

/// What `post_process_text` does with the default settings.
fn dictate(text: &str) -> String {
    let options = ProcessOptions {
        key_commands: false,
        code: false,
    };
    processor().process_with(text, options)
}

fn dictate_with_commands(text: &str) -> String {
    let options = ProcessOptions {
        key_commands: true,
        code: false,
    };
    processor().process_with(text, options)
}

#[test]
fn ordinary_sentences_are_not_treated_as_code() {
    for sentence in [
        "Let me know when the class starts tomorrow.",
        "The function of the heart is to pump blood.",
        "Our salary cap is too low and the colon is part of the body.",
        "She made a dash for the door as the period ended.",
        "Two plus two equals four.",
        "If this works, the rest of the team can go home.",
        "This is it. For example, not everyone agrees.",
        "We launched a new line of products.",
        "I use Node.js and git at work.",
    ] {
        assert_eq!(dictate(sentence), sentence);
    }
}

#[test]
fn ordinary_dictation_still_gets_the_useful_formatting() {
    assert_eq!(dictate("first point new line second point"), "First point\nsecond point");
    assert_eq!(dictate("send it to example dot com"), "Send it to example.com");
    assert_eq!(dictate("open the readme dot md file"), "Open the readme.md file");
    assert_eq!(dictate("the api returns json"), "The API returns JSON");
    assert_eq!(dictate("hello insert comma world"), "Hello , world");
    // Byte and character positions differ here; this used to look at the wrong character.
    assert_eq!(dictate("আমি api ব্যবহার করি"), "আমি API ব্যবহার করি");
}

#[test]
fn key_commands_need_to_stand_on_their_own() {
    for sentence in [
        "I am going home and this is the end.",
        "Please copy the file and paste it in the tab.",
        "Prices go up every year.",
        "Do not cut corners or escape the rules.",
        "Enter your name in the next word box.",
    ] {
        assert_eq!(dictate_with_commands(sentence), sentence);
    }

    assert_eq!(dictate_with_commands("Undo that."), "[[UNDO]]");
    assert_eq!(dictate_with_commands("Select all and copy."), "[[SELECT_ALL]][[COPY]]");
    assert_eq!(dictate_with_commands("Send the report. Press enter."), "Send the report. [[ENTER]]");
    assert_eq!(dictate_with_commands("Send the report press enter"), "Send the report [[ENTER]]");
    assert_eq!(dictate_with_commands("Home."), "[[HOME]]");
}

#[test]
fn switched_off_key_commands_leave_no_markers() {
    for text in ["Undo that.", "Press enter", "Home", "Scratch that. Hello."] {
        assert!(!dictate(text).contains("[["), "{}", dictate(text));
    }
}
