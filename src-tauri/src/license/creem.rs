//! Licence keys sold through Creem: https://docs.creem.io/features/addons/licenses
//!
//! These are the addresses made for apps, where the key is the only credential. They answer only
//! while "Let apps check keys without an API key" is on for the product in Creem's dashboard;
//! without it every key is a 404.

use log::warn;
use reqwest::Client;
use serde::Deserialize;

use super::types::{Answer, LicenseError, LicenseStatus};

pub const API_BASE: &str = "https://api.creem.io/v1/client/licenses";
/// Stands in front of every activation ID in our files. One without it is from version 1.1.1 or
/// older, which did not use Creem.
pub const PREFIX: &str = "creem:";

/// The two products. The website has the same IDs. Creem also finds keys of other products and
/// other shops, so every answer is compared with these.
pub const PRO: &str = "prod_3sFjfy0uQmNlUVV9w1g7LK";
pub const TEAM: &str = "prod_4X5gxgbLZRE7CqDNcZPWiv";

#[derive(Debug, Deserialize)]
struct Found {
    id: String,
    product_id: String,
    status: String,
    #[serde(default)]
    activation: Option<u32>,
    #[serde(default)]
    activation_limit: Option<u32>,
    #[serde(default)]
    expires_at: Option<String>,
    #[serde(default)]
    instance: Option<Instance>,
}

#[derive(Debug, Deserialize)]
struct Instance {
    id: String,
    status: String,
}

impl Found {
    /// Ours, and not switched off or expired.
    fn good(self) -> Result<Self, LicenseError> {
        if self.product_id != PRO && self.product_id != TEAM {
            return Err(LicenseError::NotFound);
        }
        match self.status.as_str() {
            // "inactive" only means that no computer uses it yet.
            "active" | "inactive" => Ok(self),
            "expired" => Err(LicenseError::Ended(LicenseStatus::Expired)),
            "disabled" => Err(LicenseError::Ended(LicenseStatus::Disabled)),
            other => {
                warn!("Creem sent an unknown licence status: {}", other);
                Err(LicenseError::NoAnswer)
            }
        }
    }

    /// The answer for this computer. The licence itself stays "active" while others use the key.
    fn here(self) -> Result<Answer, LicenseError> {
        let found = self.good()?;
        let instance = found.instance.ok_or(LicenseError::NoAnswer)?;
        if instance.status != "active" {
            return Err(LicenseError::Ended(LicenseStatus::Revoked));
        }
        Ok(Answer {
            id: found.id,
            product: found.product_id,
            activation_id: format!("{PREFIX}{}", instance.id),
            expires_at: found.expires_at,
            devices_used: found.activation,
            device_limit: found.activation_limit,
        })
    }
}

enum Reply {
    Yes(Found),
    /// Creem itself said no, with this status.
    No(u16),
}

async fn ask(client: &Client, base: &str, action: &str, body: serde_json::Value) -> Result<Reply, LicenseError> {
    let response = client.post(format!("{base}/{action}")).json(&body).send().await.map_err(|e| {
        warn!("Creem could not be reached: {}", e.without_url());
        LicenseError::NoAnswer
    })?;
    let status = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();
    if (200..300).contains(&status) {
        return serde_json::from_str(&text).map(Reply::Yes).map_err(|e| {
            warn!("Creem sent something unexpected: {}", e);
            LicenseError::NoAnswer
        });
    }
    warn!("Creem answered {} to {}", status, action);
    // Creem's errors are JSON. A page of HTML comes from a proxy or a hotel Wi-Fi login and says
    // nothing about the licence, and neither do "too many requests" and server trouble.
    let from_creem = serde_json::from_str::<serde_json::Value>(&text).is_ok_and(|v| v.is_object());
    match status {
        400 | 403 | 404 | 409 | 410 if from_creem => Ok(Reply::No(status)),
        _ => Err(LicenseError::NoAnswer),
    }
}

/// Uses up one activation, so call it only for a computer that has none.
pub async fn activate(client: &Client, base: &str, key: &str, device: &str) -> Result<Answer, LicenseError> {
    // Look first: activating a key of another product would cost its owner an activation, and the
    // answer tells apart what an activation refuses with one and the same 400.
    let found = match ask(client, base, "validate", serde_json::json!({ "key": key })).await? {
        Reply::Yes(found) => found.good()?,
        Reply::No(410) => return Err(LicenseError::Ended(LicenseStatus::Expired)),
        Reply::No(_) => return Err(LicenseError::NotFound),
    };
    let limit = found.activation_limit;
    if let (Some(used), Some(limit)) = (found.activation, limit) {
        if used >= limit {
            return Err(LicenseError::LimitReached(Some(limit)));
        }
    }
    match ask(client, base, "activate", serde_json::json!({ "key": key, "instance_name": device })).await? {
        Reply::Yes(found) => found.here(),
        Reply::No(404) => Err(LicenseError::NotFound),
        Reply::No(_) => Err(LicenseError::LimitReached(limit)),
    }
}

pub async fn validate(client: &Client, base: &str, key: &str, activation_id: &str) -> Result<Answer, LicenseError> {
    let instance = activation_id.trim_start_matches(PREFIX);
    match ask(client, base, "validate", serde_json::json!({ "key": key, "instance_id": instance })).await? {
        Reply::Yes(found) => found.here(),
        Reply::No(410) => Err(LicenseError::Ended(LicenseStatus::Expired)),
        // Also the answer when the switch in the dashboard is off, which must not take away
        // everybody's licence at once. A key that is really gone stops after the offline time.
        Reply::No(_) => Err(LicenseError::NotFound),
    }
}

pub async fn deactivate(client: &Client, base: &str, key: &str, activation_id: &str) -> Result<(), LicenseError> {
    let instance = activation_id.trim_start_matches(PREFIX);
    // Any "no" means that there is nothing left to free.
    ask(client, base, "deactivate", serde_json::json!({ "key": key, "instance_id": instance })).await.map(|_| ())
}
