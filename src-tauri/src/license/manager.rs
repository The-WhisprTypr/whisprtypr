use chrono::Utc;
use log::{info, warn};
use reqwest::Client;
use std::time::{Duration, Instant};

use super::device::{get_device_id, get_device_label};
use super::trial::{trial_at, Trial};
use super::types::{Answer, License, LicenseError, LicenseStatus};
use super::{creem, store};
use crate::database::{Database, LicenseData};

/// Ask the shop again when the last answer is older than this. It happens in the background, so
/// nobody waits for it when they press the hotkey.
const RENEW_AFTER_HOURS: i64 = 12;
/// After a failed attempt, wait before a dictation asks again.
const RETRY_AFTER: Duration = Duration::from_secs(10 * 60);

/// What this computer may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Licensed,
    Trial(i64),
    TrialOver,
    Free,
}

impl Access {
    pub fn is_pro(self) -> bool {
        matches!(self, Access::Licensed | Access::Trial(_))
    }
}

/// The only place that decides about a licence. The encrypted file gives access. The database row
/// holds the key and the trial, and is enough to ask the shop again when the file is lost, but
/// never gives access by itself.
pub struct LicenseManager {
    client: Client,
    server: String,
    last_attempt: tokio::sync::Mutex<Option<Instant>>,
}

impl LicenseManager {
    pub fn new() -> Self {
        Self::with_server(creem::API_BASE)
    }

    pub fn with_server(server: &str) -> Self {
        Self {
            client: Client::builder().timeout(Duration::from_secs(10)).build().unwrap_or_default(),
            server: server.to_string(),
            last_attempt: tokio::sync::Mutex::new(None),
        }
    }

    /// The licence, if it gives access right now. Never goes online.
    pub fn current(&self) -> Option<License> {
        store::load().filter(|l| l.usable_at(Utc::now()))
    }

    /// Never goes online either.
    pub fn access(&self, db: &Database) -> Access {
        // For people who work on the app: `WHISPRTYPR_PLAN=pro pnpm tauri dev`. Released builds ignore it.
        #[cfg(debug_assertions)]
        match std::env::var("WHISPRTYPR_PLAN").as_deref() {
            Ok("pro") => return Access::Licensed,
            Ok("free") => return Access::Free,
            _ => {}
        }
        if self.current().is_some() {
            return Access::Licensed;
        }
        match db.get_license().map(|stored| trial_at(&stored, Utc::now())) {
            Ok(Trial::Running(days)) => Access::Trial(days),
            Ok(Trial::Over) => Access::TrialOver,
            _ => Access::Free,
        }
    }

    pub async fn activate(&self, db: &Database, key: &str) -> Result<License, LicenseError> {
        // Mail programs like to add spaces and line breaks.
        let key: String = key.split_whitespace().collect();
        if key.is_empty() {
            return Err(LicenseError::NotFound);
        }
        let before = known(db);
        if before.as_ref().is_some_and(|(k, _)| *k == key) {
            // Already active here. Every activation counts, also a second one of the same computer.
            match self.check(db).await {
                Err(LicenseError::Ended(LicenseStatus::Revoked) | LicenseError::NotFound) => {}
                other => return other,
            }
        }

        let license = self.claim(db, &key).await?;
        if let Some((old, id)) = before.filter(|(k, _)| *k != key) {
            let _ = self.free(&old, &id).await;
        }
        info!("Licence activated");
        Ok(license)
    }

    /// Uses up one activation for this computer.
    async fn claim(&self, db: &Database, key: &str) -> Result<License, LicenseError> {
        let answer = creem::activate(&self.client, &self.server, key, &get_device_label()).await?;
        let activation = answer.activation_id.clone();
        match self.remember(db, key, answer) {
            Ok(license) => Ok(license),
            Err(e) => {
                // Without a stored licence the activation would be lost for good.
                let _ = self.free(key, &activation).await;
                Err(e)
            }
        }
    }

    /// Ask the shop now. Without an answer, what is stored counts, for as long as it may.
    pub async fn check(&self, db: &Database) -> Result<License, LicenseError> {
        let (key, activation) = known(db).ok_or(LicenseError::NotActivated)?;
        let result = if activation.starts_with(creem::PREFIX) {
            match creem::validate(&self.client, &self.server, &key, &activation).await {
                Ok(answer) => self.remember(db, &key, answer),
                Err(e) => Err(e),
            }
        } else {
            // From version 1.1.1 or older. Once the key is imported into Creem it moves over by
            // itself. Until then, what is stored counts as it does without an answer.
            self.claim(db, &key).await
        };
        match result {
            Ok(license) => Ok(license),
            Err(LicenseError::Ended(status)) => {
                warn!("The licence has ended: {:?}", status);
                forget(db, status);
                Err(LicenseError::Ended(status))
            }
            Err(e) => self.current().ok_or(e),
        }
    }

    /// For the gate in front of Pro: from this computer if possible, and otherwise online, but not
    /// at every dictation.
    pub async fn ensure(&self, db: &Database) -> Result<License, LicenseError> {
        if let Some(license) = self.current() {
            return Ok(license);
        }
        known(db).ok_or(LicenseError::NotActivated)?;
        let mut last = self.last_attempt.lock().await;
        if last.is_some_and(|t| t.elapsed() < RETRY_AFTER) {
            return Err(LicenseError::NoAnswer);
        }
        *last = Some(Instant::now());
        self.check(db).await
    }

    /// Called every hour.
    pub async fn renew(&self, db: &Database) {
        if known(db).is_none() || store::load().is_some_and(|l| l.age_hours() < RENEW_AFTER_HOURS) {
            return;
        }
        if let Err(e) = self.check(db).await {
            warn!("Licence not renewed: {}", e);
        }
    }

    pub async fn deactivate(&self, db: &Database) -> Result<(), LicenseError> {
        let (key, activation) = known(db).ok_or(LicenseError::NotActivated)?;
        // Without an answer the activation would stay used up, so the licence stays here too.
        self.free(&key, &activation).await?;
        store::clear_cache().and_then(|_| db.clear_license().map_err(|e| e.to_string())).map_err(|e| {
            warn!("The licence could not be removed: {}", e);
            LicenseError::NotSaved
        })
    }

    async fn free(&self, key: &str, activation: &str) -> Result<(), LicenseError> {
        if !activation.starts_with(creem::PREFIX) {
            // Creem never counted this one.
            return Ok(());
        }
        creem::deactivate(&self.client, &self.server, key, activation).await
    }

    fn remember(&self, db: &Database, key: &str, answer: Answer) -> Result<License, LicenseError> {
        let license = License {
            key: key.to_string(),
            id: answer.id,
            activation_id: answer.activation_id,
            product: answer.product,
            device_id: get_device_id(),
            email: None,
            name: None,
            expires_at: answer.expires_at,
            checked_at: Utc::now().to_rfc3339(),
            status: LicenseStatus::Granted,
            devices_used: answer.devices_used,
            device_limit: answer.device_limit,
            integrity_hash: String::new(),
            cache_version: 0,
        };
        store::save(&license)?;
        let stored = db.get_license().unwrap_or_default();
        let row = LicenseData {
            license_key: Some(license.key.clone()),
            activation_id: Some(license.activation_id.clone()),
            status: "active".to_string(),
            customer_email: license.email.clone(),
            customer_name: license.name.clone(),
            expires_at: license.expires_at.clone(),
            is_activated: true,
            last_validated_at: Some(license.checked_at.clone()),
            // The trial stays as it was: a licence must not open the way to a second one.
            ..stored
        };
        if let Err(e) = db.save_license(&row) {
            warn!("The licence is active, but the database did not take it: {}", e);
        }
        Ok(license)
    }
}

impl Default for LicenseManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Key and activation of this computer.
fn known(db: &Database) -> Option<(String, String)> {
    if let Some(license) = store::load().filter(|l| l.status == LicenseStatus::Granted) {
        return Some((license.key, license.activation_id));
    }
    let row = db.get_license().ok().filter(|l| l.is_activated)?;
    Some((row.license_key?, row.activation_id?))
}

/// The licence is over. The key stays in the database, so that the License page can say why.
fn forget(db: &Database, status: LicenseStatus) {
    let _ = store::clear_cache();
    if let Ok(mut row) = db.get_license() {
        row.is_activated = false;
        row.status = match status {
            LicenseStatus::Expired => "expired",
            LicenseStatus::Disabled => "disabled",
            _ => "revoked",
        }
        .to_string();
        let _ = db.save_license(&row);
    }
}
