use flate2::{write::GzEncoder, Compression};
use httpmock::prelude::*;
use std::collections::HashSet;
use std::io::Write;
use std::sync::Arc;
use whisprtypr_lib::downloader::ModelDownloader;
use whisprtypr_lib::transcription::{
    get_model_filename, tinyasr_languages, tinyasr_pack, Transcriber, TINYASR_BASE_URL,
};
use whisprtypr_lib::utils::{is_model_language_supported, is_valid_language_code};

fn gz(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

fn serve<'a>(server: &'a MockServer, file: &str, body: Vec<u8>) -> httpmock::Mock<'a> {
    let path = format!("/{file}.gz");
    server.mock(|when, then| {
        when.method(GET).path(path);
        then.status(200).body(body);
    })
}

fn downloader_for(server: &MockServer, dir: &std::path::Path) -> ModelDownloader {
    let mut downloader = ModelDownloader::new(dir.to_path_buf());
    downloader.test_url_override = Some(server.base_url());
    downloader
}

#[test]
fn every_language_is_accepted_by_the_app() {
    let mut seen = HashSet::new();
    for language in tinyasr_languages() {
        assert!(seen.insert(language), "{language} is listed twice");
        assert!(is_valid_language_code(language), "{language}");
        assert!(is_model_language_supported("tinyasr", language));
    }
    assert_eq!(tinyasr_pack("bn"), Some("bn"));
    assert_eq!(tinyasr_pack("uk"), Some("en-ru-uk"));

    // TinyASR needs to be told the language.
    assert!(!is_model_language_supported("tinyasr", "auto"));
    assert!(!is_model_language_supported("tinyasr", "cy"));
    assert!(TINYASR_BASE_URL.starts_with("https://"));
    assert_eq!(get_model_filename("tinyasr"), "tinyasr");
}

#[tokio::test]
async fn packs_are_unpacked_side_by_side_and_fetched_once() {
    let server = MockServer::start();
    let vad = serve(&server, "silero_vad.onnx", gz(b"vad"));
    let english = serve(&server, "en-ru-uk.tzf", gz(b"english"));
    let bengali = serve(&server, "bn.tzf", gz(b"bengali"));
    let dir = tempfile::tempdir().unwrap();
    let downloader = downloader_for(&server, dir.path());
    assert!(!downloader.is_model_downloaded("tinyasr"));

    // Without a language the default (English) is installed.
    let model_dir = downloader.download_model("tinyasr", |_| {}).await.unwrap();
    assert!(downloader.is_model_downloaded("tinyasr"));
    downloader.download_tinyasr("bn", |_| {}).await.unwrap();
    // Russian is in the English pack.
    downloader.download_tinyasr("ru", |_| {}).await.unwrap();

    assert_eq!(
        std::fs::read(model_dir.join("silero_vad.onnx")).unwrap(),
        b"vad"
    );
    assert_eq!(
        std::fs::read(model_dir.join("en-ru-uk.tzf")).unwrap(),
        b"english"
    );
    assert_eq!(std::fs::read(model_dir.join("bn.tzf")).unwrap(), b"bengali");
    assert_eq!(std::fs::read_dir(&model_dir).unwrap().count(), 3);
    vad.assert();
    english.assert();
    bengali.assert();

    downloader.delete_model("tinyasr").await.unwrap();
    assert!(!downloader.is_model_downloaded("tinyasr"));
}

#[tokio::test]
async fn simultaneous_requests_download_a_pack_once() {
    let server = MockServer::start();
    serve(&server, "silero_vad.onnx", gz(b"vad"));
    let bengali = serve(&server, "bn.tzf", gz(b"bengali"));
    let dir = tempfile::tempdir().unwrap();
    let downloader = Arc::new(downloader_for(&server, dir.path()));

    let (a, b) = tokio::join!(
        downloader.download_tinyasr("bn", |_| {}),
        downloader.download_tinyasr("bn", |_| {})
    );
    a.unwrap();
    b.unwrap();
    bengali.assert();
}

#[tokio::test]
async fn a_failed_pack_leaves_installed_languages_alone() {
    let server = MockServer::start();
    serve(&server, "silero_vad.onnx", gz(b"vad"));
    serve(&server, "en-ru-uk.tzf", gz(b"english"));
    let mut truncated = gz(&[7u8; 4096]);
    truncated.truncate(truncated.len() - 6);
    serve(&server, "bn.tzf", truncated);
    let dir = tempfile::tempdir().unwrap();
    let downloader = downloader_for(&server, dir.path());

    let model_dir = downloader.download_tinyasr("en", |_| {}).await.unwrap();
    assert!(downloader.download_tinyasr("bn", |_| {}).await.is_err()); // damaged
    assert!(downloader.download_tinyasr("fr", |_| {}).await.is_err()); // 404
    assert!(downloader.download_tinyasr("cy", |_| {}).await.is_err()); // unsupported

    assert!(downloader.is_model_downloaded("tinyasr"));
    assert_eq!(std::fs::read_dir(&model_dir).unwrap().count(), 2);
}

/// Runs the real models. Unpack `silero_vad.onnx` and the packs into one folder, then:
/// `TINYASR_MODELS=<folder> cargo test --test tinyasr -- --ignored --nocapture`
/// `TINYASR_AUDIO=<language>:<16 kHz mono wav>,...` transcribes recordings as well.
#[test]
#[ignore = "needs the downloaded language packs"]
fn real_packs_load_for_every_language() {
    let models = std::env::var("TINYASR_MODELS").expect("TINYASR_MODELS is not set");
    let silence = vec![0.0f32; 16_000 * 8];
    for language in tinyasr_languages() {
        let mut transcriber = Transcriber::new("tinyasr", &models, language)
            .unwrap_or_else(|e| panic!("{language}: {e}"));
        transcriber.warm_up().unwrap();
        let text = transcriber
            .transcribe(&silence)
            .unwrap_or_else(|e| panic!("{language}: {e}"));
        assert_eq!(text, "", "{language}");
    }

    for item in std::env::var("TINYASR_AUDIO")
        .unwrap_or_default()
        .split(',')
        .filter(|item| !item.is_empty())
    {
        let (language, path) = item.split_once(':').unwrap();
        let samples: Vec<f32> = hound::WavReader::open(path)
            .unwrap()
            .samples::<i16>()
            .map(|sample| f32::from(sample.unwrap()) / 32768.0)
            .collect();
        let mut transcriber = Transcriber::new("tinyasr", &models, language).unwrap();
        let started = std::time::Instant::now();
        let text = transcriber.transcribe(&samples).unwrap();
        println!(
            "[{language}] {:.1}s audio in {:.2?}: {text}",
            samples.len() as f32 / 16_000.0,
            started.elapsed()
        );
        assert!(!text.is_empty(), "{path}");
    }
}
