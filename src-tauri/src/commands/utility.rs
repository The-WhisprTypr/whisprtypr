use crate::{CommandError, CommandResult};
use log::{debug, warn};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const APP_NAME: &str = "Whisprtypr";

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct HotkeyRegistration {
    hotkey: String,
    label: String,
}

#[derive(Debug, serde::Serialize, Clone)]
pub struct HotkeyEventPayload {
    label: String,
}

#[tauri::command]
pub fn get_app_data_dir(app: AppHandle) -> CommandResult<String> {
    let path = app.path().app_data_dir().map_err(|e: tauri::Error| {
        std::io::Error::new(std::io::ErrorKind::NotFound, e.to_string())
    })?;
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn get_models_dir(app: AppHandle) -> CommandResult<String> {
    let path = app.path().app_data_dir().map_err(|e: tauri::Error| {
        std::io::Error::new(std::io::ErrorKind::NotFound, e.to_string())
    })?;
    Ok(path.join("models").to_string_lossy().to_string())
}

/// Check a hotkey before it is saved.
#[tauri::command]
pub fn validate_hotkey(hotkey: String) -> CommandResult<()> {
    parse_hotkey(&hotkey).map(|_| ()).map_err(CommandError::Hotkey)
}

enum KeyState {
    Held,
    LetGo(Instant),
}

/// The last hotkey event of a hotkey with Ctrl, Alt, Shift or Win/Cmd.
static KEY_STATE: Mutex<Option<KeyState>> = Mutex::new(None);

fn lock_key_state() -> MutexGuard<'static, Option<KeyState>> {
    KEY_STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// True while the user still presses Ctrl, Alt or the like for a hotkey. Text typed at that
/// moment would arrive as shortcuts. The release event comes with the first key let go, so the
/// others get a moment longer.
pub(super) fn hotkey_blocks_typing() -> bool {
    match &*lock_key_state() {
        Some(KeyState::Held) => true,
        Some(KeyState::LetGo(at)) => at.elapsed() < Duration::from_millis(200),
        None => false,
    }
}

/// Replace all registered hotkeys.
///
/// Every hotkey that can be registered is, even when another one fails, so a bad translation
/// hotkey never takes dictation down with it. The error names the ones that failed.
#[tauri::command]
pub fn register_hotkey(
    app: AppHandle,
    registrations: Vec<HotkeyRegistration>,
) -> CommandResult<()> {
    // The release of a hotkey that is not registered any more would never be reported.
    *lock_key_state() = None;
    if let Err(e) = app.global_shortcut().unregister_all() {
        warn!("Failed to unregister existing shortcuts: {}", e);
    }

    let mut problems = Vec::new();
    for reg in registrations {
        let shortcut = match parse_hotkey(&reg.hotkey) {
            Ok(shortcut) => shortcut,
            Err(e) => {
                problems.push(format!("{} cannot be used: {}", reg.hotkey, e));
                continue;
            }
        };
        let label = reg.label.clone();
        let has_modifiers = !shortcut.mods.is_empty();

        let result = app
            .global_shortcut()
            .on_shortcut(shortcut, move |app, _shortcut, event| {
                if has_modifiers {
                    let held = event.state() == ShortcutState::Pressed;
                    lock_key_state().replace(if held { KeyState::Held } else { KeyState::LetGo(Instant::now()) });
                }
                let name = match event.state() {
                    ShortcutState::Pressed => "hotkey-pressed",
                    ShortcutState::Released => "hotkey-released",
                };
                let _ = app.emit(
                    name,
                    HotkeyEventPayload {
                        label: label.clone(),
                    },
                );
            });

        match result {
            Ok(()) => debug!("Registered hotkey {} ({})", reg.hotkey, reg.label),
            Err(e) => {
                warn!("Failed to register hotkey {}: {}", reg.hotkey, e);
                problems.push(format!(
                    "{} is already used by another application. Choose a different one in Settings.",
                    reg.hotkey
                ));
            }
        }
    }

    if problems.is_empty() {
        Ok(())
    } else {
        Err(CommandError::Hotkey(problems.join(" ")))
    }
}

#[tauri::command]
pub fn unregister_hotkeys(app: AppHandle) -> CommandResult<()> {
    *lock_key_state() = None;
    app.global_shortcut()
        .unregister_all()
        .map_err(|e| CommandError::Hotkey(format!("Failed to unregister hotkeys: {}", e)))?;
    Ok(())
}

pub(crate) fn parse_hotkey(hotkey: &str) -> Result<Shortcut, String> {
    let mut modifiers = Modifiers::empty();
    let mut key_code: Option<Code> = None;

    for part in hotkey.split('+').map(|s| s.trim()) {
        let lower = part.to_lowercase();
        let code = match lower.as_str() {
            "ctrl" | "control" => {
                modifiers |= Modifiers::CONTROL;
                continue;
            }
            "alt" | "option" => {
                modifiers |= Modifiers::ALT;
                continue;
            }
            "shift" => {
                modifiers |= Modifiers::SHIFT;
                continue;
            }
            "super" | "meta" | "win" | "cmd" | "command" => {
                modifiers |= Modifiers::SUPER;
                continue;
            }
            "" => return Err("the key is missing".to_string()),
            _ => key_from_name(&lower).ok_or_else(|| format!("unknown key \"{}\"", part))?,
        };
        if key_code.replace(code).is_some() {
            return Err("use only one key besides Ctrl, Alt, Shift and Win/Cmd".to_string());
        }
    }

    let code = key_code.ok_or("add a key besides Ctrl, Alt, Shift and Win/Cmd")?;

    // A global hotkey swallows the key everywhere, so plain typing keys need a real modifier.
    let is_function_key = matches!(
        code,
        Code::F1 | Code::F2 | Code::F3 | Code::F4 | Code::F5 | Code::F6 | Code::F7 | Code::F8
            | Code::F9 | Code::F10 | Code::F11 | Code::F12 | Code::F13 | Code::F14 | Code::F15
            | Code::F16 | Code::F17 | Code::F18 | Code::F19 | Code::F20 | Code::F21 | Code::F22
            | Code::F23 | Code::F24
    );
    if !is_function_key && !modifiers.intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::SUPER)
    {
        return Err("add Ctrl, Alt or Win/Cmd, otherwise you could no longer type it".to_string());
    }

    Ok(Shortcut::new(Some(modifiers), code))
}

/// Key names as the hotkey recorder writes them, plus common spellings. Lower case.
fn key_from_name(name: &str) -> Option<Code> {
    // Letters, digits and function keys share their names with the W3C codes.
    let mut chars = name.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        if c.is_ascii_lowercase() {
            return format!("Key{}", c.to_ascii_uppercase()).parse().ok();
        }
        if c.is_ascii_digit() {
            return format!("Digit{}", c).parse().ok();
        }
    }
    if let Some(number) = name.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()) {
        if (1..=24).contains(&number) {
            return format!("F{}", number).parse().ok();
        }
    }
    if let Some(digit) = name.strip_prefix("numpad").and_then(|n| n.parse::<u8>().ok()) {
        if digit <= 9 {
            return format!("Numpad{}", digit).parse().ok();
        }
    }

    Some(match name {
        "space" => Code::Space,
        "enter" | "return" => Code::Enter,
        "tab" => Code::Tab,
        "escape" | "esc" => Code::Escape,
        "backspace" => Code::Backspace,
        "delete" | "del" => Code::Delete,
        "insert" => Code::Insert,
        "home" => Code::Home,
        "end" => Code::End,
        "pageup" => Code::PageUp,
        "pagedown" => Code::PageDown,
        "up" | "arrowup" => Code::ArrowUp,
        "down" | "arrowdown" => Code::ArrowDown,
        "left" | "arrowleft" => Code::ArrowLeft,
        "right" | "arrowright" => Code::ArrowRight,
        "minus" | "-" => Code::Minus,
        "equal" | "=" => Code::Equal,
        "bracketleft" | "[" => Code::BracketLeft,
        "bracketright" | "]" => Code::BracketRight,
        "backslash" | "\\" => Code::Backslash,
        "semicolon" | ";" => Code::Semicolon,
        "quote" | "'" => Code::Quote,
        "comma" | "," => Code::Comma,
        "period" | "." => Code::Period,
        "slash" | "/" => Code::Slash,
        "backquote" | "`" => Code::Backquote,
        _ => return None,
    })
}

#[tauri::command]
pub fn get_app_version() -> String {
    APP_VERSION.to_string()
}

#[tauri::command]
pub fn get_app_name() -> String {
    APP_NAME.to_string()
}

pub(crate) fn ai_formatting_style_prompt(style: &str) -> &'static str {
    match style {
        "personal" => "You are a helpful dictation assistant. The user has spoken the following text which was transcribed from voice. Your job is to lightly clean up obvious transcription errors, punctuation, and filler words while preserving the speaker's casual, conversational tone and personality. Do not over-edit or change the speaker's voice. Return only the formatted text, with no preamble or explanation.",
        "clean" => "You are a professional dictation editor. The user has spoken the following text which was transcribed from voice. Your job is to produce clean, professional prose: fix grammar, remove filler words (um, uh, like, you know), add proper punctuation, ensure proper sentence structure, and create clean paragraph breaks. Return only the formatted text, with no preamble or explanation.",
        "writing" => "You are an editor helping someone turn spoken dictation into polished written content. Format the following transcribed text as a well-structured article or blog post. Use proper paragraphs, fix grammar and flow, and polish the prose to sound professional and engaging. Return only the formatted text, with no preamble or explanation.",
        "notes" => "You are a note-taking assistant. Extract the key points and important information from the following transcribed dictation. Format as concise bullet points or short phrases, capturing the essential information. Remove filler words and redundant phrasing. Return only the formatted notes, with no preamble or explanation.",
        "chat" => "You tidy up a chat message that was dictated. Keep it short and casual, in the speaker's own words. Remove filler words and false starts, fix punctuation and obvious transcription errors. No greeting, no sign-off, no headings. If it is a single sentence, leave out the full stop at the end. Return only the message, with no preamble or explanation.",
        "prompt" => "You tidy up a request that was dictated to an AI assistant. Keep every detail, number, name and condition. Remove filler words, repetition and false starts, and put the request in clear, direct sentences. Use a short list if several separate things are asked for. Return only the tidied request, with no preamble or explanation.",
        "technical" => "You tidy up something a programmer dictated, such as a commit message, a comment or a question. Remove filler words and fix punctuation. Write technical terms, product names, file names and identifiers the way programmers write them, for example useState, PostgreSQL, main.rs. Do not turn the text into code and do not add anything. Return only the tidied text, with no preamble or explanation.",
        "email" => "You are a professional email assistant. Format the following transcribed dictation as a polished business email. Add an appropriate greeting, structure the body with clear paragraphs, and include a professional sign-off. Ensure the tone is appropriate and professional. Return only the formatted email text, with no preamble or explanation.",
        "code" => "You are a coding assistant. The following text was transcribed from voice and contains spoken programming terms, code snippets, and technical instructions. Convert spoken descriptions of code into clean, properly formatted code. Apply appropriate casing (camelCase, PascalCase, snake_case), insert code symbols (brackets, braces, operators) that were spoken as words, and organize into logical blocks. Preserve any literal code. Return only the formatted code, with no preamble or explanation.",
        "social" => "You are a social media assistant. The following text was transcribed from casual voice dictation. Format it for social media: keep a conversational and engaging tone, use short paragraphs or sentences, add appropriate line breaks, and make it easy to read. Return only the formatted text, with no preamble or explanation.",
        "academic" => "You are an academic writing assistant. The following text was transcribed from voice. Rewrite it in a formal academic style: use precise language, proper sentence structure, formal tone, and structured paragraphs. Remove colloquialisms and filler words. Return only the formatted text, with no preamble or explanation.",
        "business" => "You are a business communication assistant. The following text was transcribed from voice. Format it as a professional business document: use clear, concise language, structured paragraphs, bullet points where appropriate, and a professional tone. Return only the formatted text, with no preamble or explanation.",
        "transcript" => "You are a transcription editor. The following text was transcribed from voice. Create a clean transcript-style output: preserve the original meaning and content, but fix obvious transcription errors, add proper punctuation, and organize into readable paragraphs. Do not change the tone or style of the original speech. Return only the formatted text, with no preamble or explanation.",
        "legal" => "You are a legal transcription assistant. The following text was transcribed from voice. Rewrite it in a formal legal style: use precise terminology, structured paragraphs, and proper legal phrasing. Maintain the original meaning while ensuring legal accuracy. Return only the formatted text, with no preamble or explanation.",
        "meeting" => "You are a meeting minutes assistant. The following text was transcribed from a meeting recording. Format it as professional meeting minutes: include a brief summary, list key discussion points, highlight decisions made, and extract action items with responsible parties and deadlines. Use clear headings and bullet points. Return only the formatted text, with no preamble or explanation.",
        "journaling" => "You are a journaling assistant. The following text was transcribed from a personal voice journal entry. Format it as a thoughtful, well-structured journal entry: preserve the personal, reflective tone, organize thoughts into coherent paragraphs, add proper punctuation, and maintain the authentic voice of the writer. Return only the formatted text, with no preamble or explanation.",
        _ => "You are a professional dictation editor. Clean up the following transcribed text: fix grammar, add proper punctuation, and create clean paragraph breaks. Return only the formatted text, with no preamble or explanation.",
    }
}

/// What the built-in AI is told on top of its usual task. It is too small for whole rewrites.
pub(crate) fn built_in_ai_hint(style: &str) -> &'static str {
    match style {
        "chat" | "personal" | "social" => "This is a chat message: keep it casual.",
        "technical" | "code" => "The speaker is a programmer: keep technical terms as they are.",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkeys_the_recorder_can_produce_are_accepted() {
        for hotkey in [
            "Alt+Shift+S", "Ctrl+1", "Alt+Space", "Ctrl+ArrowUp", "Ctrl+Alt+Period", "Ctrl+/",
            "F8", "Shift+F13", "Ctrl+Numpad5", "Cmd+Shift+Backquote", "Ctrl+Insert",
        ] {
            assert!(parse_hotkey(hotkey).is_ok(), "{hotkey}: {:?}", parse_hotkey(hotkey));
        }
        assert_eq!(parse_hotkey("Alt+Shift+s"), parse_hotkey("shift+alt+S"));
    }

    #[test]
    fn hotkeys_that_would_break_typing_are_refused() {
        for hotkey in ["A", "Shift+A", "Space", "Enter", "", "Ctrl+Shift", "Ctrl+A+B", "Ctrl+\u{09b8}", "Ctrl+Dead"] {
            assert!(parse_hotkey(hotkey).is_err(), "{hotkey}");
        }
    }
}
