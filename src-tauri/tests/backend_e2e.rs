use httpmock::prelude::*;
use whisprtypr_lib::database::Database;
use whisprtypr_lib::downloader::ModelDownloader;
use whisprtypr_lib::post_process::PostProcessor;


fn test_database() -> (tempfile::TempDir, Database) {
    let dir = tempfile::tempdir().unwrap();
    let db = Database::new(dir.path().to_path_buf()).unwrap();
    (dir, db)
}

#[test]
fn e2e_onboarding_selects_model_completes_setup_and_persists() {
    let dir = tempfile::tempdir().unwrap();
    let app_data_dir = dir.path().join("app-data");
    let models_dir = app_data_dir.join("models");
    let db = Database::new(app_data_dir.clone()).unwrap();
    let downloader = ModelDownloader::new(models_dir);
    let model_path = downloader.get_model_path("large-v3-turbo");

    std::fs::create_dir_all(model_path.parent().unwrap()).unwrap();
    std::fs::write(&model_path, b"fake base model").unwrap();

    assert!(downloader.is_model_downloaded("large-v3-turbo"));
    db.set_model_downloaded("large-v3-turbo", true, Some(&model_path.to_string_lossy()))
        .unwrap();
    db.set_selected_model(Some("large-v3-turbo")).unwrap();
    db.update_setting("language", "en").unwrap();
    db.set_setup_complete(true).unwrap();

    let state = db.get_app_state().unwrap();
    assert!(!state.is_first_launch);
    assert!(state.setup_complete);
    assert_eq!(state.selected_model_id, Some("large-v3-turbo".to_string()));

    drop(db);
    let reopened = Database::new(app_data_dir).unwrap();
    let settings = reopened.get_settings().unwrap();
    let state = reopened.get_app_state().unwrap();
    let model = reopened.get_model("large-v3-turbo").unwrap().unwrap();

    assert_eq!(settings.selected_model_id, "large-v3-turbo");
    assert_eq!(settings.language, "en");
    assert!(state.setup_complete);
    assert!(model.downloaded);
    assert_eq!(
        model.download_path,
        Some(model_path.to_string_lossy().to_string())
    );
}

#[test]
fn e2e_dictation_post_processing_history_search_and_cleanup() {
    let (_dir, db) = test_database();
    let processor = PostProcessor::new();
    let processed = processor
        .process("open file main dot rs new line function create user insert question mark");

    let first_id = db
        .add_transcription(&processed, "base", "en", 1400)
        .unwrap();
    let second_id = db
        .add_transcription("plain follow up note", "base", "en", 800)
        .unwrap();

    assert!(second_id > first_id);
    assert_eq!(db.get_transcription_history_count(None).unwrap(), 2);
    assert!(processed.contains("@main.rs"));
    assert!(processed.contains("createUser()"));

    let code_matches = db
        .get_transcription_history(Some("@main.rs"), 0, 10)
        .unwrap();
    assert_eq!(code_matches.len(), 1);
    assert_eq!(code_matches[0].id, first_id);

    db.delete_transcription(first_id).unwrap();
    assert_eq!(db.get_transcription_history_count(None).unwrap(), 1);

    db.clear_transcription_history().unwrap();
    assert_eq!(db.get_transcription_history_count(None).unwrap(), 0);
}

#[tokio::test]
async fn e2e_model_download_updates_database_and_survives_reopen() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/ggml-base.bin");
        then.status(200)
            .header("content-length", "4096")
            .body(vec![7u8; 4096]);
    });

    let dir = tempfile::tempdir().unwrap();
    let app_data_dir = dir.path().join("app-data");
    let models_dir = app_data_dir.join("models");
    let db = Database::new(app_data_dir.clone()).unwrap();
    let mut downloader = ModelDownloader::new(models_dir);
    downloader.test_url_override = Some(server.url("/ggml-base.bin"));

    let downloaded_path = downloader.download_model("large-v3-turbo", |_| {}).await.unwrap();

    mock.assert();
    assert!(downloaded_path.exists());
    assert!(downloader.is_model_downloaded("large-v3-turbo"));

    db.set_model_downloaded("large-v3-turbo", true, Some(&downloaded_path.to_string_lossy()))
        .unwrap();

    let model = db.get_model("large-v3-turbo").unwrap().unwrap();
    assert!(model.downloaded);
    assert_eq!(
        model.download_path,
        Some(downloaded_path.to_string_lossy().to_string())
    );

    drop(db);
    let reopened = Database::new(app_data_dir).unwrap();
    let reopened_model = reopened.get_model("large-v3-turbo").unwrap().unwrap();

    assert!(reopened_model.downloaded);
    assert_eq!(
        reopened_model.download_path,
        Some(downloaded_path.to_string_lossy().to_string())
    );
}
