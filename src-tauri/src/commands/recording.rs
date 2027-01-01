use crate::{
    audio::{AudioCaptureSource, AudioInputDevice, AudioOutputDevice, AudioRecorder},
    CommandError, CommandResult, DbState, LicenseManagerState, RecorderState, RecordingRateLimiter,
};
use log::{debug, error, warn};
use tauri::{AppHandle, Emitter, Manager, State};

#[tauri::command]
pub fn get_audio_input_devices() -> CommandResult<Vec<AudioInputDevice>> {
    AudioRecorder::list_input_devices().map_err(CommandError::Recording)
}

#[tauri::command]
pub fn get_audio_output_devices() -> CommandResult<Vec<AudioOutputDevice>> {
    AudioRecorder::list_output_devices().map_err(CommandError::Recording)
}

#[tauri::command]
pub fn set_audio_input_device(
    recorder: State<RecorderState>,
    device_name: Option<String>,
) -> CommandResult<()> {
    let mut recorder_guard = recorder.0.lock().unwrap();

    if recorder_guard.is_none() {
        *recorder_guard = Some(AudioRecorder::new().map_err(CommandError::Recording)?);
    }

    if let Some(ref mut rec) = *recorder_guard {
        rec.set_input_device(device_name)
            .map_err(CommandError::Recording)?;
    }

    Ok(())
}

#[tauri::command]
pub fn set_audio_capture_config(
    recorder: State<RecorderState>,
    capture_source: AudioCaptureSource,
    input_device_name: Option<String>,
    output_device_name: Option<String>,
) -> CommandResult<()> {
    let mut recorder_guard = recorder.0.lock().unwrap();

    if recorder_guard.is_none() {
        *recorder_guard = Some(AudioRecorder::new().map_err(CommandError::Recording)?);
    }

    if let Some(ref mut rec) = *recorder_guard {
        rec.set_capture_config(capture_source, input_device_name, output_device_name)
            .map_err(CommandError::Recording)?;
    }

    Ok(())
}

#[tauri::command]
pub async fn start_recording(
    db: State<'_, DbState>,
    license_manager: State<'_, LicenseManagerState>,
    recorder: State<'_, RecorderState>,
    rate_limiter: State<'_, RecordingRateLimiter>,
) -> CommandResult<()> {
    let recorder = recorder.0.clone();

    let settings = db.0.get_settings().map_err(CommandError::Database)?;
    crate::ensure_model_access(&db.0, &license_manager.0, &settings.selected_model_id).await?;

    if !rate_limiter.0.check("start_recording") {
        return Err(crate::CommandError::Recording(
            "Rate limit exceeded. Please wait before starting another recording.".to_string(),
        ));
    }

    let input_device_name = settings.input_device_name;

    debug!("start_recording called");
    // Opening an audio device can take a while, so keep it off the async threads.
    tokio::task::spawn_blocking(move || {
        let mut recorder_guard = recorder.lock().unwrap_or_else(|e| e.into_inner());
        if recorder_guard.is_none() {
            *recorder_guard = Some(AudioRecorder::new()?);
        }
        let rec = recorder_guard.as_mut().expect("just created");
        rec.prefer_input_device(input_device_name);
        rec.start_recording()
    })
    .await
    .map_err(|_| crate::CommandError::Recording("Audio input crashed".to_string()))?
    .map_err(|e| {
        error!("Failed to start recording: {}", e);
        crate::CommandError::Recording(e)
    })?;
    debug!("Recording started successfully");

    Ok(())
}

#[tauri::command]
pub async fn stop_recording(recorder: State<'_, RecorderState>) -> CommandResult<Vec<f32>> {
    let recorder = recorder.0.clone();
    tokio::task::spawn_blocking(move || {
        match recorder.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
            Some(rec) => rec.stop_recording(),
            None => Err("No recorder initialized".to_string()),
        }
    })
    .await
    .map_err(|_| crate::CommandError::Recording("Audio input crashed".to_string()))?
    .map_err(|e| {
        error!("Failed to stop recording: {}", e);
        crate::CommandError::Recording(e)
    })
}

/// Listen for three seconds without a licence check, for the setup screen. Emits
/// `microphone-level` ten times a second and returns the loudest level.
#[tauri::command]
pub async fn test_microphone(app: AppHandle, device_name: Option<String>) -> CommandResult<f32> {
    tokio::task::spawn_blocking(move || {
        let mut recorder = AudioRecorder::new()?;
        recorder.prefer_input_device(device_name);
        recorder.start_recording()?;
        let mut loudest = 0.0f32;
        for _ in 0..30 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            let level = recorder.current_level();
            loudest = loudest.max(level);
            let _ = app.emit("microphone-level", level);
        }
        recorder.cancel_recording();
        Ok(loudest)
    })
    .await
    .map_err(|_| CommandError::Recording("Audio input crashed".to_string()))?
    .map_err(CommandError::Recording)
}

#[tauri::command]
pub async fn save_temp_audio(
    app: AppHandle,
    db: State<'_, DbState>,
    license_manager: State<'_, LicenseManagerState>,
    samples: Vec<f32>,
) -> CommandResult<String> {
    let db = db.0.clone();
    let license_manager = license_manager.0.clone();

    let model = db.get_settings().map_err(CommandError::Database)?.selected_model_id;
    crate::ensure_model_access(&db, &license_manager, &model).await?;

    let temp_dir = app
        .path()
        .app_cache_dir()
        .map_err(|e| crate::CommandError::Io(std::io::Error::other(e.to_string())))?;
    std::fs::create_dir_all(&temp_dir).map_err(crate::CommandError::Io)?;

    let file_path = temp_dir.join(format!("temp_recording_{}.wav", uuid::Uuid::new_v4()));
    let path_str = file_path
        .to_str()
        .ok_or_else(|| crate::CommandError::Io(std::io::Error::other("Invalid path")))?;

    crate::audio::save_wav(&samples, path_str).map_err(crate::CommandError::Recording)?;

    Ok(path_str.to_string())
}

#[tauri::command]
pub fn cancel_recording(
    recorder: State<RecorderState>,
    live: State<super::LiveDictationState>,
) -> CommandResult<()> {
    super::live::cancel_live_dictation(&live);
    super::live::stop_live_preview(&live);
    let mut recorder_guard = recorder.0.lock().unwrap();

    if let Some(ref mut rec) = *recorder_guard {
        rec.cancel_recording();
    }

    Ok(())
}

#[tauri::command]
pub fn is_recording(recorder: State<RecorderState>) -> bool {
    let recorder_guard = recorder.0.lock().unwrap();
    recorder_guard
        .as_ref()
        .map(|r| r.is_recording())
        .unwrap_or(false)
}

/// Gap between the overlay and the edge of the screen, in logical pixels.
const OVERLAY_MARGIN: f64 = 12.0;
/// Size of the window in tauri.conf.json, in logical pixels.
const OVERLAY_SIZE: (f64, f64) = (340.0, 68.0);

/// Top-left corner of the overlay inside a screen area. All values are physical pixels.
pub fn overlay_origin(
    position: &str,
    area: (i32, i32, u32, u32),
    window: (u32, u32),
    margin: i32,
) -> (i32, i32) {
    let (left, top, width, height) = area;
    let free_x = width as i32 - window.0 as i32;
    let free_y = height as i32 - window.1 as i32;
    let x = if position.ends_with("left") {
        left + margin
    } else if position.ends_with("right") {
        left + free_x - margin
    } else {
        left + free_x / 2
    };
    let y = if position.starts_with("bottom") {
        top + free_y - margin
    } else {
        top + margin
    };
    (x, y)
}

/// Show the overlay pill. `state` is "recording", "processing" or "error"; `message` replaces the
/// default label.
#[tauri::command]
pub async fn show_recording_overlay(
    app: AppHandle,
    position: Option<String>,
    state: Option<String>,
    message: Option<String>,
) -> CommandResult<()> {
    let Some(overlay) = app.get_webview_window("recording-overlay") else {
        warn!("Recording window not found");
        return Ok(());
    };
    let failed = |e: tauri::Error| {
        warn!("Failed to show overlay: {}", e);
        CommandError::Recording(format!("Failed to show overlay: {}", e))
    };

    let state = state.unwrap_or_else(|| "recording".to_string());
    let label = message.unwrap_or_else(|| {
        match state.as_str() {
            "processing" => "Transcribing",
            "error" => "Something went wrong",
            _ => "Recording",
        }
        .to_string()
    });
    overlay
        .eval(format!(
            "document.body.dataset.state = {}; document.getElementById('label').textContent = {}; document.getElementById('label').className = '';",
            serde_json::json!(state),
            serde_json::json!(label),
        ))
        .map_err(failed)?;

    // Use the screen the user is working on.
    let monitor = app
        .cursor_position()
        .ok()
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| overlay.current_monitor().ok().flatten())
        .or_else(|| overlay.primary_monitor().ok().flatten());
    let place = |size: (u32, u32)| {
        let Some(monitor) = &monitor else {
            return;
        };
        let area = monitor.work_area();
        let (x, y) = overlay_origin(
            position.as_deref().unwrap_or("top-center"),
            (
                area.position.x,
                area.position.y,
                area.size.width,
                area.size.height,
            ),
            size,
            (OVERLAY_MARGIN * monitor.scale_factor()) as i32,
        );
        let _ = overlay.set_position(tauri::PhysicalPosition::new(x, y));
    };

    // A window that was never shown does not know its size on every system, so start from the
    // configured one and correct it afterwards if needed.
    let scale = monitor.as_ref().map_or(1.0, |m| m.scale_factor());
    let expected = (
        (OVERLAY_SIZE.0 * scale) as u32,
        (OVERLAY_SIZE.1 * scale) as u32,
    );
    place(expected);
    overlay.show().map_err(failed)?;
    if let Ok(size) = overlay.outer_size() {
        if size.width > 1 && (size.width, size.height) != expected {
            place((size.width, size.height));
        }
    }
    // Clicks must reach the application underneath.
    overlay.set_ignore_cursor_events(true).map_err(failed)?;
    overlay.set_always_on_top(true).map_err(failed)?;
    // GTK lays the window out after it first appears and drops the setting while doing so.
    #[cfg(target_os = "linux")]
    {
        tokio::time::sleep(std::time::Duration::from_millis(120)).await;
        overlay.set_ignore_cursor_events(true).map_err(failed)?;
    }
    debug!("Recording overlay shown");
    Ok(())
}

#[tauri::command]
pub async fn hide_recording_overlay(app: AppHandle) -> CommandResult<()> {
    if let Some(overlay_window) = app.get_webview_window("recording-overlay") {
        overlay_window.hide().map_err(|e| {
            error!("Failed to hide overlay window: {}", e);
            crate::CommandError::Recording(format!("Failed to hide overlay: {}", e))
        })?;

        debug!("Recording overlay hidden");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::overlay_origin;

    #[test]
    fn overlay_stays_inside_the_chosen_screen() {
        // Second monitor, right of a 1920 px wide one, with a 40 px taskbar at the bottom.
        let area = (1920, 0, 2560, 1400);
        let window = (320, 64);
        assert_eq!(overlay_origin("top-left", area, window, 12), (1932, 12));
        assert_eq!(overlay_origin("top-center", area, window, 12), (3040, 12));
        assert_eq!(overlay_origin("top-right", area, window, 12), (4148, 12));
        assert_eq!(overlay_origin("bottom-center", area, window, 12), (3040, 1324));
        assert_eq!(overlay_origin("bottom-right", area, window, 12), (4148, 1324));
    }
}
