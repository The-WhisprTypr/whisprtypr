use crate::{
    cloud_transcription::build_http_client,
    transcription::TINYASR_MODEL_ID,
    utils::{path_has_extension, AUDIO_FILE_EXTENSIONS},
    CommandError, CommandResult, DbState, DownloaderState, LicenseManagerState,
};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

/// Largest file accepted for transcription, local or downloaded.
pub(crate) const MAX_MEDIA_BYTES: u64 = 500 * 1024 * 1024;

/// How old the downloaded yt-dlp may get. YouTube changes often enough to break older ones.
const YT_DLP_MAX_AGE: Duration = Duration::from_secs(14 * 24 * 60 * 60);
const YT_DLP_RELEASE: &str = "https://github.com/yt-dlp/yt-dlp/releases/latest/download";

/// File extension for a download, used as a hint for the decoder. Never contains anything from
/// the query string, which could hold characters Windows does not allow in file names.
fn media_extension(url: &str, content_type: Option<&str>) -> &'static str {
    let path = url::Url::parse(url)
        .map(|u| u.path().to_string())
        .unwrap_or_default();
    let path = std::path::Path::new(&path);
    if let Some(known) = AUDIO_FILE_EXTENSIONS
        .iter()
        .find(|known| path_has_extension(path, &[known]))
    {
        return known;
    }

    let content_type = content_type.unwrap_or_default().to_lowercase();
    [
        ("mpeg", "mp3"),
        ("wav", "wav"),
        ("ogg", "ogg"),
        ("opus", "ogg"),
        ("flac", "flac"),
        ("webm", "webm"),
        ("matroska", "mkv"),
        ("aac", "aac"),
        ("mp4", "m4a"),
        ("m4a", "m4a"),
        ("quicktime", "mov"),
    ]
    .iter()
    .find(|(needle, _)| content_type.contains(needle))
    .map_or("audio", |(_, extension)| extension)
}

pub(crate) async fn download_url_to_temp(
    app: &AppHandle,
    url: &str,
) -> Result<std::path::PathBuf, String> {
    let temp_dir = app.path().app_cache_dir().map_err(|e| e.to_string())?;
    download_to_dir(&temp_dir, url, MAX_MEDIA_BYTES).await
}

/// Stream a download to disk, giving up as soon as it passes `max_bytes`.
async fn download_to_dir(
    dir: &std::path::Path,
    url: &str,
    max_bytes: u64,
) -> Result<std::path::PathBuf, String> {
    use futures_util::StreamExt;
    use std::io::Write;

    let response = build_http_client(600)?
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Failed to download URL: {}", e))?;

    if !response.status().is_success() {
        return Err(format!("Download failed with status {}", response.status()));
    }

    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    if content_type.as_deref().is_some_and(|t| t.contains("text/html")) {
        return Err(
            "That address is a web page, not an audio file. Copy the link of the file itself."
                .to_string(),
        );
    }

    let too_large = || format!("File too large. Maximum size is {}MB.", max_bytes >> 20);
    if response.content_length().is_some_and(|n| n > max_bytes) {
        return Err(too_large());
    }

    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let file_path = dir.join(format!(
        "url_audio_{}.{}",
        uuid::Uuid::new_v4(),
        media_extension(url, content_type.as_deref())
    ));

    let write = async {
        let mut file = std::fs::File::create(&file_path).map_err(|e| e.to_string())?;
        let mut stream = response.bytes_stream();
        let mut received = 0u64;
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| format!("Download was interrupted: {}", e))?;
            received += chunk.len() as u64;
            if received > max_bytes {
                return Err(too_large());
            }
            file.write_all(&chunk).map_err(|e| e.to_string())?;
        }
        Ok(())
    };
    let result: Result<(), String> = write.await;
    if let Err(e) = result {
        let _ = std::fs::remove_file(&file_path);
        return Err(e);
    }

    Ok(file_path)
}

/// Name of the yt-dlp build for this platform, both on GitHub and on disk.
fn yt_dlp_asset() -> &'static str {
    if cfg!(target_os = "windows") {
        "yt-dlp.exe"
    } else if cfg!(target_os = "macos") {
        "yt-dlp_macos"
    } else {
        "yt-dlp"
    }
}

/// Look a file up in the `SHA2-256SUMS` list of a yt-dlp release.
fn checksum_for<'a>(sums: &'a str, asset: &str) -> Option<&'a str> {
    sums.lines().find_map(|line| {
        let mut parts = line.split_whitespace();
        let (sum, name) = (parts.next()?, parts.next()?);
        (name.trim_start_matches('*') == asset).then_some(sum)
    })
}

async fn download_yt_dlp(binary_path: &std::path::Path) -> Result<(), String> {
    use sha2::{Digest, Sha256};

    let client = build_http_client(300)?;
    let get = |name: &str| {
        let request = client.get(format!("{}/{}", YT_DLP_RELEASE, name));
        async move {
            request
                .send()
                .await
                .and_then(|r| r.error_for_status())
                .map_err(|e| format!("Failed to download yt-dlp: {}", e))?
                .bytes()
                .await
                .map_err(|e| format!("Failed to download yt-dlp: {}", e))
        }
    };

    let asset = yt_dlp_asset();
    let sums = get("SHA2-256SUMS").await?;
    let bytes = get(asset).await?;

    let sums = String::from_utf8_lossy(&sums);
    let expected = checksum_for(&sums, asset)
        .ok_or_else(|| "The yt-dlp release has no checksum for this system".to_string())?;
    if !hex::encode(Sha256::digest(&bytes)).eq_ignore_ascii_case(expected) {
        return Err("The yt-dlp download is damaged (checksum mismatch). Please try again.".into());
    }

    let temporary = binary_path.with_extension("download");
    std::fs::write(&temporary, &bytes).map_err(|e| format!("Failed to save yt-dlp: {}", e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&temporary, std::fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
    }
    std::fs::rename(&temporary, binary_path).map_err(|e| format!("Failed to save yt-dlp: {}", e))
}

pub(crate) async fn ensure_yt_dlp(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let bin_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("bin");
    std::fs::create_dir_all(&bin_dir).map_err(|e| e.to_string())?;
    let binary_path = bin_dir.join(yt_dlp_asset());

    let age = std::fs::metadata(&binary_path)
        .and_then(|m| m.modified())
        .ok()
        .map(|t| t.elapsed().unwrap_or_default());
    if age.is_some_and(|age| age < YT_DLP_MAX_AGE) {
        return Ok(binary_path);
    }

    match download_yt_dlp(&binary_path).await {
        Ok(()) => Ok(binary_path),
        Err(e) if age.is_some() => {
            log::warn!("Could not update yt-dlp, using the installed one: {}", e);
            Ok(binary_path)
        }
        Err(e) => Err(format!(
            "{} Make sure your network allows access to GitHub releases.",
            e
        )),
    }
}

pub(crate) async fn extract_youtube_audio(
    app: &AppHandle,
    url: &str,
) -> Result<std::path::PathBuf, String> {
    let temp_dir = app.path().app_cache_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&temp_dir).map_err(|e| e.to_string())?;

    let prefix = format!("yt_audio_{}", uuid::Uuid::new_v4());
    let mut command = std::process::Command::new(ensure_yt_dlp(app).await?);
    command
        // AAC-LC and Opus are the two formats YouTube offers that we can decode ourselves.
        .args([
            "-f",
            "bestaudio[acodec=mp4a.40.2]/bestaudio[acodec=opus]/bestaudio[ext=m4a]/bestaudio",
            "--no-playlist",
            "--no-progress",
            "--max-filesize",
            "500M",
            "-o",
        ])
        .arg(temp_dir.join(format!("{}.%(ext)s", prefix)))
        .arg("--")
        .arg(url);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(crate::license::models::CREATE_NO_WINDOW);
    }

    let output = tokio::task::spawn_blocking(move || command.output())
        .await
        .map_err(|e| format!("Failed to run yt-dlp: {}", e))?
        .map_err(|e| format!("Failed to run yt-dlp: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let reason = stderr
            .lines()
            .rev()
            .find_map(|l| l.strip_prefix("ERROR: "))
            .unwrap_or("yt-dlp failed");
        return Err(format!("Could not get the audio of this video: {}", reason));
    }

    std::fs::read_dir(&temp_dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|entry| entry.path())
        .find(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|name| name.starts_with(&prefix))
        })
        .ok_or_else(|| "The video has no audio, or it is larger than 500MB.".to_string())
}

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

    crate::ensure_app_access_verified(&db, &license_manager).await?;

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
    const VALID_MODEL_IDS: &[&str] = &[
        "tiny",
        "base",
        "small",
        "medium",
        "large",
        "large-v3",
        "large-v3-turbo",
        "tiny.en",
        "base.en",
        "small.en",
        "medium.en",
        "distil-small.en",
        "parakeet-v2",
        "parakeet-v3",
        "qwen3-asr-0.6b",
        "tinyasr",
    ];
    if !VALID_MODEL_IDS.contains(&model_id.as_str()) {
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
    const VALID_MODEL_IDS: &[&str] = &[
        "tiny",
        "base",
        "small",
        "medium",
        "large",
        "large-v3",
        "large-v3-turbo",
        "tiny.en",
        "base.en",
        "small.en",
        "medium.en",
        "distil-small.en",
        "parakeet-v2",
        "parakeet-v3",
        "qwen3-asr-0.6b",
        "tinyasr",
    ];
    if !VALID_MODEL_IDS.contains(&model_id.as_str()) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::prelude::*;

    #[test]
    fn extension_ignores_the_query_string() {
        assert_eq!(media_extension("https://x.y/a.MP3?token=1:2*3", None), "mp3");
        assert_eq!(media_extension("https://x.y/download?id=7", Some("audio/ogg")), "ogg");
        assert_eq!(media_extension("https://x.y/v1.2/file", None), "audio");
    }

    #[test]
    fn checksum_lookup_matches_the_whole_name() {
        let sums = "aaa  yt-dlp\nbbb  yt-dlp.exe\nccc *yt-dlp_macos\n";
        assert_eq!(checksum_for(sums, "yt-dlp"), Some("aaa"));
        assert_eq!(checksum_for(sums, "yt-dlp_macos"), Some("ccc"));
        assert_eq!(checksum_for(sums, "yt-dlp_linux"), None);
    }

    #[tokio::test]
    async fn downloads_are_limited_and_web_pages_refused() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.path("/a.mp3");
            then.status(200).body(vec![1u8; 5000]);
        });
        server.mock(|when, then| {
            when.path("/page");
            then.status(200).header("content-type", "text/html; charset=utf-8").body("<html>");
        });
        let dir = tempfile::tempdir().unwrap();

        let path = download_to_dir(dir.path(), &server.url("/a.mp3?x=1"), 5000).await.unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().len(), 5000);
        assert_eq!(path.extension().unwrap(), "mp3");
        std::fs::remove_file(path).unwrap();

        assert!(download_to_dir(dir.path(), &server.url("/a.mp3"), 4999).await.is_err());
        let error = download_to_dir(dir.path(), &server.url("/page"), 5000).await.unwrap_err();
        assert!(error.contains("web page"));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0, "nothing left behind");
    }
}
