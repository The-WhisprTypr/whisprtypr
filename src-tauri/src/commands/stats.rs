use crate::usage::{Feedback, Ping, Usage};
use crate::{CommandError, CommandResult, DbState, LicenseManagerState};
use tauri::State;

/// What would be sent today, for the user to read.
#[tauri::command]
pub fn preview_usage_stats(db: State<DbState>, license_manager: State<LicenseManagerState>) -> CommandResult<Ping> {
    let id = db.0.get_usage_state().map_err(CommandError::Database)?.0;
    let access = license_manager.0.access(&db.0);
    crate::usage::ping(&db.0, access, id.unwrap_or_else(|| "a random number, made when you turn this on".to_string()))
        .map_err(CommandError::Transcription)
}

#[tauri::command]
pub async fn send_feedback(kind: String, rating: Option<u8>, message: String, email: Option<String>) -> CommandResult<()> {
    let message = crate::utils::sanitize_text(message.trim(), 8_000).map_err(CommandError::PostProcessing)?;
    Usage::new()
        .feedback(&Feedback {
            kind,
            rating: rating.filter(|r| (1..=5).contains(r)),
            message,
            email: email.map(|e| e.trim().to_string()).filter(|e| !e.is_empty()),
            version: crate::APP_VERSION,
            os: std::env::consts::OS,
        })
        .await
        .map_err(CommandError::Transcription)
}
