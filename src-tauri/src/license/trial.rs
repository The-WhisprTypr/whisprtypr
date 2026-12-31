use chrono::{DateTime, Utc};
use log::{info, warn};
use sha2::{Digest, Sha256};

use super::device::get_device_id;
use super::types::LicenseError;
use crate::database::{Database, LicenseData};

pub const TRIAL_DAYS: i64 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trial {
    NotStarted,
    /// Days left, counting today.
    Running(i64),
    Over,
}

pub fn trial_at(stored: &LicenseData, now: DateTime<Utc>) -> Trial {
    let Some(started) = &stored.trial_started_at else {
        return Trial::NotStarted;
    };
    let sealed = stored.trial_salt.as_deref().is_some_and(|salt| {
        stored.trial_integrity_hash.as_deref() == Some(seal(started, salt).as_str())
    });
    let started = DateTime::parse_from_rfc3339(started).map(|t| t.with_timezone(&Utc));
    match started {
        Ok(started) if sealed && started <= now => {
            let left = TRIAL_DAYS - (now - started).num_days();
            if left > 0 { Trial::Running(left) } else { Trial::Over }
        }
        _ => {
            warn!("The trial in the database was changed");
            Trial::Over
        }
    }
}

/// Everybody gets one trial. A second press while it runs changes nothing.
pub fn start(db: &Database) -> Result<(), LicenseError> {
    let failed = |e: rusqlite::Error| {
        warn!("The trial could not be stored: {}", e);
        LicenseError::NotSaved
    };
    let mut stored = db.get_license().map_err(failed)?;
    match trial_at(&stored, Utc::now()) {
        Trial::Running(_) => return Ok(()),
        Trial::Over => return Err(LicenseError::Trial("Your trial has ended. Dictation with the free model goes on, without a limit.")),
        Trial::NotStarted => {}
    }
    let started = Utc::now().to_rfc3339();
    let salt = new_salt();
    stored.trial_integrity_hash = Some(seal(&started, &salt));
    stored.trial_started_at = Some(started);
    stored.trial_salt = Some(salt);
    stored.status = "trial".to_string();
    db.save_license(&stored).map_err(failed)?;
    info!("Trial started");
    Ok(())
}

/// Ties the start date to this computer, so that neither can be edited by hand.
pub fn seal(started: &str, salt: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(started.as_bytes());
    hasher.update(get_device_id().as_bytes());
    hasher.update(salt.as_bytes());
    hasher.update(b"whisprtypr-trial-integrity-v2");
    hex::encode(hasher.finalize())
}

pub fn new_salt() -> String {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).expect("the system has no random numbers");
    hex::encode(bytes)
}
