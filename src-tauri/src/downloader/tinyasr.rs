use crate::downloader::{DownloadProgress, ModelDownloader};
use crate::transcription::{
    tinyasr_pack, tinyasr_pack_filename, TINYASR_BASE_URL, TINYASR_MODEL_ID, TINYASR_VAD_FILE,
};
use futures_util::StreamExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use tokio::fs;
use tokio::io::AsyncWriteExt;

/// Downloads the files needed to recognize `language`, skipping those already installed.
///
/// TinyASR ships one ~35 MB pack per group of languages, so several packs can live side by side
/// in the model directory. A failed or cancelled download leaves the installed ones untouched.
pub(crate) async fn download_language_pack<F>(
    downloader: &ModelDownloader,
    language: &str,
    progress_callback: F,
    cancel_token: &AtomicBool,
) -> Result<PathBuf, String>
where
    F: Fn(DownloadProgress) + Send + 'static,
{
    let pack = tinyasr_pack(language)
        .ok_or_else(|| format!("TinyASR does not support language '{}'", language))?;
    let model_dir = downloader.get_model_path(TINYASR_MODEL_ID);
    fs::create_dir_all(&model_dir)
        .await
        .map_err(|e| format!("Failed to create TinyASR model directory: {}", e))?;

    let base_url = downloader
        .test_url_override
        .as_deref()
        .unwrap_or(TINYASR_BASE_URL);

    // The pack comes last: its presence is what marks a language as installed.
    for filename in [TINYASR_VAD_FILE.to_string(), tinyasr_pack_filename(pack)] {
        let final_path = model_dir.join(&filename);
        if final_path.is_file() {
            continue;
        }

        let archive_path = model_dir.join(format!("{filename}.gz.tmp"));
        let unpacked_path = model_dir.join(format!("{filename}.tmp"));
        let url = format!("{base_url}/{filename}.gz");

        let result = async {
            fetch(
                downloader,
                &url,
                &archive_path,
                &progress_callback,
                cancel_token,
            )
            .await?;
            unpack(archive_path.clone(), unpacked_path.clone()).await?;
            fs::rename(&unpacked_path, &final_path)
                .await
                .map_err(|e| format!("Failed to finalize {}: {}", filename, e))
        }
        .await;

        let _ = fs::remove_file(&archive_path).await;
        if let Err(e) = result {
            let _ = fs::remove_file(&unpacked_path).await;
            return Err(e);
        }
    }

    Ok(model_dir)
}

async fn fetch<F>(
    downloader: &ModelDownloader,
    url: &str,
    path: &Path,
    progress_callback: &F,
    cancel_token: &AtomicBool,
) -> Result<(), String>
where
    F: Fn(DownloadProgress) + Send + 'static,
{
    let response = downloader
        .client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Failed to download TinyASR language pack: {}", e))?;

    if !response.status().is_success() {
        return Err(format!(
            "TinyASR download failed with status: {}",
            response.status()
        ));
    }

    let total_bytes = response.content_length().unwrap_or(0);
    let mut bytes_downloaded = 0u64;
    let mut output = fs::File::create(path)
        .await
        .map_err(|e| format!("Failed to create temp file: {}", e))?;
    let mut stream = response.bytes_stream();

    while let Some(chunk) = stream.next().await {
        if ModelDownloader::is_cancelled(cancel_token) {
            return Err("Download cancelled".to_string());
        }

        let chunk = chunk.map_err(|e| format!("Download error: {}", e))?;
        output
            .write_all(&chunk)
            .await
            .map_err(|e| format!("Failed to write chunk: {}", e))?;
        bytes_downloaded += chunk.len() as u64;

        progress_callback(DownloadProgress {
            model_id: TINYASR_MODEL_ID.to_string(),
            bytes_downloaded,
            total_bytes,
            percentage: if total_bytes > 0 {
                bytes_downloaded as f32 / total_bytes as f32 * 100.0
            } else {
                0.0
            },
        });
    }

    output
        .flush()
        .await
        .map_err(|e| format!("Failed to flush file: {}", e))
}

/// Unpacks a .gz file; its checksum catches truncated or damaged downloads.
async fn unpack(archive: PathBuf, target: PathBuf) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        let input = std::io::BufReader::new(std::fs::File::open(&archive)?);
        let mut output = std::fs::File::create(&target)?;
        std::io::copy(&mut flate2::bufread::GzDecoder::new(input), &mut output)?;
        output.sync_all()
    })
    .await
    .map_err(|e| format!("Failed to unpack TinyASR language pack: {}", e))?
    .map_err(|e| format!("Failed to unpack TinyASR language pack: {}", e))
}

/// Whether TinyASR can recognize at least one language right now.
pub(crate) fn is_any_pack_downloaded(model_dir: &Path) -> bool {
    model_dir.join(TINYASR_VAD_FILE).is_file()
        && std::fs::read_dir(model_dir).is_ok_and(|entries| {
            entries
                .flatten()
                .any(|entry| entry.path().extension().is_some_and(|ext| ext == "tzf"))
        })
}
