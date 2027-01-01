use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// How long a licence works without any contact with the shop. A licence that was refunded or
/// switched off is noticed at the next background check, long before this.
pub const OFFLINE_GRACE_HOURS: i64 = 30 * 24;

#[cfg(target_os = "windows")]
pub const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicenseStatus {
    Granted,
    /// Deactivated on this computer, or withdrawn.
    Revoked,
    /// Switched off by us, for example after a refund.
    Disabled,
    Expired,
    /// Written by another version of the app.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Plan {
    Pro,
    Team,
}

/// What Creem says about a key.
#[derive(Debug, Clone)]
pub struct Answer {
    pub id: String,
    pub product: String,
    pub activation_id: String,
    pub expires_at: Option<String>,
    pub devices_used: Option<u32>,
    pub device_limit: Option<u32>,
}

/// The licence of this computer, as it is stored. The names in the file are the ones older
/// versions wrote, so an update keeps the licence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct License {
    #[serde(rename = "license_key")]
    pub key: String,
    #[serde(rename = "license_key_id")]
    pub id: String,
    pub activation_id: String,
    #[serde(rename = "benefit_id")]
    pub product: String,
    pub device_id: String,
    #[serde(rename = "customer_email")]
    pub email: Option<String>,
    #[serde(rename = "customer_name")]
    pub name: Option<String>,
    pub expires_at: Option<String>,
    #[serde(rename = "last_validated_at")]
    pub checked_at: String,
    pub status: LicenseStatus,
    #[serde(default)]
    pub devices_used: Option<u32>,
    #[serde(default)]
    pub device_limit: Option<u32>,
    pub integrity_hash: String,
    pub cache_version: i32,
}

impl License {
    pub fn plan(&self) -> Plan {
        if super::creem::is_team(&self.product) {
            Plan::Team
        } else {
            Plan::Pro
        }
    }

    /// Whether it gives access right now, without asking anybody.
    pub fn usable_at(&self, now: DateTime<Utc>) -> bool {
        let time = |s: &str| DateTime::parse_from_rfc3339(s).ok().map(|t| t.with_timezone(&Utc));
        if self.status != LicenseStatus::Granted {
            return false;
        }
        if let Some(end) = &self.expires_at {
            if !time(end).is_some_and(|end| end > now) {
                return false;
            }
        }
        // A check in the future means that somebody turned the clock back.
        time(&self.checked_at)
            .is_some_and(|t| t <= now && (now - t).num_hours() < OFFLINE_GRACE_HOURS)
    }

    pub fn age_hours(&self) -> i64 {
        DateTime::parse_from_rfc3339(&self.checked_at)
            .map(|t| (Utc::now() - t.with_timezone(&Utc)).num_hours())
            .unwrap_or(i64::MAX)
    }
}

/// The text of each one is shown to the user as it is.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LicenseError {
    #[error("There is no license on this computer.")]
    NotActivated,
    #[error("We don't know this key. Copy it again from the e-mail you got after paying. If it still does not work, write to hello@whisprtypr.app.")]
    NotFound,
    #[error("{}", limit_text(.0))]
    LimitReached(Option<u32>),
    #[error("{}", ended_text(.0))]
    Ended(LicenseStatus),
    #[error("The license server could not be reached. Check your internet connection and try again.")]
    NoAnswer,
    #[error("The license could not be saved on this computer. Check that the disk is not full.")]
    NotSaved,
    #[error("{0}")]
    Trial(&'static str),
}

fn limit_text(limit: &Option<u32>) -> String {
    let where_ = match limit {
        Some(1) => "on another computer".to_string(),
        Some(n) => format!("on {n} computers, the most it allows"),
        None => "on as many computers as it allows".to_string(),
    };
    let there = if *limit == Some(1) { "there" } else { "on one of them" };
    format!("This key is already in use {where_}. Open License {there} and deactivate it, or write to hello@whisprtypr.app.")
}

fn ended_text(status: &LicenseStatus) -> &'static str {
    match status {
        LicenseStatus::Expired => "This license has expired.",
        LicenseStatus::Disabled => "This license was switched off. If you did not ask for a refund, write to hello@whisprtypr.app.",
        _ => "This license was deactivated on this computer. Enter the key again to use it here.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn sample() -> License {
        License {
            key: "K".into(), id: "lic".into(), activation_id: "creem:ins".into(), product: "p".into(), device_id: "d".into(),
            email: None, name: None, expires_at: None, checked_at: (Utc::now() - chrono::Duration::minutes(1)).to_rfc3339(), status: LicenseStatus::Granted,
            devices_used: None, device_limit: None, integrity_hash: String::new(), cache_version: 3,
        }
    }

    #[test]
    fn a_licence_works_offline_for_thirty_days_and_not_longer() {
        let now = Utc::now();
        let checked = |hours: i64| License { checked_at: (now - chrono::Duration::hours(hours)).to_rfc3339(), ..sample() }.usable_at(now);
        assert!(checked(0) && checked(OFFLINE_GRACE_HOURS - 1));
        assert!(!checked(OFFLINE_GRACE_HOURS));
        assert!(!checked(-2), "a clock that was turned back");
    }

    #[test]
    fn only_a_granted_licence_that_has_not_expired_works() {
        let now = Utc::now();
        for status in [LicenseStatus::Revoked, LicenseStatus::Disabled, LicenseStatus::Expired, LicenseStatus::Unknown] {
            assert!(!License { status, ..sample() }.usable_at(now));
        }
        let until = |s: String| License { expires_at: Some(s), ..sample() }.usable_at(now);
        assert!(until((now + chrono::Duration::days(1)).to_rfc3339()));
        assert!(!until((now - chrono::Duration::days(1)).to_rfc3339()));
        assert!(!until("soon".into()));
        assert!(!License { checked_at: "today".into(), ..sample() }.usable_at(now));
    }

    #[test]
    fn reads_the_licence_an_older_version_stored() {
        let old = r#"{"license_key":"OLD","license_key_id":"lk","activation_id":"act","device_id":"d","device_label":"PC","customer_email":"a@b.c","customer_name":null,"benefit_id":"ben","expires_at":null,"last_validated_at":"2026-12-31T00:00:00Z","status":"granted","usage":2,"validations":9,"integrity_hash":"h","cache_version":3}"#;
        let license: License = serde_json::from_str(old).unwrap();
        assert_eq!((license.key.as_str(), license.status, license.plan()), ("OLD", LicenseStatus::Granted, Plan::Pro));
    }

    #[test]
    fn errors_say_what_to_do() {
        assert!(LicenseError::LimitReached(Some(3)).to_string().contains("on 3 computers"));
        assert!(LicenseError::Ended(LicenseStatus::Revoked).to_string().contains("Enter the key again"));
    }
}
