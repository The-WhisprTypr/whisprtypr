#![recursion_limit = "512"]

pub mod active_app;
pub mod ai_formatting;
pub mod audio;
pub mod cloud_transcription;
pub mod commands;
pub mod database;
pub mod downloader;
pub mod error_reporting;
pub mod grammar;
pub mod license;
pub mod live;
pub mod meeting;
pub mod post_process;
pub mod providers;
pub mod security;
mod text_inject;
pub mod transcription;
mod language_model;
mod translation;
mod usage;
pub mod utils;

pub use commands::*;
pub use grammar::{GrammarDialect, GrammarError, GrammarSuggestion, SuggestionAction};
pub use utils::*;

use audio::AudioRecorder;
use database::Database;
use downloader::ModelDownloader;
use error_reporting::ErrorReporter;
use license::{LicenseError, LicenseManager};
use log::{debug, info, warn};
use std::collections::HashMap;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Emitter, Manager, WindowEvent,
};
use transcription::Transcriber;

// Application version from Cargo.toml
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const APP_NAME: &str = "Whisprtypr";
const SENTRY_DSN: Option<&str> = option_env!("SENTRY_DSN");
const APP_ICON_BYTES: &[u8] = include_bytes!("../icons/icon.png");
// Rate limiter for preventing abuse
pub struct RateLimiter {
    requests: Mutex<HashMap<String, Vec<Instant>>>,
    max_requests: usize,
    window: Duration,
}

impl RateLimiter {
    pub fn new(max_requests: usize, window_secs: u64) -> Self {
        Self {
            requests: Mutex::new(HashMap::new()),
            max_requests,
            window: Duration::from_secs(window_secs),
        }
    }

    pub fn check(&self, key: &str) -> bool {
        let mut requests = self.requests.lock().unwrap();
        let now = Instant::now();

        let timestamps = requests.entry(key.to_string()).or_default();

        // Remove old timestamps outside the window
        timestamps.retain(|&t| now.duration_since(t) < self.window);

        if timestamps.len() >= self.max_requests {
            warn!("Rate limit exceeded for action: {}", key);
            false
        } else {
            timestamps.push(now);
            true
        }
    }
}

pub struct RateLimiterState(pub Arc<RateLimiter>);

// State wrappers
pub struct DbState(pub Arc<Database>);
pub struct RecorderState(pub Arc<Mutex<Option<AudioRecorder>>>);
pub struct TranscriberState(pub Arc<Mutex<Option<Transcriber>>>);
pub struct DownloaderState(pub Arc<ModelDownloader>);
pub struct LicenseManagerState(pub Arc<LicenseManager>);
pub struct TextInjectorState(pub Arc<Mutex<text_inject::TextInjector>>);
// Rate limiter: 100 requests per minute per action
pub struct RecordingRateLimiter(pub Arc<RateLimiter>);
pub struct TranscriptionRateLimiter(pub Arc<RateLimiter>);
/// Set to stop the running file or batch transcription.
pub struct TranscriptionCancelState(pub Arc<AtomicBool>);
/// Dropping the guard shuts Sentry down, so Tauri keeps it until the app exits.
struct SentryGuard(#[allow(dead_code)] sentry::ClientInitGuard);
pub struct TextInjectionRateLimiter(pub Arc<RateLimiter>);

// Error type for commands
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Recording error: {0}")]
    Recording(String),
    #[error("Transcription error: {0}")]
    Transcription(String),
    #[error("Download error: {0}")]
    Download(String),
    #[error("Text injection error: {0}")]
    TextInjection(String),
    /// Shown as it is, like `Plan`.
    #[error("{0}")]
    License(#[from] LicenseError),
    #[error("Post-processing error: {0}")]
    PostProcessing(String),
    #[error("Hotkey error: {0}")]
    Hotkey(String),
    #[error("Grammar error: {0}")]
    Grammar(String),
    /// Something the free plan does not include. The text is shown as it is.
    #[error("{0}")]
    Plan(String),
}

impl serde::Serialize for CommandError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

type CommandResult<T> = Result<T, CommandError>;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize logger
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp_millis()
        .init();

    info!("Starting {} v{}", APP_NAME, APP_VERSION);

    tauri::Builder::default()
        // Must come first: a second start only brings the running app to the front. Two copies
        // would fight over the hotkeys and the database.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main_window(app);
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimized"]),
        ))
        .setup(|app| {
            info!("Initializing application...");

            // Initialize database
            let app_data_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to get app data directory");

            info!("App data directory: {:?}", app_data_dir);

            // Initialize error reporter early for crash handling
            let error_log_dir = app_data_dir.join("logs");
            ErrorReporter::init(error_log_dir);

            let db = Database::new(app_data_dir.clone()).expect("Failed to initialize database");
            let diagnostics_enabled = db
                .get_settings()
                .map(|s| s.diagnostics_enabled)
                .unwrap_or(false);
            let db = Arc::new(db);
            app.manage(DbState(db.clone()));

            // Initialize Sentry if diagnostics are enabled
            if let Some(dsn) = SENTRY_DSN {
                if diagnostics_enabled {
                    let guard = sentry::init((
                        dsn,
                        sentry::ClientOptions {
                            release: Some(APP_VERSION.into()),
                            environment: Some(if cfg!(debug_assertions) {
                                std::borrow::Cow::Borrowed("dev")
                            } else {
                                std::borrow::Cow::Borrowed("production")
                            }),
                            ..Default::default()
                        },
                    ));
                    info!("Sentry initialized");
                    app.manage(SentryGuard(guard));
                }
            }

            // Initialize recorder state
            app.manage(RecorderState(Arc::new(Mutex::new(None))));

            // Initialize transcriber state
            app.manage(TranscriberState(Arc::new(Mutex::new(None))));

            // Initialize downloader
            let models_dir = app_data_dir.join("models");
            app.manage(DownloaderState(Arc::new(ModelDownloader::new(models_dir))));

            // Initialize license manager
            let license_manager = Arc::new(LicenseManager::new());
            app.manage(LicenseManagerState(license_manager.clone()));
            tauri::async_runtime::spawn(usage::Usage::new().run(db.clone(), license_manager.clone()));
            tauri::async_runtime::spawn(async move {
                loop {
                    license_manager.renew(&db).await;
                    tokio::time::sleep(Duration::from_secs(60 * 60)).await;
                }
            });

            // Initialize text injector (reused for better performance)
            app.manage(TextInjectorState(Arc::new(Mutex::new(
                text_inject::TextInjector::new(),
            ))));

            // Initialize rate limiters (100 requests per 60 seconds)
            app.manage(RecordingRateLimiter(Arc::new(RateLimiter::new(100, 60))));
            app.manage(commands::LiveDictationState::default());
            app.manage(meeting::MeetingState::default());
            app.manage(ai_formatting::local::LocalEditorState::default());
            let translator = translation::local::LocalTranslatorState::default();
            tauri::async_runtime::spawn(translation::local::free_when_idle(translator.0.clone()));
            app.manage(translator);
            app.manage(TranscriptionCancelState(Arc::new(AtomicBool::new(false))));
            app.manage(TranscriptionRateLimiter(Arc::new(RateLimiter::new(50, 60))));
            app.manage(TextInjectionRateLimiter(Arc::new(RateLimiter::new(100, 60))));

            setup_window_icons(app)?;

            // Setup system tray
            setup_tray(app)?;

            // Handle startup args (e.g. --minimized from autostart). When the
            // app is launched via autostart we hide the main window so it
            // sits in the tray until the user opens it. This only applies
            // when autostart is actually enabled — toggling it off in
            // settings does not remove an existing launch argument, but the
            // window visibility is driven by the stored setting at runtime.
            let args: Vec<String> = std::env::args().collect();
            let is_minimized = args.contains(&"--minimized".to_string());
            if let Some(main_window) = app.get_webview_window("main") {
                if is_minimized {
                    let _ = main_window.hide();
                } else {
                    let _ = main_window.show();
                    let _ = main_window.unminimize();
                    let _ = main_window.set_focus();
                }
            }

            if let Some(overlay_window) = app.get_webview_window("recording-overlay") {
                let _ = overlay_window.hide();
            }

            info!("Application initialized successfully");

            // Note: Hotkey is registered from the frontend via register_hotkey command
            // This allows the frontend to control which hotkey is used based on settings

            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    // Respect the user's "Minimize to tray" setting. When
                    // disabled, closing the window should exit the app
                    // entirely instead of hiding it in the tray.
                    let minimize_to_tray = {
                        let app_handle = window.app_handle();
                        match app_handle.try_state::<DbState>() {
                            Some(db_state) => {
                                match db_state.0.get_settings() {
                                    Ok(settings) => settings.minimize_to_tray,
                                    Err(err) => {
                                        warn!(
                                            "Failed to read settings for close behavior: {}",
                                            err
                                        );
                                        // Default to hiding on error to avoid accidental exits
                                        true
                                    }
                                }
                            }
                            None => {
                                warn!("DbState not available; defaulting to minimize-to-tray");
                                true
                            }
                        }
                    };

                    if minimize_to_tray {
                        debug!("Window close requested, hiding to tray");
                        let _ = window.hide();
                        api.prevent_close();
                    } else {
                        debug!("Window close requested and minimize-to-tray disabled; exiting app");
                        window.app_handle().exit(0);
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            // Settings
            get_settings,
            update_settings,
            update_setting,
            // App state
            get_app_state,
            update_app_state,
            set_setup_complete,
            set_current_setup_step,
            factory_reset,
            // Models
            get_models,
            get_model,
            set_model_downloaded,
            set_selected_model,
            // Cloud providers (BYOK)
            get_cloud_providers,
            save_cloud_provider,
            delete_cloud_provider,
            test_cloud_connection,
            // AI Formatting providers (BYOK)
            get_ai_formatting_providers,
            save_ai_formatting_provider,
            delete_ai_formatting_provider,
            test_ai_formatting_connection,
            format_text_with_ai,
            // Recording
            get_audio_input_devices,
            get_audio_output_devices,
            set_audio_input_device,
            set_audio_capture_config,
            start_recording,
            test_microphone,
            stop_recording,
            save_temp_audio,
            cancel_recording,
            is_recording,
            // Recording overlay
            show_recording_overlay,
            hide_recording_overlay,
            // Transcription
            load_model,
            unload_model,
            get_loaded_model,
            transcribe_audio,
            record_and_transcribe,
            start_live_dictation,
            start_live_preview,
            finish_live_dictation,
            record_and_translate,
            translate_text,
            transcribe_file,
            transcribe_files_batch,
            cancel_transcription,
            // Download
            download_model,
            cancel_model_download,
            delete_model,
            is_model_downloaded,
            get_downloaded_models,
            get_model_path,
            // Text injection
            inject_text,
            execute_keyboard_shortcut,
            // Post-processing
            post_process_text,
            extract_voice_commands,
            split_snippets,
            style_for_active_app,
            // Grammar checking
            check_grammar,
            fix_grammar,
            // Transcription history
            add_transcription,
            get_transcription_history,
            get_transcription_history_count,
            clear_transcription_history,
            delete_transcription,
            // License
            get_license,
            activate_license,
            check_license,
            deactivate_license,
            copy_license_key,
            start_trial,
            can_use_app,
            // Utility
            get_app_data_dir,
            get_models_dir,
            // Hotkeys
            register_hotkey,
            validate_hotkey,
            unregister_hotkeys,
            // App info
            get_app_version,
            get_app_name,
            // Error reporting
            report_error,
            test_sentry,
            get_error_reports,
            get_error_stats,
            export_error_reports,
            save_export_file,
            clear_error_reports,
            load_error_reports,
            // Meetings
            start_meeting,
            stop_meeting,
            get_running_meeting,
            get_meetings,
            get_meeting,
            update_meeting,
            delete_meeting,
            ask_meeting,
            summarize_meeting,
            // Usage numbers and feedback
            preview_usage_stats,
            send_feedback,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn app_icon() -> tauri::Result<Image<'static>> {
    Image::from_bytes(APP_ICON_BYTES)
}

fn setup_window_icons(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let icon = app_icon()?;

    if let Some(window) = app.get_webview_window("main") {
        window.set_icon(icon.clone())?;
    }

    if let Some(window) = app.get_webview_window("recording-overlay") {
        window.set_icon(icon)?;
    }

    Ok(())
}

fn setup_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // Create tray menu items
    let title_item = MenuItem::with_id(app, "title", "Whisprtypr", false, None::<&str>)?;
    let show_item = MenuItem::with_id(app, "show", "Open Whisprtypr", true, None::<&str>)?;
    let start_recording_item = MenuItem::with_id(
        app,
        "start_recording",
        "Start Recording",
        true,
        None::<&str>,
    )?;
    let stop_recording_item =
        MenuItem::with_id(app, "stop_recording", "Stop Recording", true, None::<&str>)?;
    let transcribe_file_item =
        MenuItem::with_id(app, "transcribe", "Transcribe File...", true, None::<&str>)?;
    let history_item = MenuItem::with_id(app, "history", "History", true, None::<&str>)?;
    let models_item = MenuItem::with_id(app, "models", "Models", true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "settings", "Settings", true, None::<&str>)?;
    let help_item = MenuItem::with_id(app, "help", "Help & Support", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let separator_2 = PredefinedMenuItem::separator(app)?;
    let separator_3 = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

    // Build menu
    let menu = Menu::with_items(
        app,
        &[
            &title_item,
            &separator,
            &show_item,
            &transcribe_file_item,
            &start_recording_item,
            &stop_recording_item,
            &separator_2,
            &history_item,
            &models_item,
            &settings_item,
            &help_item,
            &separator_3,
            &quit_item,
        ],
    )?;

    let icon = app_icon()?;

    // Build tray icon
    let _tray = TrayIconBuilder::new()
        .icon(icon)
        .menu(&menu)
        .tooltip("Whisprtypr - Voice to Text")
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => {
                show_main_window(app);
                let _ = app.emit("tray-navigate", "main");
            }
            "start_recording" => {
                let _ = app.emit("tray-start-recording", ());
            }
            "stop_recording" => {
                let _ = app.emit("tray-stop-recording", ());
            }
            "transcribe" => {
                show_main_window(app);
                let _ = app.emit("tray-navigate", "transcribe");
            }
            "history" => {
                show_main_window(app);
                let _ = app.emit("tray-navigate", "history");
            }
            "models" => {
                show_main_window(app);
                let _ = app.emit("tray-navigate", "models");
            }
            "settings" => {
                show_main_window(app);
                let _ = app.emit("tray-navigate", "settings");
            }
            "help" => {
                show_main_window(app);
                let _ = app.emit("tray-navigate", "help");
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                show_main_window(&app);
                let _ = app.emit("tray-navigate", "main");
            }
        })
        .build(app)?;

    Ok(())
}

fn show_main_window(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// The model that dictates without a licence, for ever and without a limit.
pub const FREE_MODEL_ID: &str = "tinyasr";

/// Whether this device has Pro right now, from what is stored on it. Never goes online.
pub fn has_pro(db: &Database, license_manager: &LicenseManager) -> bool {
    license_manager.access(db).is_pro()
}

/// Gate for dictation: the free model is open to everyone, the others need Pro.
async fn ensure_model_access(
    db: &Database,
    license_manager: &LicenseManager,
    model_id: &str,
) -> CommandResult<()> {
    if model_id == FREE_MODEL_ID {
        return Ok(());
    }
    ensure_app_access_verified(db, license_manager)
        .await
        .map_err(|e| match e {
            CommandError::Plan(_) => CommandError::Plan(
                "This model is part of Pro. Choose TinyASR under Models to keep dictating for free."
                    .to_string(),
            ),
            other => other,
        })
}

/// Gate for everything that is part of Pro: a licence or a running trial.
///
/// Runs several times per dictation, so it only goes online when nothing stored on this device
/// answers the question. The stored licence is renewed in the background.
async fn ensure_app_access_verified(
    db: &Database,
    license_manager: &LicenseManager,
) -> CommandResult<()> {
    if has_pro(db, license_manager) {
        return Ok(());
    }
    match license_manager.ensure(db).await {
        Ok(_) => Ok(()),
        Err(LicenseError::NotActivated) => Err(CommandError::Plan(
            "This is part of Pro. You can get it under Settings, License.".to_string(),
        )),
        // Somebody who paid should read why it does not work, not that they should buy it.
        Err(LicenseError::NoAnswer) => Err(CommandError::Plan(
            "Your license has not been checked for 30 days. Connect to the internet once to go on with Pro.".to_string(),
        )),
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod audio_ingestion_tests {
    use super::*;

    #[test]
    fn append_audio_samples_rejects_over_limit() {
        let mut target = vec![0.0, 0.1];
        let source = vec![0.2, 0.3];

        let result = append_audio_samples_with_limit(&mut target, &source, 3);

        assert!(result.is_err());
        assert_eq!(target, vec![0.0, 0.1]);
    }

    #[test]
    fn interleaved_to_mono_averages_channels() {
        let mono = interleaved_to_mono(&[1.0, -1.0, 0.5, 0.25], 2);

        assert_eq!(mono, vec![0.0, 0.375]);
    }
}

#[cfg(test)]
mod text_injection_tests {
    use super::*;

    #[test]
    fn sanitize_text_removes_unwanted_control_characters() {
        // Keeps \n, \r, \t but trims bad null bytes \0 etc
        let dirty = "Hello\nWorld\t\r\0\x07";
        let clean = sanitize_text(dirty, 100).unwrap();
        assert_eq!(clean, "Hello\nWorld\t\r");
    }

    #[test]
    fn sanitize_text_respects_byte_limits() {
        let text = "Exactly ten!";
        // 12 bytes
        assert!(sanitize_text(text, 12).is_ok());
        assert!(sanitize_text(text, 10).is_err()); // Exceeds limit
    }
}

#[cfg(test)]
mod model_compatibility_tests {
    use super::*;

    #[test]
    fn is_valid_language_code_checks() {
        assert!(is_valid_language_code("auto"));
        assert!(is_valid_language_code("en"));
        assert!(is_valid_language_code("spa"));
        assert!(!is_valid_language_code("e")); // Too short
        assert!(!is_valid_language_code("EN")); // Must be lowercase
        assert!(!is_valid_language_code("english")); // Too long
    }

    #[test]
    fn expected_models_lock_onto_specific_languages() {
        // English-only models
        assert!(is_model_language_supported("tiny.en", "en"));
        assert!(!is_model_language_supported("tiny.en", "es"));
        assert!(!is_model_language_supported("tiny.en", "auto"));

        // Parakeet allows specific langs
        assert!(is_model_language_supported("parakeet-v3", "auto"));
        assert!(is_model_language_supported("parakeet-v3", "fr"));
        assert!(!is_model_language_supported("parakeet-v3", "invalid"));

        // Multilingual whisper allows standard codes or auto
        assert!(is_model_language_supported("large-v3", "auto"));
        assert!(is_model_language_supported("large-v3", "de"));
    }
}

#[cfg(test)]
mod free_plan_tests {
    use super::*;

    #[tokio::test]
    async fn without_a_licence_only_the_free_model_dictates() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::new(dir.path().to_path_buf()).unwrap();
        let manager = LicenseManager::with_server("http://127.0.0.1:9");
        if manager.current().is_some() {
            return; // Another test holds a licence on this machine right now.
        }

        assert!(!has_pro(&db, &manager));
        assert!(ensure_model_access(&db, &manager, FREE_MODEL_ID).await.is_ok());
        for model in ["parakeet-v3", "large-v3", "cloud:groq:whisper-large-v3"] {
            let error = ensure_model_access(&db, &manager, model).await.unwrap_err();
            assert!(error.to_string().contains("TinyASR"), "{error}");
        }
        let error = ensure_app_access_verified(&db, &manager).await.unwrap_err();
        assert!(matches!(error, CommandError::Plan(_)));
    }
}
