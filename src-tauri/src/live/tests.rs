use super::*;

const WORD: usize = RATE * 2 / 5; // 0.4 s of speech, then 0.1 s of quiet
const GAP: usize = RATE / 10;

/// A speaker saying `script`, where "_" is a second of silence. Returns the audio and, for every
/// word, the sample at which it has been said.
fn speak(script: &str) -> (Vec<f32>, Vec<(usize, String)>) {
    let mut audio = Vec::new();
    let mut words = Vec::new();
    for word in script.split_whitespace() {
        if word == "_" {
            audio.extend(std::iter::repeat(0.0002).take(RATE));
            continue;
        }
        audio.extend((0..WORD).map(|i| 0.2 * (i as f32 * 0.3).sin()));
        words.push((audio.len(), word.to_string()));
        audio.extend(std::iter::repeat(0.0002).take(GAP));
    }
    (audio, words)
}

/// Runs a dictation with a model that hears every word but guesses the one being spoken wrong.
/// Returns what was settled after every tenth of a second, and at the end.
fn run(script: &str, cost: f64) -> (Vec<String>, String, usize) {
    let (audio, words) = speak(script);
    let mut live = Live::new();
    let mut history = Vec::new();
    let mut readings = 0;
    let mut fed = 0;
    let mut model = |live: &mut Live, fed: usize| {
        // The window is always the end of the audio fed so far.
        let offset = fed - live.window.len();
        let first = live.levels.iter().position(|l| live.is_speech(*l)).unwrap_or(0) * FRAME;
        let start = offset + first.saturating_sub(PADDING);
        live.cost = cost;
        let progressed = live
            .step(|window, _| {
                readings += 1;
                let end = start + window.len();
                assert!(window.len() <= MAX_WINDOW, "{} s at once", window.len() / RATE);
                let mut heard: Vec<String> = words
                    .iter()
                    .filter(|(at, _)| *at > start + WORD / 2 && *at <= end)
                    .map(|(_, w)| w.clone())
                    .collect();
                if words.iter().any(|(at, _)| *at > end && at - WORD < end) {
                    heard.push(format!("wrong{}", window.len()));
                }
                Ok(heard.join(" "))
            })
            .unwrap();
        live.cost = cost;
        progressed
    };
    for chunk in audio.chunks(RATE / 10) {
        live.push(chunk);
        fed += chunk.len();
        model(&mut live, fed);
        history.push(live.settled());
    }
    live.end();
    while model(&mut live, fed) {}
    (history, live.settled(), readings)
}

fn plain(script: &str) -> String {
    script.replace("_ ", "").replace(" _", "")
}

#[test]
fn text_only_grows_and_nothing_is_lost() {
    let script = "one two three four five _ six seven eight _ _ nine ten eleven twelve _";
    let (history, text, _) = run(script, 0.1);
    assert_eq!(text, plain(script));
    for pair in history.windows(2) {
        assert!(pair[1].starts_with(&pair[0]), "{:?}", pair);
    }
}

#[test]
fn words_appear_while_the_speaker_is_still_talking() {
    let script = "a1 b2 c3 d4 e5 f6 g7 h8 i9 j10 k11 l12";
    let (history, text, _) = run(script, 0.1);
    assert_eq!(text, script);
    // Six words have been said after three seconds.
    assert!(history[30].split_whitespace().count() >= 4, "{:?}", history[30]);
}

#[test]
fn a_long_sentence_without_pauses_is_not_read_as_a_whole() {
    let script = (0..120).map(|i| format!("w{i}")).collect::<Vec<_>>().join(" ");
    let (_, text, _) = run(&script, 0.1);
    assert_eq!(text, script);
}

#[test]
fn a_slow_model_reads_each_phrase_once() {
    let script = "a1 b2 c3 d4 e5 f6 g7 h8 _ i9 j10 k11 l12 m13 n14 o15 p16 _ q17 r18";
    let (history, text, readings) = run(script, 3.0);
    assert_eq!(text, plain(script));
    assert_eq!(readings, 3);
    assert!(history.iter().any(|h| h == "a1 b2 c3 d4 e5 f6 g7 h8"));
}

#[test]
fn silence_is_never_transcribed() {
    let (_, text, readings) = run("_ _ _ _ _", 0.1);
    assert_eq!((text.as_str(), readings), ("", 0));
    // Models invent "Thank you" when there is nothing to hear.
    let mut live = Live::new();
    live.push(&vec![0.0; RATE * 60]);
    live.end();
    assert!(!live.step(|_, _| Ok("Thank you.".into())).unwrap());
    assert!(live.window.is_empty());
}

#[test]
fn a_mark_waits_until_it_is_certain() {
    let mut live = Live::new();
    live.settle(split("my fellow Americans!"), false);
    live.settle(split("my fellow Americans! Ask not"), false);
    assert_eq!(live.settled(), "my fellow Americans");
    live.settle(split("my fellow Americans, ask not what"), false);
    assert_eq!(live.settled(), "my fellow Americans, ask");
}

#[test]
fn a_reading_that_lost_track_changes_nothing() {
    let mut live = Live::new();
    for text in ["ask not what your", "ask not what your country", "Thank you.", "ask not what your country can do"] {
        live.settle(split(text), false);
    }
    live.settle(split("ask not what your country can do for"), true);
    assert_eq!(units::join(&live.settled), "ask not what your country can do for");
}

#[test]
fn words_the_model_drops_do_not_block_what_follows() {
    // The words after a cut are never heard again, then a new sentence starts.
    let mut live = Live::new();
    live.settle(split("the reason is clear there are more reasons"), true);
    live.phrase_start = 4;
    live.carried = true;
    for text in ["today we", "today we start with", "today we start with something new"] {
        live.settle(split(text), false);
    }
    assert!(live.settled().ends_with("more reasons today we start with"), "{}", live.settled());

    // The same without a cut: it takes a few readings to believe it.
    let mut live = Live::new();
    live.settle(split("the reason is clear"), true);
    for text in ["today we", "today we start", "today we start with", "today we start with something"] {
        live.settle(split(text), false);
    }
    live.settle(split("today we start with something new"), true);
    assert!(live.settled().ends_with("today we start with something new"), "{}", live.settled());
}

#[test]
fn a_model_that_repeats_itself_is_ignored() {
    let (audio, _) = speak("one two three four five six");
    let mut live = Live::new();
    for chunk in audio.chunks(RATE / 2) {
        live.push(chunk);
        live.step(|_, care| match care {
            Care::Quick => Ok("and so ".repeat(60)),
            Care::Thorough => Ok(String::new()),
        })
        .unwrap();
    }
    assert_eq!(live.settled(), "");
    // The last reading is lost, but the one before it was fine.
    live.settle(split("one two three four five six"), false);
    live.end();
    while live.step(|_, _| Ok("and so ".repeat(60))).unwrap() {}
    assert_eq!(live.settled(), "one two three four five six");
}
