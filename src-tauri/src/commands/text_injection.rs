use crate::{
    CommandError, CommandResult, DbState, TextInjectionRateLimiter, TextInjectorState,
};
use std::time::Duration;
use tauri::{AppHandle, State};

/// How long applications get to read the clipboard after Ctrl/Cmd+V.
const CLIPBOARD_RESTORE_DELAY: Duration = Duration::from_millis(600);

// Both commands stay synchronous on purpose: Tauri runs those on the main thread, which macOS
// requires for keyboard events.

#[tauri::command]
pub fn inject_text(
    app: AppHandle,
    db: State<DbState>,
    injector: State<TextInjectorState>,
    rate_limiter: State<TextInjectionRateLimiter>,
    text: String,
) -> CommandResult<()> {
    if !rate_limiter.0.check("inject_text") {
        return Err(CommandError::TextInjection(
            "Rate limit exceeded. Please wait before injecting more text.".to_string(),
        ));
    }

    let sanitized =
        crate::utils::sanitize_text(&text, 100_000).map_err(CommandError::TextInjection)?;

    if sanitized.is_empty() {
        return Err(CommandError::TextInjection("No text to inject".to_string()));
    }

    let clipboard_only = db.0.get_settings().is_ok_and(|s| s.clipboard_mode);
    let shared = injector.0.clone();
    let mut injector_guard = shared.lock().unwrap();
    if clipboard_only {
        return injector_guard
            .copy_text(&sanitized)
            .map_err(CommandError::TextInjection);
    }

    let restore = injector_guard
        .inject_text(&sanitized)
        .map_err(CommandError::TextInjection)?;
    drop(injector_guard);

    if restore {
        std::thread::spawn(move || {
            std::thread::sleep(CLIPBOARD_RESTORE_DELAY);
            let _ = app.run_on_main_thread(move || shared.lock().unwrap().restore_clipboard());
        });
    }
    Ok(())
}

#[tauri::command]
pub fn execute_keyboard_shortcut(
    injector: State<TextInjectorState>,
    shortcut: String,
) -> CommandResult<()> {
    let allowed_shortcuts = [
        "undo",
        "redo",
        "copy",
        "cut",
        "paste",
        "select_all",
        "backspace_word",
        "backspace",
        "delete",
        "delete_word",
        "delete_line",
        "enter",
        "tab",
        "escape",
        "page_up",
        "page_down",
        "left",
        "right",
        "up",
        "down",
        "home",
        "end",
        "word_left",
        "word_right",
        "select_left",
        "select_right",
        "select_up",
        "select_down",
        "select_word_left",
        "select_word_right",
        "select_to_start",
        "select_to_end",
    ];
    if !allowed_shortcuts.contains(&shortcut.as_str()) {
        return Err(CommandError::TextInjection(format!(
            "Invalid shortcut: {}",
            shortcut
        )));
    }

    let mut injector_guard = injector.0.lock().unwrap();
    injector_guard
        .execute_shortcut(&shortcut)
        .map_err(CommandError::TextInjection)
}
