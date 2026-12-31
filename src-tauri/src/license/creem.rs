//! Licence keys sold through Creem.
//!
//! Keys bought before Creem come from Polar and keep working there. A Creem activation is stored
//! with `PREFIX` in front of its ID, so every later call knows which of the two to ask.
//! These are the endpoints made for apps: the key is the only credential.

use log::warn;
use reqwest::Client;
use serde::Deserialize;

use crate::license::models::ValidateResponse;

pub const API_BASE: &str = "https://api.creem.io/v1/client/licenses";
pub const PREFIX: &str = "creem:";

/// Whisprtypr Pro and Whisprtypr Team. The endpoints also find keys of other products and shops.
const PRODUCTS: [&str; 2] = ["prod_3sFjfy0uQmNlUVV9w1g7LK", "prod_4X5gxgbLZRE7CqDNcZPWiv"];

#[derive(Debug, Deserialize)]
struct License {
    id: String,
    product_id: String,
    status: String,
    #[serde(default)]
    activation_limit: Option<i32>,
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

pub enum Error {
    /// Creem has never heard of this key, or it belongs to something else.
    Unknown,
    /// Creem knows the key and says no.
    Refused(String),
    /// No usable answer: no network, too many requests, server trouble.
    Unreachable(String),
}

impl License {
    fn is_ours(&self) -> bool {
        PRODUCTS.contains(&self.product_id.as_str())
    }

    /// The rest of the app speaks Polar's dialect.
    fn into_response(self, key: &str) -> ValidateResponse {
        let on_this_device = self.instance.as_ref().is_some_and(|i| i.status == "active");
        let status = match self.status.as_str() {
            "active" if on_this_device => "granted",
            // Deactivated on this device, for example from the customer portal.
            "active" | "inactive" => "revoked",
            other => other,
        };
        ValidateResponse {
            id: self.id,
            organization_id: String::new(),
            customer_id: String::new(),
            customer: None,
            benefit_id: self.product_id,
            key: key.to_string(),
            display_key: crate::security::mask_license_key(key),
            status: status.to_string(),
            limit_activations: self.activation_limit,
            usage: 0,
            limit_usage: None,
            validations: 0,
            last_validated_at: Some(chrono::Utc::now().to_rfc3339()),
            expires_at: self.expires_at,
            activation: None,
        }
    }
}

async fn ask(
    client: &Client,
    base: &str,
    action: &str,
    body: serde_json::Value,
) -> Result<License, Error> {
    let response = client
        .post(format!("{base}/{action}"))
        .json(&body)
        .send()
        .await
        .map_err(|e| Error::Unreachable(format!("Network error: {e}")))?;
    let status = response.status().as_u16();
    let text = response.text().await.unwrap_or_default();

    if status == 200 || status == 201 {
        return serde_json::from_str(&text)
            .map_err(|e| Error::Unreachable(format!("Unexpected answer from the licence server: {e}")));
    }
    // Creem's errors are JSON with a list of messages. Anything else came from a proxy or a
    // hotel Wi-Fi login and says nothing about the licence.
    let Ok(answer) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Err(Error::Unreachable(format!("Network error: HTTP {status}")));
    };
    match status {
        404 => Err(Error::Unknown),
        400 | 403 | 409 | 410 => Err(Error::Refused(answer["message"].to_string())),
        _ => Err(Error::Unreachable(format!("Network error: HTTP {status}"))),
    }
}

/// Activate a key on this device. The second value is the activation ID to store.
pub async fn activate(
    client: &Client,
    base: &str,
    key: &str,
    device: &str,
) -> Result<(ValidateResponse, String), Error> {
    // Look before activating: a key of another product would lose one of its activations.
    let found = ask(client, base, "validate", serde_json::json!({ "key": key })).await?;
    if !found.is_ours() {
        return Err(Error::Unknown);
    }
    let license = ask(
        client,
        base,
        "activate",
        serde_json::json!({ "key": key, "instance_name": device }),
    )
    .await?;
    let id = license
        .instance
        .as_ref()
        .map(|i| format!("{PREFIX}{}", i.id))
        .ok_or_else(|| Error::Unreachable("The licence server sent no activation".to_string()))?;
    Ok((license.into_response(key), id))
}

pub async fn validate(
    client: &Client,
    base: &str,
    key: &str,
    activation_id: &str,
) -> Result<ValidateResponse, String> {
    let instance = activation_id.trim_start_matches(PREFIX);
    let body = serde_json::json!({ "key": key, "instance_id": instance });
    match ask(client, base, "validate", body).await {
        Ok(license) if license.is_ours() => {
            let answer = license.into_response(key);
            if answer.status == "revoked" {
                return Err(rejected("deactivated on this device"));
            }
            Ok(answer)
        }
        Ok(_) | Err(Error::Unknown) => Err(rejected("unknown key")),
        Err(Error::Refused(why)) | Err(Error::Unreachable(why)) => {
            warn!("Licence server gave no verdict: {}", why);
            Err(format!("License validation request failed (non-authoritative). {why}"))
        }
    }
}

/// The wording `is_authoritative_validate_error` looks for.
fn rejected(why: &str) -> String {
    format!("License validation was rejected by the license server: {why}")
}

pub async fn deactivate(
    client: &Client,
    base: &str,
    key: &str,
    activation_id: &str,
) -> Result<(), String> {
    let instance = activation_id.trim_start_matches(PREFIX);
    let body = serde_json::json!({ "key": key, "instance_id": instance });
    match ask(client, base, "deactivate", body).await {
        // Unknown or refused: there is nothing left to free.
        Ok(_) | Err(Error::Unknown) | Err(Error::Refused(_)) => Ok(()),
        Err(Error::Unreachable(why)) => Err(why),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    /// Answers the given responses in turn and records what was asked.
    fn server(answers: Vec<(u16, String)>) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        std::thread::spawn(move || {
            for (status, body) in answers {
                let (mut socket, _) = listener.accept().unwrap();
                let mut request = Vec::new();
                let mut chunk = [0u8; 4096];
                loop {
                    let n = socket.read(&mut chunk).unwrap();
                    request.extend_from_slice(&chunk[..n]);
                    let text = String::from_utf8_lossy(&request).to_string();
                    let length = text
                        .lines()
                        .find_map(|l| l.to_lowercase().strip_prefix("content-length: ").map(str::to_string))
                        .and_then(|l| l.trim().parse::<usize>().ok())
                        .unwrap_or(0);
                    if text.split_once("\r\n\r\n").is_some_and(|(_, b)| b.len() >= length) {
                        log.lock().unwrap().push(text);
                        break;
                    }
                }
                write!(
                    socket,
                    "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
                .unwrap();
            }
        });
        (base, seen)
    }

    fn license(product: &str, status: &str, instance: Option<&str>) -> String {
        serde_json::json!({
            "id": "lic_1", "object": "license", "mode": "prod", "product_id": product, "status": status,
            "key": "K", "activation": 1, "activation_limit": 3, "expires_at": null, "created_at": "2026-12-31T00:00:00Z",
            "store_id": "sto_1",
            "instance": instance.map(|s| serde_json::json!({ "id": "ins_7", "object": "license-instance", "mode": "prod", "name": "PC", "status": s, "created_at": "2026-12-31T00:00:00Z" })),
        })
        .to_string()
    }
    fn refusal(status: u16, message: &str) -> (u16, String) {
        (status, serde_json::json!({ "trace_id": "t", "status": status, "error": "Bad Request", "message": [message], "timestamp": 1 }).to_string())
    }

    #[tokio::test]
    async fn activates_a_key_of_ours() {
        let (base, seen) = server(vec![
            (200, license(PRODUCTS[0], "inactive", None)),
            (200, license(PRODUCTS[0], "active", Some("active"))),
        ]);
        let Ok((answer, id)) = activate(&Client::new(), &base, "K", "PC").await else { panic!() };
        assert_eq!((answer.status.as_str(), id.as_str()), ("granted", "creem:ins_7"));
        assert_eq!(answer.limit_activations, Some(3));
        let seen = seen.lock().unwrap();
        assert!(seen[1].starts_with("POST /activate"));
        assert!(seen[1].contains("\"instance_name\":\"PC\""));
    }

    #[tokio::test]
    async fn never_activates_a_key_of_another_product() {
        let (base, seen) = server(vec![(200, license("prod_other", "active", None))]);
        assert!(matches!(activate(&Client::new(), &base, "K", "PC").await, Err(Error::Unknown)));
        assert_eq!(seen.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn says_when_the_device_limit_is_reached() {
        let (base, _) = server(vec![
            (200, license(PRODUCTS[0], "active", None)),
            refusal(400, "Activation limit reached"),
        ]);
        assert!(matches!(activate(&Client::new(), &base, "K", "PC").await, Err(Error::Refused(m)) if m.contains("limit")));
    }

    #[tokio::test]
    async fn only_a_real_answer_can_take_a_licence_away() {
        let check = |answer: (u16, String)| async move {
            let (base, _) = server(vec![answer]);
            validate(&Client::new(), &base, "K", "creem:ins_7").await
        };
        assert_eq!(check((200, license(PRODUCTS[1], "active", Some("active")))).await.unwrap().status, "granted");
        assert_eq!(check((200, license(PRODUCTS[1], "disabled", Some("active")))).await.unwrap().status, "disabled");
        for gone in [
            (200, license(PRODUCTS[1], "active", Some("deactivated"))),
            (200, license("prod_other", "active", Some("active"))),
            refusal(404, "License not found"),
        ] {
            assert!(check(gone).await.unwrap_err().contains("License validation was rejected"));
        }
        for unsure in [(502, "<html>".to_string()), (404, "<html>".to_string()), refusal(429, "Slow down")] {
            assert!(!check(unsure).await.unwrap_err().contains("was rejected"));
        }
        let nobody = validate(&Client::new(), "http://127.0.0.1:9", "K", "creem:ins_7").await;
        assert!(!nobody.unwrap_err().contains("was rejected"));
    }

    #[tokio::test]
    async fn frees_the_device() {
        let (base, seen) = server(vec![(200, license(PRODUCTS[0], "active", Some("deactivated")))]);
        assert!(deactivate(&Client::new(), &base, "K", "creem:ins_7").await.is_ok());
        assert!(seen.lock().unwrap()[0].contains("\"instance_id\":\"ins_7\""));
    }
}
