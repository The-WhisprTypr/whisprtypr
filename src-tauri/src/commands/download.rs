use crate::{
    transcription::TINYASR_MODEL_ID, CommandError, CommandResult, DbState, DownloaderState, LicenseManagerState,
};
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
pub async fn download_model(
    app: AppHandle,
    downloader: State<'_, DownloaderState>,
    db: State<'_, DbState>,
    license_manager: State<'_, LicenseManagerState>,
    model_id: String,
    language: Option<String>,
) -> CommandResult<String> {
    let db = db.0.clone();
    let license_manager = license_manager.0.clone();
    let downloader = downloader.0.clone();

    crate::ensure_model_access(&db, &license_manager, &model_id).await?;

    let app_clone = app.clone();
    let model_id_clone = model_id.clone();

    let on_progress = move |progress: crate::downloader::DownloadProgress| {
        let _ = app_clone.emit("download-progress", progress);
    };

    // TinyASR has a separate download per language; every other model is a single one.
    let model_path = match language {
        Some(language) if model_id == TINYASR_MODEL_ID => {
            downloader.download_tinyasr(&language, on_progress).await
        }
        _ => downloader.download_model(&model_id, on_progress).await,
    }
    .map_err(CommandError::Download)?;

    let path_str = model_path.to_str().unwrap().to_string();
    db.set_model_downloaded(&model_id_clone, true, Some(&path_str))
        .map_err(CommandError::Database)?;

    Ok(path_str)
}

#[tauri::command]
pub async fn delete_model(
    downloader: State<'_, DownloaderState>,
    db: State<'_, DbState>,
    model_id: String,
) -> CommandResult<()> {
    downloader
        .0
        .delete_model(&model_id)
        .await
        .map_err(CommandError::Download)?;
    db.0.set_model_downloaded(&model_id, false, None)
        .map_err(CommandError::Database)?;
    Ok(())
}

#[tauri::command]
pub fn cancel_model_download(downloader: State<'_, DownloaderState>, model_id: String) -> bool {
    downloader.0.cancel_download(&model_id)
}

#[tauri::command]
pub fn is_model_downloaded(
    _db: State<DbState>,
    downloader: State<DownloaderState>,
    model_id: String,
) -> CommandResult<bool> {
    let known = crate::transcription::LOCAL_MODEL_IDS.contains(&model_id.as_str())
        || model_id == crate::translation::local::MODEL_ID;
    if !known {
        return Err(CommandError::Database(
            rusqlite::Error::InvalidParameterName("Invalid model ID".to_string()),
        ));
    }
    Ok(downloader.0.is_model_downloaded(&model_id))
}

#[tauri::command]
pub fn get_downloaded_models(downloader: State<DownloaderState>) -> Vec<String> {
    downloader.0.get_downloaded_models()
}

#[tauri::command]
pub fn get_model_path(
    downloader: State<DownloaderState>,
    model_id: String,
) -> CommandResult<String> {
    if !crate::transcription::LOCAL_MODEL_IDS.contains(&model_id.as_str()) {
        return Err(CommandError::Database(
            rusqlite::Error::InvalidParameterName("Invalid model ID".to_string()),
        ));
    }
    Ok(downloader
        .0
        .get_model_path(&model_id)
        .to_string_lossy()
        .to_string())
}
