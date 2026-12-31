use crate::{
    text_inject::TextInjector, CommandError, CommandResult, DbState, TextInjectionRateLimiter,
    TextInjectorState,
};
use std::sync::{Arc, Mutex};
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
    if clipboard_only {
        return injector
            .0
            .lock()
            .unwrap()
            .copy_text(&sanitized)
            .map_err(CommandError::TextInjection);
    }

    type_at_cursor(&app, &injector.0, &sanitized).map_err(CommandError::TextInjection)
}

/// Type `text` where the cursor is. Must run on the main thread.
pub(crate) fn type_at_cursor(
    app: &AppHandle,
    injector: &Arc<Mutex<TextInjector>>,
    text: &str,
) -> Result<(), String> {
    let paste = injector.lock().unwrap().inject_text(text)?;
    if let Some(paste) = paste {
        let (app, injector) = (app.clone(), injector.clone());
        std::thread::spawn(move || {
            std::thread::sleep(CLIPBOARD_RESTORE_DELAY);
            let _ = app
                .run_on_main_thread(move || injector.lock().unwrap().restore_clipboard(paste));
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
