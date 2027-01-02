use crate::cloud_transcription::build_http_client;
use reqwest::header::{HeaderMap, HeaderValue};

use crate::ai_formatting::current_model;
use crate::ai_formatting::default_base_url_for_provider;
use crate::ai_formatting::DEFAULT_ANTHROPIC_BASE_URL;
use crate::ai_formatting::DEFAULT_DEEPSEEK_BASE_URL;
use crate::ai_formatting::DEFAULT_GEMINI_BASE_URL;
use crate::ai_formatting::DEFAULT_OPENAI_BASE_URL;

pub fn build_formatting_prompt(system_prompt: &str, user_text: &str) -> String {
    format!(
        "{{\"role\":\"system\",\"content\":\"{}\"}} {{\"role\":\"user\",\"content\":\"{}\"}}",
        system_prompt, user_text
    )
}

pub async fn test_ai_provider_connection(
    provider: &str,
    api_key: &str,
    base_url: Option<&str>,
    _model: Option<&str>,
) -> Result<String, String> {
    let key = api_key.trim();
    if key.is_empty() && provider != "custom" {
        return Err("API key is required".to_string());
    }

    let client = build_http_client(10)?;

    match provider.to_lowercase().as_str() {
        "openai" => {
            let url = format!(
                "{}/models",
                base_url
                    .unwrap_or(DEFAULT_OPENAI_BASE_URL)
                    .trim_end_matches('/')
            );
            let resp = client
                .get(&url)
                .header("Authorization", format!("Bearer {}", key))
                .send()
                .await
                .map_err(|e| format!("Failed to reach OpenAI API: {}", e))?;

            if resp.status().is_success() {
                Ok("Connected successfully! OpenAI API key is valid.".to_string())
            } else if resp.status().as_u16() == 401 {
                Err("Authentication failed: Invalid OpenAI API key (401 Unauthorized).".to_string())
            } else {
                let status = resp.status();
                let text = resp.text().await.unwrap_or_default();
                Err(format!("OpenAI API error ({}): {}", status, text))
            }
        }
        "deepseek" => {
            let url = format!(
                "{}/models",
                base_url
                    .unwrap_or(DEFAULT_DEEPSEEK_BASE_URL)
                    .trim_end_matches('/')
            );
            let resp = client
                .get(&url)
                .header("Authorization", format!("Bearer {}", key))
                .send()
                .await
                .map_err(|e| format!("Failed to reach DeepSeek API: {}", e))?;

            if resp.status().is_success() {
                Ok("Connected successfully! DeepSeek API key is valid.".to_string())
            } else if resp.status().as_u16() == 401 {
                Err(
                    "Authentication failed: Invalid DeepSeek API key (401 Unauthorized)."
                        .to_string(),
                )
            } else {
                let status = resp.status();
                let text = resp.text().await.unwrap_or_default();
                Err(format!("DeepSeek API error ({}): {}", status, text))
            }
        }
        "gemini" => {
            let base = base_url
                .unwrap_or(DEFAULT_GEMINI_BASE_URL)
                .trim_end_matches('/');
            let url = format!("{}/models", base);
            let resp = client
                .get(&url)
                .header("x-goog-api-key", key)
                .send()
                .await
                .map_err(|e| format!("Failed to reach Gemini API: {}", e))?;

            if resp.status().is_success() {
                Ok("Connected successfully! Gemini API key is valid.".to_string())
            } else if resp.status().as_u16() == 400 || resp.status().as_u16() == 401 {
                Err("Authentication failed: Invalid Gemini API key.".to_string())
            } else {
                let status = resp.status();
                let text = resp.text().await.unwrap_or_default();
                Err(format!("Gemini API error ({}): {}", status, text))
            }
        }
        "anthropic" => {
            let base = base_url
                .unwrap_or(DEFAULT_ANTHROPIC_BASE_URL)
                .trim_end_matches('/');
            let url = format!("{}/models", base);

            let mut headers = HeaderMap::new();
            headers.insert(
                "x-api-key",
                HeaderValue::from_str(key).map_err(|e| format!("Invalid API key format: {}", e))?,
            );
            headers.insert("anthropic-version", HeaderValue::from_static("2023-06-01"));

            let resp = client
                .get(&url)
                .headers(headers)
                .send()
                .await
                .map_err(|e| format!("Failed to reach Anthropic API: {}", e))?;

            if resp.status().is_success() {
                Ok("Connected successfully! Anthropic API key is valid.".to_string())
            } else if resp.status().as_u16() == 401 {
                Err(
                    "Authentication failed: Invalid Anthropic API key (401 Unauthorized)."
                        .to_string(),
                )
            } else {
                let status = resp.status();
                let text = resp.text().await.unwrap_or_default();
                Err(format!("Anthropic API error ({}): {}", status, text))
            }
        }
        "custom" => {
            let base = base_url
                .unwrap_or("http://localhost:8000/v1")
                .trim_end_matches('/');
            let url = format!("{}/models", base);

            let mut req = client.get(&url);
            if !key.is_empty() {
                req = req.header("Authorization", format!("Bearer {}", key));
            }

            let resp = req
                .send()
                .await
                .map_err(|e| format!("Failed to reach custom endpoint at '{}': {}", url, e))?;

            if resp.status().is_success() || resp.status().as_u16() == 405 {
                Ok("Connected successfully to custom endpoint!".to_string())
            } else {
                let status = resp.status();
                Err(format!("Custom endpoint returned HTTP {}.", status))
            }
        }
        _ => Err(format!("Unknown provider: {}", provider)),
    }
}

pub async fn format_text_with_ai(
    provider: &str,
    model: &str,
    api_key: &str,
    base_url: Option<&str>,
    system_prompt: &str,
    user_text: &str,
) -> Result<String, String> {
    if user_text.trim().is_empty() {
        return Ok(String::new());
    }

    let key = api_key.trim();
    if key.is_empty() && provider != "custom" {
        return Err("There is no key for this service yet. Add one under AI clean-up.".to_string());
    }

    let effective_model = current_model(provider, model);

    // A whole meeting takes longer to read than a sentence.
    let client = build_http_client(60 + (user_text.len() as u64 / 1_000).min(180))?;

    match provider.to_lowercase().as_str() {
        "openai" | "deepseek" | "custom" => {
            let base = base_url
                .unwrap_or(default_base_url_for_provider(provider))
                .trim_end_matches('/');

            let mut request = client
                .post(format!("{}/chat/completions", base))
                .json(&chat_request_body(
                    provider,
                    effective_model,
                    system_prompt,
                    user_text,
                ));
            if !key.is_empty() {
                request = request.header("Authorization", format!("Bearer {}", key));
            }

            let json = send(request, provider).await?;
            let choice = &json["choices"][0];
            finished_text(
                choice["message"]["content"].as_str(),
                choice["finish_reason"].as_str() == Some("length"),
            )
        }

        "anthropic" => {
            let base = base_url
                .unwrap_or(DEFAULT_ANTHROPIC_BASE_URL)
                .trim_end_matches('/');
            let request = client
                .post(format!("{}/messages", base))
                .header("x-api-key", key)
                .header("anthropic-version", "2023-06-01")
                .json(&serde_json::json!({
                    "model": effective_model,
                    "max_tokens": 16000,
                    "system": system_prompt,
                    "messages": [{"role": "user", "content": user_text}],
                }));

            let json = send(request, provider).await?;
            let text = json["content"]
                .as_array()
                .and_then(|blocks| blocks.iter().find_map(|b| b["text"].as_str()));
            finished_text(text, json["stop_reason"].as_str() == Some("max_tokens"))
        }

        "gemini" => {
            let base = base_url
                .unwrap_or(DEFAULT_GEMINI_BASE_URL)
                .trim_end_matches('/');
            // The key goes in a header so it cannot end up in an error message or a proxy log.
            let request = client
                .post(gemini_url(base, effective_model))
                .header("x-goog-api-key", key)
                .json(&serde_json::json!({
                    "systemInstruction": {"parts": [{"text": system_prompt}]},
                    "contents": [{"role": "user", "parts": [{"text": user_text}]}]
                }));

            let json = send(request, provider).await?;
            let candidate = &json["candidates"][0];
            let text: Option<String> = candidate["content"]["parts"].as_array().map(|parts| {
                parts
                    .iter()
                    .filter(|p| p["thought"].as_bool() != Some(true))
                    .filter_map(|p| p["text"].as_str())
                    .collect()
            });
            finished_text(
                text.as_deref(),
                candidate["finishReason"].as_str() == Some("MAX_TOKENS"),
            )
        }

        _ => Err(format!("Unsupported AI formatting provider: {}", provider)),
    }
}

fn gemini_url(base: &str, model: &str) -> String {
    format!(
        "{}/models/{}:generateContent",
        base,
        model.trim_start_matches("models/")
    )
}

/// No token limit and no temperature: newer OpenAI models reject `max_tokens` and custom
/// temperatures, and a limit would cut long dictations short.
fn chat_request_body(
    provider: &str,
    model: &str,
    system_prompt: &str,
    user_text: &str,
) -> serde_json::Value {
    let mut body = serde_json::json!({
        "model": model,
        "messages": [
            {"role": "system", "content": system_prompt},
            {"role": "user", "content": user_text}
        ],
    });
    // Tidying up a sentence needs no reasoning, which would only add seconds.
    if provider.eq_ignore_ascii_case("openai") && model.starts_with("gpt-6") {
        body["reasoning_effort"] = "none".into();
    }
    if provider.eq_ignore_ascii_case("deepseek") {
        body["thinking"] = serde_json::json!({"type": "disabled"});
    }
    body
}

async fn send(
    request: reqwest::RequestBuilder,
    provider: &str,
) -> Result<serde_json::Value, String> {
    let resp = request
        .send()
        .await
        .map_err(|e| format!("{} request failed: {}", provider, e))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(format!(
            "{} formatting failed ({}): {}",
            provider, status, text
        ));
    }

    resp.json()
        .await
        .map_err(|e| format!("Failed to parse {} response: {}", provider, e))
}

/// An empty or cut-off answer is an error, so the caller keeps the words that were spoken.
pub(super) fn finished_text(text: Option<&str>, cut_off: bool) -> Result<String, String> {
    if cut_off {
        return Err("The AI answer was cut off".to_string());
    }
    match text.map(str::trim) {
        Some(text) if !text.is_empty() => Ok(text.to_string()),
        _ => Err("The AI answer was empty".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gemini_url_names_the_model_once() {
        let expected = "https://x/v1beta/models/gemini-3.5-flash-lite:generateContent";
        for model in ["gemini-3.5-flash-lite", "models/gemini-3.5-flash-lite"] {
            assert_eq!(gemini_url("https://x/v1beta", model), expected);
        }
    }

    #[test]
    fn unfinished_answers_are_errors() {
        assert_eq!(finished_text(Some(" Hi. "), false), Ok("Hi.".to_string()));
        assert!(finished_text(Some("Hi and"), true).is_err());
        assert!(finished_text(Some("  "), false).is_err());
        assert!(finished_text(None, false).is_err());
    }
}
