//! Anonymous numbers about how the app is used, sent once a day to whisprtypr.app, and only
//! after the user said yes. Also feedback, which is sent when somebody presses "Send".
//!
//! Never sent: sound, dictated text, names of files or applications, keys, e-mail addresses,
//! the computer's name.

use crate::database::{AppSettings, Database};
use crate::license::{Access, LicenseManager};
use log::{debug, warn};
use reqwest::Client;
use serde::Serialize;
use std::sync::Arc;
use std::time::Duration;

const SERVER: &str = "https://www.whisprtypr.app/api/app";

/// Development builds can talk to a website on the same computer, and otherwise to nobody.
fn server() -> String {
    if cfg!(debug_assertions) {
        return std::env::var("WHISPRTYPR_APP_API").unwrap_or_else(|_| "http://127.0.0.1:9".to_string());
    }
    SERVER.to_string()
}
const LOOK_EVERY: Duration = Duration::from_secs(10 * 60);

/// Everything that is sent. Settings show exactly this.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Ping {
    /// Random, made when the user said yes. It says nothing about the person or the computer.
    pub id: String,
    pub version: &'static str,
    pub os: &'static str,
    pub plan: &'static str,
    /// Whether anything was dictated today, not how much or what.
    pub used: bool,
    /// Whether anything was ever dictated.
    pub activated: bool,
    pub model: String,
    pub features: Vec<&'static str>,
}

fn features(settings: &AppSettings) -> Vec<&'static str> {
    [
        (settings.live_typing_enabled, "live_typing"),
        (settings.live_preview_enabled, "preview"),
        (settings.clipboard_mode, "clipboard"),
        (settings.translation_enabled, "translation"),
        (settings.translation_enabled && settings.translation_engine == "builtin", "translation_offline"),
        (settings.ai_formatting_enabled, "ai_cleanup"),
        (settings.voice_commands_enabled, "voice_commands"),
        (!settings.snippets.is_empty(), "snippets"),
        (settings.hotkey_mode == "toggle", "toggle_key"),
    ]
    .into_iter()
    .filter_map(|(on, name)| on.then_some(name))
    .collect()
}

pub fn ping(db: &Database, access: Access, id: String) -> Result<Ping, String> {
    let settings = db.get_settings().map_err(|e| e.to_string())?;
    let (used, activated) = db.dictated().map_err(|e| e.to_string())?;
    Ok(Ping {
        id,
        version: crate::APP_VERSION,
        os: std::env::consts::OS,
        plan: match access {
            Access::Licensed => "pro",
            Access::Trial(_) => "trial",
            Access::TrialOver | Access::Free => "free",
        },
        used,
        activated,
        features: features(&settings),
        model: settings.selected_model_id,
    })
}

pub struct Usage {
    client: Client,
    server: String,
}

impl Usage {
    pub fn new() -> Self {
        Self::with_server(&server())
    }

    fn with_server(server: &str) -> Self {
        Self {
            client: Client::builder().timeout(Duration::from_secs(15)).build().unwrap_or_default(),
            server: server.to_string(),
        }
    }

    async fn post(&self, path: &str, body: &impl Serialize) -> Result<(), String> {
        let response = self
            .client
            .post(format!("{}/{path}", self.server))
            .json(body)
            .send()
            .await
            .map_err(|e| e.without_url().to_string())?;
        if response.status().is_success() {
            Ok(())
        } else {
            Err(format!("The server answered {}", response.status()))
        }
    }

    /// Runs as long as the app does.
    pub async fn run(self, db: Arc<Database>, license_manager: Arc<LicenseManager>) {
        loop {
            if let Err(e) = self.look(&db, &license_manager).await {
                debug!("Usage numbers: {e}");
            }
            tokio::time::sleep(LOOK_EVERY).await;
        }
    }

    /// At most two messages a day: one that the app runs, one when something is dictated.
    async fn look(&self, db: &Database, license_manager: &LicenseManager) -> Result<(), String> {
        let text = |e: rusqlite::Error| e.to_string();
        let allowed = db.get_settings().map_err(text)?.usage_stats == "on";
        let (id, sent) = db.get_usage_state().map_err(text)?;
        if !allowed {
            // They said no, or reset the app: what was sent under this number goes too.
            if let Some(id) = id {
                self.post("forget", &serde_json::json!({ "id": id })).await?;
                db.set_usage_state(None, None).map_err(text)?;
            }
            return Ok(());
        }
        let id = match id {
            Some(id) => id,
            None => {
                let id = uuid::Uuid::new_v4().to_string();
                db.set_usage_state(Some(&id), None).map_err(text)?;
                id
            }
        };
        let ping = ping(db, license_manager.access(db), id.clone())?;
        let now = format!("{} {}", chrono::Utc::now().format("%Y-%m-%d"), ping.used);
        if sent.as_deref() == Some(now.as_str()) {
            return Ok(());
        }
        self.post("ping", &ping).await?;
        db.set_usage_state(Some(&id), Some(&now)).map_err(text)
    }

    pub async fn feedback(&self, feedback: &Feedback) -> Result<(), String> {
        self.post("feedback", feedback).await.inspect_err(|e| warn!("Feedback was not sent: {e}"))
    }
}

#[derive(Debug, Serialize)]
pub struct Feedback {
    pub kind: String,
    pub rating: Option<u8>,
    pub message: String,
    pub email: Option<String>,
    pub version: &'static str,
    pub os: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::prelude::*;

    fn allow(db: &Database, answer: &str) {
        let mut settings = db.get_settings().unwrap();
        settings.usage_stats = answer.to_string();
        db.update_settings(&settings).unwrap();
    }

    #[tokio::test]
    async fn nothing_is_sent_without_a_yes_and_little_after_it() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::new(dir.path().to_path_buf()).unwrap();
        let manager = LicenseManager::with_server("http://127.0.0.1:9");
        let server = MockServer::start();
        let pings = server.mock(|when, then| {
            when.method(POST).path("/ping");
            then.status(204);
        });
        let forgets = server.mock(|when, then| {
            when.method(POST).path("/forget");
            then.status(204);
        });
        let usage = Usage::with_server(&server.base_url());

        assert_eq!(db.get_settings().unwrap().usage_stats, "ask");
        usage.look(&db, &manager).await.unwrap();
        allow(&db, "off");
        usage.look(&db, &manager).await.unwrap();
        assert_eq!((pings.hits(), forgets.hits()), (0, 0));

        allow(&db, "on");
        usage.look(&db, &manager).await.unwrap();
        usage.look(&db, &manager).await.unwrap();
        assert_eq!(pings.hits(), 1, "once a day");
        db.add_transcription("a secret sentence", "tinyasr", "en", 1000).unwrap();
        usage.look(&db, &manager).await.unwrap();
        usage.look(&db, &manager).await.unwrap();
        assert_eq!(pings.hits(), 2, "and once more when it was used");

        let id = db.get_usage_state().unwrap().0.unwrap();
        let sent = serde_json::to_string(&ping(&db, Access::Free, id).unwrap()).unwrap();
        assert!(!sent.contains("secret") && sent.contains("\"used\":true"), "{sent}");

        allow(&db, "off");
        usage.look(&db, &manager).await.unwrap();
        usage.look(&db, &manager).await.unwrap();
        assert_eq!(forgets.hits(), 1);
        assert_eq!(db.get_usage_state().unwrap(), (None, None));
    }

    #[tokio::test]
    async fn a_failed_message_is_tried_again() {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::new(dir.path().to_path_buf()).unwrap();
        let manager = LicenseManager::with_server("http://127.0.0.1:9");
        allow(&db, "on");
        let server = MockServer::start();
        let mut broken = server.mock(|when, then| {
            when.path("/ping");
            then.status(503);
        });
        let usage = Usage::with_server(&server.base_url());
        assert!(usage.look(&db, &manager).await.is_err());
        broken.delete();
        let works = server.mock(|when, then| {
            when.path("/ping");
            then.status(204);
        });
        usage.look(&db, &manager).await.unwrap();
        assert_eq!(works.hits(), 1);
    }
}
