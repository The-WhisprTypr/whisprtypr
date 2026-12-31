//! Licence keys sold through Polar until 2027. Nothing new is sold there, but whoever bought one
//! keeps it, also on a new computer.

use log::warn;
use reqwest::Client;
use serde::Deserialize;
use serde_json::json;

use super::device::{get_device_conditions, get_device_id, get_device_meta};
use super::types::{Answer, LicenseError, LicenseStatus};

pub const API_BASE: &str = "https://api.polar.sh/v1/customer-portal/license-keys";
const ORGANIZATION: &str = "51b31898-f34d-4f72-a175-26c8f6c8d828";

#[derive(Deserialize)]
struct Customer {
    email: String,
    name: Option<String>,
}

#[derive(Deserialize)]
struct Key {
    id: String,
    benefit_id: String,
    status: String,
    #[serde(default)]
    customer: Option<Customer>,
    #[serde(default)]
    limit_activations: Option<u32>,
    #[serde(default)]
    expires_at: Option<String>,
}

#[derive(Deserialize)]
struct Activation {
    id: String,
    license_key: Key,
}

impl Key {
    fn answer(self, activation_id: String) -> Result<Answer, LicenseError> {
        match self.status.as_str() {
            "granted" => Ok(Answer {
                id: self.id,
                product: self.benefit_id,
                activation_id,
                email: self.customer.as_ref().map(|c| c.email.clone()),
                name: self.customer.and_then(|c| c.name),
                expires_at: self.expires_at,
                devices_used: None,
                device_limit: self.limit_activations,
            }),
            "disabled" => Err(LicenseError::Ended(LicenseStatus::Disabled)),
            _ => Err(LicenseError::Ended(LicenseStatus::Revoked)),
        }
    }
}

/// The body of a good answer, or the status of a refusal by Polar itself.
async fn ask(client: &Client, base: &str, action: &str, mut body: serde_json::Value) -> Result<Result<String, u16>, LicenseError> {
    body["organization_id"] = json!(ORGANIZATION);
    let response = client.post(format!("{base}/{action}")).json(&body).send().await.map_err(|e| {
        warn!("Polar could not be reached: {}", e.without_url());
        LicenseError::NoAnswer
    })?;
    let status = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();
    if (200..300).contains(&status) {
        return Ok(Ok(text));
    }
    warn!("Polar answered {} to {}", status, action);
    let from_polar = serde_json::from_str::<serde_json::Value>(&text).is_ok_and(|v| v.is_object());
    match status {
        400 | 401 | 403 | 404 | 410 | 422 if from_polar => Ok(Err(status)),
        _ => Err(LicenseError::NoAnswer),
    }
}

fn read<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, LicenseError> {
    serde_json::from_str(text).map_err(|e| {
        warn!("Polar sent something unexpected: {}", e);
        LicenseError::NoAnswer
    })
}

pub async fn activate(client: &Client, base: &str, key: &str, device: &str) -> Result<Answer, LicenseError> {
    let body = json!({ "key": key, "label": device, "conditions": get_device_conditions(&get_device_id()), "meta": get_device_meta() });
    match ask(client, base, "activate", body).await? {
        Ok(text) => {
            let activation: Activation = read(&text)?;
            activation.license_key.answer(activation.id)
        }
        Err(403) => Err(LicenseError::LimitReached(None)),
        Err(_) => Err(LicenseError::NotFound),
    }
}

pub async fn validate(client: &Client, base: &str, key: &str, activation_id: &str) -> Result<Answer, LicenseError> {
    let body = json!({ "key": key, "activation_id": activation_id, "conditions": get_device_conditions(&get_device_id()) });
    match ask(client, base, "validate", body).await? {
        Ok(text) => read::<Key>(&text)?.answer(activation_id.to_string()),
        Err(_) => Err(LicenseError::Ended(LicenseStatus::Revoked)),
    }
}

pub async fn deactivate(client: &Client, base: &str, key: &str, activation_id: &str) -> Result<(), LicenseError> {
    ask(client, base, "deactivate", json!({ "key": key, "activation_id": activation_id })).await.map(|_| ())
}
