use rusqlite::Result;
use rusqlite::{params, Connection};
use std::path::PathBuf;
use std::sync::Mutex;

pub struct Database {
    pub(crate) conn: Mutex<Connection>,
}

impl Database {
    pub fn new(app_data_dir: PathBuf) -> Result<Self> {
        std::fs::create_dir_all(&app_data_dir).ok();
        let db_path = app_data_dir.join("Whisprtypr.db");
        let conn = Connection::open(db_path)?;

        let db = Self {
            conn: Mutex::new(conn),
        };

        db.init_tables()?;
        db.init_default_data()?;

        Ok(db)
    }

    fn init_tables(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        // Settings table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS settings (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                push_to_talk_key TEXT NOT NULL DEFAULT 'Alt+Shift+S',
                toggle_key TEXT NOT NULL DEFAULT 'Alt+Shift+D',
                hotkey_mode TEXT NOT NULL DEFAULT 'push-to-talk',
                language TEXT NOT NULL DEFAULT 'en',
                selected_model_id TEXT NOT NULL DEFAULT 'parakeet-v3',
                show_recording_indicator INTEGER NOT NULL DEFAULT 1,
                show_recording_overlay INTEGER NOT NULL DEFAULT 1,
                play_audio_feedback INTEGER NOT NULL DEFAULT 1,
                auto_start_on_boot INTEGER NOT NULL DEFAULT 0,
                minimize_to_tray INTEGER NOT NULL DEFAULT 1,
                post_processing_enabled INTEGER NOT NULL DEFAULT 1,
                voice_commands_enabled INTEGER NOT NULL DEFAULT 0,
                clipboard_mode INTEGER NOT NULL DEFAULT 0,
                auto_check_for_updates INTEGER NOT NULL DEFAULT 0,
                diagnostics_enabled INTEGER NOT NULL DEFAULT 1,
                custom_vocabulary TEXT NOT NULL DEFAULT '[]',
                translation_enabled INTEGER NOT NULL DEFAULT 0,
                translation_hotkey TEXT NOT NULL DEFAULT 'Alt+Shift+T',
                translation_source_language TEXT NOT NULL DEFAULT 'en',
                translation_target_language TEXT NOT NULL DEFAULT 'es',
                translation_api_key TEXT,
                ai_formatting_enabled INTEGER NOT NULL DEFAULT 0,
                ai_formatting_provider_id TEXT NOT NULL DEFAULT 'openai',
                ai_formatting_style TEXT NOT NULL DEFAULT 'clean',
                ai_formatting_model TEXT NOT NULL DEFAULT 'gpt-4o-mini',
                grammar_check_enabled INTEGER NOT NULL DEFAULT 1,
                grammar_check_dialect TEXT NOT NULL DEFAULT 'american',
                code_dictation_enabled INTEGER NOT NULL DEFAULT 0,
                live_typing_enabled INTEGER NOT NULL DEFAULT 0,
                input_device_name TEXT,
                snippets TEXT NOT NULL DEFAULT '[]',
                app_styles TEXT NOT NULL DEFAULT '{}',
                spoken_punctuation_enabled INTEGER NOT NULL DEFAULT 0,
                remove_fillers_enabled INTEGER NOT NULL DEFAULT 1,
                live_preview_enabled INTEGER NOT NULL DEFAULT 0,
                translation_engine TEXT NOT NULL DEFAULT 'builtin',
                translation_live INTEGER NOT NULL DEFAULT 1,
                usage_stats TEXT NOT NULL DEFAULT 'ask',
                star_asked INTEGER NOT NULL DEFAULT 0,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;

        // Add post_processing_enabled column if it doesn't exist (migration for existing DBs)
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN post_processing_enabled INTEGER NOT NULL DEFAULT 1",
            [],
        );

        // Add clipboard_mode column if it doesn't exist (migration for existing DBs)
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN clipboard_mode INTEGER NOT NULL DEFAULT 0",
            [],
        );

        // Add voice_commands_enabled column if it doesn't exist. This is
        // deliberately off by default because these commands can mutate the
        // active application.
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN voice_commands_enabled INTEGER NOT NULL DEFAULT 0",
            [],
        );

        // Add show_recording_overlay column if it doesn't exist (migration for existing DBs)
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN show_recording_overlay INTEGER NOT NULL DEFAULT 1",
            [],
        );

        // Add recording_overlay_position column if it doesn't exist (migration for existing DBs)
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN recording_overlay_position TEXT NOT NULL DEFAULT 'top-center'",
            [],
        );

        // Add custom_vocabulary column if it doesn't exist (migration for existing DBs)
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN custom_vocabulary TEXT NOT NULL DEFAULT '[]'",
            [],
        );

        // Add auto_check_for_updates column if it doesn't exist (migration for existing DBs)
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN auto_check_for_updates INTEGER NOT NULL DEFAULT 0",
            [],
        );

        // Add diagnostics_enabled column if it doesn't exist (migration for existing DBs)
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN diagnostics_enabled INTEGER NOT NULL DEFAULT 1",
            [],
        );

        // Add translation settings columns if they don't exist (migration for existing DBs)
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN translation_enabled INTEGER NOT NULL DEFAULT 0",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN translation_hotkey TEXT NOT NULL DEFAULT 'Alt+Shift+T'",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN translation_source_language TEXT NOT NULL DEFAULT 'en'",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN translation_target_language TEXT NOT NULL DEFAULT 'es'",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN translation_api_key TEXT",
            [],
        );

        // Add AI formatting settings columns if they don't exist (migration for existing DBs)
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN ai_formatting_enabled INTEGER NOT NULL DEFAULT 0",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN ai_formatting_provider_id TEXT NOT NULL DEFAULT 'openai'",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN ai_formatting_style TEXT NOT NULL DEFAULT 'clean'",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN ai_formatting_model TEXT NOT NULL DEFAULT 'gpt-4o-mini'",
            [],
        );

        // Add grammar check settings columns if they don't exist (migration for existing DBs)
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN grammar_check_enabled INTEGER NOT NULL DEFAULT 1",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN grammar_check_dialect TEXT NOT NULL DEFAULT 'american'",
            [],
        );

        // Add code dictation and microphone columns if they don't exist (migration for existing DBs)
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN code_dictation_enabled INTEGER NOT NULL DEFAULT 0",
            [],
        );
        let _ = conn.execute("ALTER TABLE settings ADD COLUMN input_device_name TEXT", []);
        let _ = conn.execute(
            "ALTER TABLE settings ADD COLUMN live_typing_enabled INTEGER NOT NULL DEFAULT 0",
            [],
        );

        // Columns new in 1.3.0 (migration for existing DBs)
        for column in [
            "snippets TEXT NOT NULL DEFAULT '[]'",
            "app_styles TEXT NOT NULL DEFAULT '{}'",
            "spoken_punctuation_enabled INTEGER NOT NULL DEFAULT 0",
            "remove_fillers_enabled INTEGER NOT NULL DEFAULT 1",
            "live_preview_enabled INTEGER NOT NULL DEFAULT 0",
        ] {
            let _ = conn.execute(&format!("ALTER TABLE settings ADD COLUMN {column}"), []);
        }

        // Columns new in 1.4.0. Who translated online before goes on doing so until they choose.
        for column in [
            "translation_engine TEXT NOT NULL DEFAULT 'online'",
            "translation_live INTEGER NOT NULL DEFAULT 1",
            "usage_stats TEXT NOT NULL DEFAULT 'ask'",
            "star_asked INTEGER NOT NULL DEFAULT 0",
        ] {
            let _ = conn.execute(&format!("ALTER TABLE settings ADD COLUMN {column}"), []);
        }

        // Migration: Update default hotkeys if they are still the old ones
        // This ensures existing users get the new non-conflicting defaults
        let _ = conn.execute(
            "UPDATE settings SET push_to_talk_key = 'Alt+Shift+S' WHERE push_to_talk_key = 'Ctrl+Shift+R'",
            [],
        );
        let _ = conn.execute(
            "UPDATE settings SET toggle_key = 'Alt+Shift+D' WHERE toggle_key = 'Ctrl+Shift+T'",
            [],
        );

        // App state table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS app_state (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                is_first_launch INTEGER NOT NULL DEFAULT 1,
                setup_complete INTEGER NOT NULL DEFAULT 0,
                current_setup_step INTEGER NOT NULL DEFAULT 0,
                selected_model_id TEXT,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;

        // The random number of the usage numbers, and what was last sent.
        for column in ["usage_id TEXT", "usage_sent TEXT"] {
            let _ = conn.execute(&format!("ALTER TABLE app_state ADD COLUMN {column}"), []);
        }

        // Models table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS models (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                size TEXT NOT NULL,
                size_bytes INTEGER NOT NULL,
                description TEXT NOT NULL,
                languages TEXT NOT NULL,
                downloaded INTEGER NOT NULL DEFAULT 0,
                download_path TEXT,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;

        // Transcription history table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS transcription_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                text TEXT NOT NULL,
                model_id TEXT NOT NULL,
                language TEXT NOT NULL,
                duration_ms INTEGER NOT NULL,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;
        let _ = conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_transcription_history_created_at ON transcription_history(created_at DESC)",
            [],
        );

        // Meetings, and what was said in them
        conn.execute(
            "CREATE TABLE IF NOT EXISTS meetings (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL,
                started_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                duration_ms INTEGER NOT NULL DEFAULT 0,
                notes TEXT NOT NULL DEFAULT '',
                summary TEXT NOT NULL DEFAULT '',
                questions TEXT NOT NULL DEFAULT '[]'
            )",
            [],
        )?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS meeting_lines (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                meeting_id INTEGER NOT NULL,
                who TEXT NOT NULL,
                start_ms INTEGER NOT NULL,
                end_ms INTEGER NOT NULL,
                text TEXT NOT NULL
            )",
            [],
        )?;
        conn.execute("CREATE INDEX IF NOT EXISTS idx_meeting_lines ON meeting_lines(meeting_id, start_ms)", [])?;

        // License table
        conn.execute(
            "CREATE TABLE IF NOT EXISTS license (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                license_key TEXT,
                activation_id TEXT,
                status TEXT NOT NULL DEFAULT 'inactive',
                customer_email TEXT,
                customer_name TEXT,
                expires_at TEXT,
                is_activated INTEGER NOT NULL DEFAULT 0,
                last_validated_at TEXT,
                trial_started_at TEXT,
                trial_integrity_hash TEXT,
                trial_salt TEXT,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;

        // Migration: add trial_started_at column if it doesn't exist
        let _ = conn.execute("ALTER TABLE license ADD COLUMN trial_started_at TEXT", []);
        let _ = conn.execute(
            "ALTER TABLE license ADD COLUMN trial_integrity_hash TEXT",
            [],
        );
        let _ = conn.execute("ALTER TABLE license ADD COLUMN trial_salt TEXT", []);

        // Migration: add usage and validations columns if they don't exist
        let _ = conn.execute(
            "ALTER TABLE license ADD COLUMN usage INTEGER NOT NULL DEFAULT 0",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE license ADD COLUMN validations INTEGER NOT NULL DEFAULT 0",
            [],
        );
        // Cloud providers table (BYOK)
        conn.execute(
            "CREATE TABLE IF NOT EXISTS cloud_providers (
                id TEXT PRIMARY KEY,
                api_key TEXT NOT NULL DEFAULT '',
                base_url TEXT,
                custom_model TEXT,
                is_active INTEGER NOT NULL DEFAULT 0,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;

        // Migration: fix any existing cloud_providers table with incorrect schema
        // This handles cases where the table might have been created with wrong column names
        let _ = conn.execute(
            "CREATE TABLE IF NOT EXISTS cloud_providers_new (
                id TEXT PRIMARY KEY,
                api_key TEXT NOT NULL DEFAULT '',
                base_url TEXT,
                custom_model TEXT,
                is_active INTEGER NOT NULL DEFAULT 0,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        );

        // Try to migrate data from old table if it exists with different schema
        let _ = conn.execute(
            "INSERT OR REPLACE INTO cloud_providers_new (id, api_key, base_url, custom_model, is_active, created_at, updated_at)
             SELECT id, api_key, base_url, custom_model, is_active, created_at, updated_at FROM cloud_providers",
            [],
        );

        // Drop old table and rename new one
        let _ = conn.execute("DROP TABLE IF EXISTS cloud_providers", []);
        let _ = conn.execute(
            "ALTER TABLE cloud_providers_new RENAME TO cloud_providers",
            [],
        );

        // AI formatting providers table (BYOK for LLM formatting)
        conn.execute(
            "CREATE TABLE IF NOT EXISTS ai_formatting_providers (
                id TEXT PRIMARY KEY,
                api_key TEXT NOT NULL DEFAULT '',
                base_url TEXT,
                custom_model TEXT,
                is_active INTEGER NOT NULL DEFAULT 0,
                created_at TEXT DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;

        Ok(())
    }

    /// Back to a fresh install: settings, setup, history and provider keys.
    /// Downloaded models and the licence stay.
    pub fn factory_reset(&self) -> Result<()> {
        // Kept until the usage numbers sent under it are deleted; see usage.rs.
        let (usage_id, _) = self.get_usage_state()?;
        {
            let mut conn = self.conn.lock().unwrap();
            let tx = conn.transaction()?;
            for table in [
                "settings",
                "app_state",
                "transcription_history",
                "meetings",
                "meeting_lines",
                "cloud_providers",
                "ai_formatting_providers",
            ] {
                tx.execute(&format!("DELETE FROM {table}"), [])?;
            }
            tx.commit()?;
        }
        self.init_default_data()?;
        self.set_usage_state(usage_id.as_deref(), None)
    }

    fn init_default_data(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        // Insert default settings if not exists
        conn.execute("INSERT OR IGNORE INTO settings (id) VALUES (1)", [])?;

        // Insert default app state if not exists
        conn.execute("INSERT OR IGNORE INTO app_state (id) VALUES (1)", [])?;

        // Insert default license record if not exists
        conn.execute("INSERT OR IGNORE INTO license (id) VALUES (1)", [])?;

        // Cloud models their provider has switched off or renamed.
        const RENAMED_CLOUD_MODELS: &[(&str, &str)] = &[
            (
                "cloud:groq:distil-whisper-large-v3-en",
                "cloud:groq:whisper-large-v3-turbo",
            ),
            // Switched off by OpenAI on 26 February 2027.
            ("cloud:openai:whisper-1", "cloud:openai:gpt-transcribe"),
            (
                "cloud:mistral:voxtral-mini",
                "cloud:mistral:voxtral-mini-latest",
            ),
        ];
        for (old, new) in RENAMED_CLOUD_MODELS {
            for table in ["settings", "app_state"] {
                conn.execute(
                    &format!(
                        "UPDATE {table} SET selected_model_id = ?2 WHERE selected_model_id = ?1"
                    ),
                    params![old, new],
                )?;
            }
        }

        const REMOVED_MODEL_IDS: &[&str] = &[
            "distil-medium.en",
            "distil-large-v2",
            "distil-large-v3",
            "canary",
            "canary-nvidia",
            "nvidia-canary",
            "nvidia-canary-1b",
            "nvidia-canary-qwen-2.5b",
        ];

        for model_id in REMOVED_MODEL_IDS {
            conn.execute("DELETE FROM models WHERE id = ?1", params![model_id])?;
        }

        // Slower or less accurate than TinyASR and Parakeet (measured with `live-models.yml`).
        // They still work for everyone who has them.
        const RETIRED_MODEL_IDS: &[&str] = &[
            "tiny",
            "base",
            "small",
            "medium",
            "tiny.en",
            "base.en",
            "small.en",
            "medium.en",
            "distil-small.en",
        ];
        for model_id in RETIRED_MODEL_IDS {
            conn.execute(
                "DELETE FROM models WHERE id = ?1 AND downloaded = 0
                    AND NOT EXISTS (SELECT 1 FROM settings WHERE selected_model_id = ?1)
                    AND NOT EXISTS (SELECT 1 FROM app_state WHERE selected_model_id = ?1)",
                params![model_id],
            )?;
        }

        let models: Vec<(&str, &str, &str, i64, &str, &str)> = vec![
            (
                "large-v3",
                "Whisper Large v3",
                "2.9 GB",
                2969_i64 * 1024 * 1024,
                "A little more accurate than Turbo, in 99 languages. Made for Macs with Apple Silicon and very slow elsewhere.",
                "[\"multilingual\"]",
            ),
            (
                "large-v3-turbo",
                "Whisper Large v3 Turbo",
                "1.6 GB",
                1600_i64 * 1024 * 1024,
                "For languages the other models do not know. Made for Macs with Apple Silicon; elsewhere, 10 seconds of speech can take almost a minute.",
                "[\"multilingual\"]",
            ),
            (
                "parakeet-v3",
                "Parakeet v3",
                "670 MB",
                670_i64 * 1024 * 1024,
                "The best choice for English and 24 European languages: accurate and very fast on any computer.",
                "[\"bg\", \"hr\", \"cs\", \"da\", \"nl\", \"en\", \"et\", \"fi\", \"fr\", \"de\", \"el\", \"hu\", \"it\", \"lv\", \"lt\", \"mt\", \"pl\", \"pt\", \"ro\", \"sk\", \"sl\", \"es\", \"sv\", \"ru\", \"uk\"]",
            ),
            (
                "parakeet-v2",
                "Parakeet v2",
                "661 MB",
                661_i64 * 1024 * 1024,
                "English only. Fast and accurate.",
                "[\"en\"]",
            ),
            (
                "qwen3-asr-0.6b",
                "Qwen3-ASR 0.6B",
                "1.9 GB",
                1880_i64 * 1024 * 1024,
                "Accurate in 30 languages, including Chinese, Japanese, Korean, Hindi and Arabic. Needs a fast computer with 5 GB of free memory.",
                "[\"zh\", \"en\", \"yue\", \"ar\", \"de\", \"fr\", \"es\", \"pt\", \"id\", \"it\", \"ko\", \"ru\", \"th\", \"vi\", \"ja\", \"tr\", \"hi\", \"ms\", \"nl\", \"sv\", \"da\", \"fi\", \"pl\", \"cs\", \"fil\", \"fa\", \"el\", \"hu\", \"mk\", \"ro\"]",
            ),
            (
                "qwen3-asr-1.7b",
                "Qwen3-ASR 1.7B",
                "4.7 GB",
                4481_i64 * 1024 * 1024,
                "The most accurate model here, in 30 languages. Needs a powerful computer with 10 GB of free memory.",
                "[\"zh\", \"en\", \"yue\", \"ar\", \"de\", \"fr\", \"es\", \"pt\", \"id\", \"it\", \"ko\", \"ru\", \"th\", \"vi\", \"ja\", \"tr\", \"hi\", \"ms\", \"nl\", \"sv\", \"da\", \"fi\", \"pl\", \"cs\", \"fil\", \"fa\", \"el\", \"hu\", \"mk\", \"ro\"]",
            ),
            (
                "cohere-transcribe",
                "Cohere Transcribe",
                "2.8 GB",
                2756_i64 * 1024 * 1024,
                "Accurate in 14 languages, including Arabic, Chinese, Japanese and Korean. Faster than Qwen3. Needs 4 GB of free memory.",
                "[\"en\", \"de\", \"fr\", \"it\", \"es\", \"pt\", \"el\", \"nl\", \"pl\", \"ar\", \"vi\", \"zh\", \"ja\", \"ko\"]",
            ),
            (
                "parakeet-ultra",
                "Parakeet Ultra",
                "800 MB",
                763_i64 * 1024 * 1024,
                "Parakeet v3, trained further by Moondream to hear better in noise. English and 24 European languages, very fast on any computer.",
                "[\"bg\", \"hr\", \"cs\", \"da\", \"nl\", \"en\", \"et\", \"fi\", \"fr\", \"de\", \"el\", \"hu\", \"it\", \"lv\", \"lt\", \"mt\", \"pl\", \"pt\", \"ro\", \"sk\", \"sl\", \"es\", \"sv\", \"ru\", \"uk\"]",
            ),
            (
                "nemotron-streaming",
                "Nemotron 3.5",
                "680 MB",
                651_i64 * 1024 * 1024,
                "By NVIDIA, for 32 languages including Hindi, Arabic, Chinese, Japanese and Korean. A good choice for typing while you speak.",
                "[\"en\", \"es\", \"fr\", \"de\", \"it\", \"pt\", \"nl\", \"ru\", \"uk\", \"pl\", \"cs\", \"sk\", \"sl\", \"hr\", \"bg\", \"ro\", \"hu\", \"el\", \"sv\", \"da\", \"fi\", \"no\", \"et\", \"lv\", \"lt\", \"tr\", \"ar\", \"hi\", \"ja\", \"ko\", \"vi\", \"zh\"]",
            ),
            (
                "cohere-nano",
                "Cohere 2 Nano",
                "515 MB",
                491_i64 * 1024 * 1024,
                "Small, accurate and the quickest of the larger models. 14 languages, including Arabic, Chinese, Japanese and Korean.",
                "[\"en\", \"de\", \"fr\", \"it\", \"es\", \"pt\", \"el\", \"nl\", \"pl\", \"ar\", \"vi\", \"zh\", \"ja\", \"ko\"]",
            ),
            (
                "tinyasr",
                "TinyASR",
                "35 MB per language",
                35_i64 * 1024 * 1024,
                "Telegram's small, very fast model for 75 languages, and the best choice for Bangla. One small download per language.",
                "[\"en\", \"ru\", \"uk\", \"es\", \"it\", \"pt\", \"fr\", \"de\", \"bn\", \"hi\", \"mr\", \"ur\", \"ar\", \"zh\", \"yue\", \"ja\", \"ko\", \"vi\", \"id\", \"ms\", \"th\", \"lo\", \"km\", \"my\", \"tr\", \"az\", \"fa\", \"he\", \"ku\", \"ckb\", \"gu\", \"pa\", \"si\", \"or\", \"as\", \"ta\", \"te\", \"kn\", \"ml\", \"pl\", \"cs\", \"sk\", \"nl\", \"sv\", \"no\", \"nn\", \"da\", \"is\", \"af\", \"ro\", \"sq\", \"hu\", \"fi\", \"et\", \"lt\", \"lv\", \"bg\", \"sr\", \"hr\", \"bs\", \"sl\", \"mk\", \"el\", \"be\", \"ka\", \"hy\", \"kk\", \"ky\", \"uz\", \"tk\", \"tg\", \"tt\", \"ba\", \"mn\", \"am\"]",
            ),
        ];

        for (id, name, size, size_bytes, description, languages) in models {
            conn.execute(
                "INSERT INTO models (id, name, size, size_bytes, description, languages)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(id) DO UPDATE SET
                    name = excluded.name,
                    size = excluded.size,
                    size_bytes = excluded.size_bytes,
                    description = excluded.description,
                    languages = excluded.languages",
                params![id, name, size, size_bytes, description, languages],
            )?;
        }

        Ok(())
    }
}
