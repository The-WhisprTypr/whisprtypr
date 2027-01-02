use super::transcription::{ensure_model_loaded, lock, Engine};
use crate::database::Meeting;
use crate::meeting::{minutes, Line, MeetingState, News, Running};
use crate::{CommandError, CommandResult, DbState, LicenseManagerState};
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(serde::Serialize)]
pub struct RunningMeeting {
    id: i64,
    elapsed_ms: u64,
    /// Why only the microphone is heard, if so.
    not_heard: Option<String>,
}

impl From<&Running> for RunningMeeting {
    fn from(running: &Running) -> Self {
        Self { id: running.id, elapsed_ms: running.started.elapsed().as_millis() as u64, not_heard: running.not_heard.clone() }
    }
}

fn failed(text: impl Into<String>) -> CommandError {
    CommandError::Transcription(text.into())
}

#[tauri::command]
pub async fn start_meeting(app: AppHandle, license_manager: State<'_, LicenseManagerState>, title: String) -> CommandResult<RunningMeeting> {
    let engine = Engine::new(&app);
    crate::ensure_app_access_verified(&engine.db, &license_manager.0).await?;
    let settings = engine.db.get_settings().map_err(CommandError::Database)?;
    if settings.selected_model_id.starts_with("cloud:") {
        return Err(failed("Meetings are written down on your computer. Choose a model that is not a cloud model under Models."));
    }
    ensure_model_loaded(&app, &engine.transcriber, &engine.downloader, settings.selected_model_id, settings.language).await?;

    let state = app.clone();
    tokio::task::spawn_blocking(move || {
        let meetings = state.state::<MeetingState>();
        // Held until it runs, so that two clicks cannot start two.
        let mut current = lock(&meetings.0);
        if let Some(running) = current.as_ref() {
            return Ok(RunningMeeting::from(running));
        }
        let id = engine.db.create_meeting(title.trim()).map_err(CommandError::Database)?;
        let window = state.clone();
        let started = Running::start(id, settings.input_device_name, engine.db.clone(), engine.transcriber.clone(), move |news: News| {
            let _ = window.emit("meeting", news);
        });
        match started {
            Ok(running) => Ok(RunningMeeting::from(&*current.insert(running))),
            Err(e) => {
                let _ = engine.db.delete_meeting(id);
                Err(CommandError::Recording(e))
            }
        }
    })
    .await
    .map_err(|_| CommandError::Recording("Audio input crashed".to_string()))?
}

/// Ends the meeting once its last words are written down.
#[tauri::command]
pub async fn stop_meeting(app: AppHandle) -> CommandResult<()> {
    let running = lock(&app.state::<MeetingState>().0).take();
    if let Some(running) = running {
        tokio::task::spawn_blocking(move || running.stop()).await.map_err(|_| failed("The meeting ended unexpectedly"))?;
    }
    Ok(())
}

#[tauri::command]
pub fn get_running_meeting(meetings: State<MeetingState>) -> Option<RunningMeeting> {
    lock(&meetings.0).as_ref().map(RunningMeeting::from)
}

#[tauri::command]
pub fn get_meetings(db: State<DbState>, search: String) -> CommandResult<Vec<Meeting>> {
    db.0.get_meetings(&search).map_err(CommandError::Database)
}

#[derive(serde::Serialize)]
pub struct WholeMeeting {
    meeting: Meeting,
    lines: Vec<Line>,
}

fn whole(db: &crate::database::Database, id: i64) -> CommandResult<WholeMeeting> {
    let meeting = db.get_meeting(id).map_err(CommandError::Database)?.ok_or_else(|| failed("This meeting was deleted"))?;
    Ok(WholeMeeting { meeting, lines: db.get_meeting_lines(id).map_err(CommandError::Database)? })
}

#[tauri::command]
pub fn get_meeting(db: State<DbState>, id: i64) -> CommandResult<WholeMeeting> {
    whole(&db.0, id)
}

#[tauri::command]
pub fn update_meeting(
    db: State<DbState>,
    id: i64,
    title: Option<String>,
    notes: Option<String>,
    summary: Option<String>,
    questions: Option<String>,
) -> CommandResult<()> {
    db.0.update_meeting(id, title.as_deref(), notes.as_deref(), summary.as_deref(), questions.as_deref())
        .map_err(CommandError::Database)
}

#[tauri::command]
pub fn delete_meeting(db: State<DbState>, meetings: State<MeetingState>, id: i64) -> CommandResult<()> {
    if lock(&meetings.0).as_ref().is_some_and(|running| running.id == id) {
        return Err(failed("This meeting is still going on. End it first."));
    }
    db.0.delete_meeting(id).map_err(CommandError::Database)
}

/// Works during the meeting too, with what was said so far.
#[tauri::command]
pub async fn ask_meeting(db: State<'_, DbState>, license_manager: State<'_, LicenseManagerState>, id: i64, question: String) -> CommandResult<String> {
    crate::ensure_app_access_verified(&db.0, &license_manager.0).await?;
    let whole = whole(&db.0, id)?;
    if whole.lines.is_empty() && whole.meeting.notes.trim().is_empty() {
        return Err(failed("Nothing was said yet."));
    }
    let text = minutes::material(&whole.meeting.title, &whole.meeting.notes, &whole.lines, Some(&question));
    super::providers::ask_ai(&db.0, &minutes::question_rules(), &text).await
}

/// Writes the minutes and saves them. Gives the meeting a title if `rename`.
#[tauri::command]
pub async fn summarize_meeting(db: State<'_, DbState>, license_manager: State<'_, LicenseManagerState>, id: i64, rename: bool) -> CommandResult<Meeting> {
    crate::ensure_app_access_verified(&db.0, &license_manager.0).await?;
    let whole = whole(&db.0, id)?;
    if whole.lines.is_empty() && whole.meeting.notes.trim().is_empty() {
        return Err(failed("There is nothing to summarise: nobody said anything."));
    }
    let text = minutes::material(&whole.meeting.title, &whole.meeting.notes, &whole.lines, None);
    let answer = super::providers::ask_ai(&db.0, &minutes::summary_rules(), &text).await?;
    let (title, summary) = minutes::split_title(&answer);
    let title = title.filter(|_| rename);
    db.0.update_meeting(id, title.as_deref(), None, Some(&summary), None).map_err(CommandError::Database)?;
    db.0.get_meeting(id).map_err(CommandError::Database)?.ok_or_else(|| failed("This meeting was deleted"))
}
