use whisprtypr_lib::database::{AppSettings, AppState, Database};

fn test_database() -> (tempfile::TempDir, Database) {
    let dir = tempfile::tempdir().unwrap();
    let db = Database::new(dir.path().to_path_buf()).unwrap();
    (dir, db)
}

#[test]
fn default_settings_are_created() {
    let (_dir, db) = test_database();

    let settings = db.get_settings().unwrap();

    assert_eq!(settings.push_to_talk_key, "Alt+Shift+S");
    assert_eq!(settings.toggle_key, "Alt+Shift+D");
    assert_eq!(settings.hotkey_mode, "push-to-talk");
    assert_eq!(settings.language, "en");
    assert_eq!(settings.selected_model_id, "parakeet-v3");
    assert!(settings.show_recording_indicator);
    assert!(settings.show_recording_overlay);
    assert!(settings.play_audio_feedback);
    assert!(!settings.auto_start_on_boot);
    assert!(settings.minimize_to_tray);
    assert!(settings.post_processing_enabled);
    assert!(!settings.voice_commands_enabled);
    assert!(!settings.clipboard_mode);
    assert!(!settings.auto_check_for_updates);
    assert_eq!(settings.recording_overlay_position, "top-center");
    assert!(settings.diagnostics_enabled);
    assert!(settings.custom_vocabulary.is_empty());
}

#[test]
fn update_settings_persists_every_field() {
    let (_dir, db) = test_database();
    let settings = AppSettings {
        push_to_talk_key: "Ctrl+Alt+Space".to_string(),
        toggle_key: "Ctrl+Alt+T".to_string(),
        hotkey_mode: "toggle".to_string(),
        language: "es".to_string(),
        selected_model_id: "small".to_string(),
        show_recording_indicator: false,
        show_recording_overlay: false,
        play_audio_feedback: false,
        auto_start_on_boot: true,
        minimize_to_tray: false,
        post_processing_enabled: false,
        voice_commands_enabled: true,
        clipboard_mode: true,
        ..Default::default()
    };

    db.update_settings(&settings).unwrap();
    let stored = db.get_settings().unwrap();

    assert_eq!(stored.push_to_talk_key, "Ctrl+Alt+Space");
    assert_eq!(stored.toggle_key, "Ctrl+Alt+T");
    assert_eq!(stored.hotkey_mode, "toggle");
    assert_eq!(stored.language, "es");
    assert_eq!(stored.selected_model_id, "small");
    assert!(!stored.show_recording_indicator);
    assert!(!stored.show_recording_overlay);
    assert!(!stored.play_audio_feedback);
    assert!(stored.auto_start_on_boot);
    assert!(!stored.minimize_to_tray);
    assert!(!stored.post_processing_enabled);
    assert!(stored.voice_commands_enabled);
    assert!(stored.clipboard_mode);
    assert!(!stored.auto_check_for_updates);
    assert_eq!(stored.recording_overlay_position, "top-center");
    assert!(stored.diagnostics_enabled);
    assert!(stored.custom_vocabulary.is_empty());
}

#[test]
fn update_setting_rejects_unknown_keys() {
    let (_dir, db) = test_database();

    let result = db.update_setting("selected_model_id = 'small', language", "oops");

    assert!(result.is_err());
    let settings = db.get_settings().unwrap();
    assert_eq!(settings.selected_model_id, "parakeet-v3");
}

#[test]
fn app_state_lifecycle_persists_setup_progress() {
    let (_dir, db) = test_database();

    let state = db.get_app_state().unwrap();
    assert!(state.is_first_launch);
    assert!(!state.setup_complete);
    assert_eq!(state.current_setup_step, 0);
    assert!(state.selected_model_id.is_none());

    db.update_app_state(&AppState {
        is_first_launch: false,
        setup_complete: true,
        current_setup_step: 4,
        selected_model_id: Some("small".to_string()),
    })
    .unwrap();

    let stored = db.get_app_state().unwrap();
    assert!(!stored.is_first_launch);
    assert!(stored.setup_complete);
    assert_eq!(stored.current_setup_step, 4);
    assert_eq!(stored.selected_model_id, Some("small".to_string()));
}

#[test]
fn setup_helpers_keep_first_launch_in_sync() {
    let (_dir, db) = test_database();

    db.set_setup_complete(true).unwrap();
    let state = db.get_app_state().unwrap();
    assert!(state.setup_complete);
    assert!(!state.is_first_launch);

    db.set_setup_complete(false).unwrap();
    let state = db.get_app_state().unwrap();
    assert!(!state.setup_complete);
    assert!(state.is_first_launch);

    db.set_current_setup_step(3).unwrap();
    assert_eq!(db.get_app_state().unwrap().current_setup_step, 3);
}

#[test]
fn selected_model_updates_app_state_and_settings() {
    let (_dir, db) = test_database();

    db.set_selected_model(Some("small")).unwrap();

    assert_eq!(
        db.get_app_state().unwrap().selected_model_id,
        Some("small".to_string())
    );
    assert_eq!(db.get_settings().unwrap().selected_model_id, "small");

    db.set_selected_model(None).unwrap();
    assert!(db.get_app_state().unwrap().selected_model_id.is_none());
    assert_eq!(db.get_settings().unwrap().selected_model_id, "small");
}

#[test]
fn default_models_are_seeded_and_sorted_by_size() {
    let (_dir, db) = test_database();

    let models = db.get_models().unwrap();

    assert_eq!(models.len(), 11);
    assert_eq!(models.first().unwrap().id, "tinyasr");
    assert!(models
        .windows(2)
        .all(|pair| pair[0].size_bytes <= pair[1].size_bytes));
    for id in ["qwen3-asr-0.6b", "parakeet-ultra", "nemotron-streaming", "cohere-nano"] {
        assert!(models.iter().any(|model| model.id == id), "{id}");
    }
}

#[test]
fn model_download_state_round_trips() {
    let (_dir, db) = test_database();

    db.set_model_downloaded("tinyasr", true, Some("C:\\models\\base.bin"))
        .unwrap();
    let model = db.get_model("tinyasr").unwrap().unwrap();

    assert!(model.downloaded);
    assert_eq!(
        model.download_path,
        Some("C:\\models\\base.bin".to_string())
    );

    db.set_model_downloaded("tinyasr", false, None).unwrap();
    let model = db.get_model("tinyasr").unwrap().unwrap();
    assert!(!model.downloaded);
    assert!(model.download_path.is_none());
}

#[test]
fn new_settings_round_trip_and_start_off() {
    let (_dir, db) = test_database();
    let mut settings = db.get_settings().unwrap();
    assert!(!settings.code_dictation_enabled);
    assert!(!settings.live_typing_enabled);
    assert_eq!(settings.input_device_name, None);

    settings.code_dictation_enabled = true;
    settings.live_typing_enabled = true;
    settings.input_device_name = Some("USB Mic".to_string());
    db.update_settings(&settings).unwrap();

    let stored = db.get_settings().unwrap();
    assert!(stored.code_dictation_enabled);
    assert!(stored.live_typing_enabled);
    assert_eq!(stored.input_device_name.as_deref(), Some("USB Mic"));
}

#[test]
fn a_retired_cloud_model_is_replaced_on_start() {
    let dir = tempfile::tempdir().unwrap();
    {
        let db = Database::new(dir.path().to_path_buf()).unwrap();
        db.set_selected_model(Some("cloud:groq:distil-whisper-large-v3-en"))
            .unwrap();
    }
    let db = Database::new(dir.path().to_path_buf()).unwrap();
    let expected = "cloud:groq:whisper-large-v3-turbo";
    assert_eq!(db.get_settings().unwrap().selected_model_id, expected);
    assert_eq!(
        db.get_app_state().unwrap().selected_model_id.as_deref(),
        Some(expected)
    );
}

#[test]
fn factory_reset_keeps_models_and_license() {
    let (_dir, db) = test_database();
    let mut settings = db.get_settings().unwrap();
    settings.language = "bn".to_string();
    db.update_settings(&settings).unwrap();
    db.set_setup_complete(true).unwrap();
    db.add_transcription("hello", "base", "en", 1000).unwrap();
    db.set_model_downloaded("parakeet-v2", true, Some("/models/tiny"))
        .unwrap();
    let mut license = db.get_license().unwrap();
    license.status = "active".to_string();
    db.save_license(&license).unwrap();

    db.factory_reset().unwrap();

    assert_eq!(db.get_settings().unwrap().language, "en");
    assert!(!db.get_app_state().unwrap().setup_complete);
    assert!(db
        .get_transcription_history(None, 0, 10)
        .unwrap()
        .is_empty());
    assert!(db.get_model("parakeet-v2").unwrap().unwrap().downloaded);
    assert_eq!(db.get_license().unwrap().status, "active");
}

#[test]
fn a_retired_model_stays_only_for_those_who_use_it() {
    let dir = tempfile::tempdir().unwrap();
    {
        let db = Database::new(dir.path().to_path_buf()).unwrap();
        assert!(db.get_model("base").unwrap().is_none());
        // What version 1.0.1 left behind.
        let conn = rusqlite::Connection::open(dir.path().join("Whisprtypr.db")).unwrap();
        for (id, downloaded) in [("base", 1), ("small", 0), ("medium", 0)] {
            conn.execute(
                "INSERT INTO models (id, name, size, size_bytes, description, languages, downloaded)
                 VALUES (?1, ?1, '', 1, '', '[\"multilingual\"]', ?2)",
                rusqlite::params![id, downloaded],
            )
            .unwrap();
        }
        conn.execute("UPDATE settings SET selected_model_id = 'medium'", []).unwrap();
    }
    let db = Database::new(dir.path().to_path_buf()).unwrap();
    assert!(db.get_model("base").unwrap().is_some(), "downloaded");
    assert!(db.get_model("medium").unwrap().is_some(), "selected");
    assert!(db.get_model("small").unwrap().is_none(), "never used");
}
