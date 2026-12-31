use log::{debug, warn};
use reqwest::Client;

use crate::license::models::{ValidateRequest, ValidateResponse};

pub async fn perform_validate(
    client: &Client,
    org_id: &str,
    api_base: &str,
    license_key: &str,
    activation_id: &str,
    benefit_id: Option<String>,
    increment_usage: Option<i32>,
) -> Result<ValidateResponse, String> {
    let request = ValidateRequest {
        key: license_key.to_string(),
        organization_id: org_id.to_string(),
        activation_id: Some(activation_id.to_string()),
        benefit_id,
        increment_usage,
        conditions: Some(crate::license::device::get_device_conditions(
            &crate::license::device::get_device_id(),
        )),
    };

    let body_json = serde_json::to_string(&request).unwrap_or_default();
    debug!("validate request body: {}", body_json);

    let url = format!("{}/validate", api_base);

    let response = client
        .post(&url)
        .header("Content-Type", "application/json")
        .json(&request)
        .send()
        .await
        .map_err(|e| format!("Network error during validate: {}", e))?;

    let status = response.status();
    let body = response.text().await.unwrap_or_default();

    if status.is_success() {
        let data: ValidateResponse = serde_json::from_str(&body)
            .map_err(|e| format!("Failed to parse validate response: {} - Body: {}", e, body))?;
        debug!(
            "validate resp: usage={} limit_usage={:?} validations={} status={}",
            data.usage, data.limit_usage, data.validations, data.status
        );
        return Ok(data);
    }

    warn!("License validation rejected by server: {}", status);
    debug!("License validation response body: {}", body);

    if is_final_rejection(status.as_u16(), &body) {
        Err(format!(
            "License validation was rejected by the license server. HTTP {}",
            status.as_u16()
        ))
    } else {
        Err(format!(
            "License validation request failed (non-authoritative). HTTP {}",
            status.as_u16()
        ))
    }
}

/// Whether the licence server has really refused this licence.
///
/// Rate limits (429) and timeouts (408) say nothing about it, and an HTML error page comes from
/// a proxy or hotel Wi-Fi login rather than from the licence server.
fn is_final_rejection(status: u16, body: &str) -> bool {
    matches!(status, 400 | 401 | 403 | 404 | 410 | 422)
        && serde_json::from_str::<serde_json::Value>(body).is_ok_and(|v| v.is_object())
}

#[cfg(test)]
mod tests {
    use super::is_final_rejection;

    #[test]
    fn only_a_refusal_by_the_licence_server_is_final() {
        assert!(is_final_rejection(404, r#"{"error":"ResourceNotFound"}"#));
        assert!(is_final_rejection(422, r#"{"detail":[]}"#));
        assert!(!is_final_rejection(429, r#"{"error":"RateLimited"}"#));
        assert!(!is_final_rejection(408, "{}"));
        assert!(!is_final_rejection(403, "<html>Please sign in to the Wi-Fi</html>"));
        assert!(!is_final_rejection(500, "{}"));
    }
}
