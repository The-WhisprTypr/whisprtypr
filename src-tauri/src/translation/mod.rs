pub mod local;
pub mod sentences;
pub mod types;

use crate::translation::types::TranslationRequest;
use crate::translation::types::TranslationResponse;
use reqwest::Client;

const MYMEMORY_API_URL: &str = "https://api.mymemory.translated.net/get";

/// Languages whose sentences follow each other without a space.
pub fn writes_without_spaces(language: &str) -> bool {
    matches!(language, "zh" | "yue" | "ja" | "th" | "lo" | "km" | "my" | "bo")
}

/// MyMemory refuses anything over 500 bytes per request.
const MAX_REQUEST_BYTES: usize = 480;

pub async fn translate(
    client: &Client,
    text: &str,
    source: &str,
    target: &str,
    api_key: Option<&str>,
) -> Result<String, String> {
    translate_at(MYMEMORY_API_URL, client, text, source, target, api_key).await
}

async fn translate_at(
    api_url: &str,
    client: &Client,
    text: &str,
    source: &str,
    target: &str,
    api_key: Option<&str>,
) -> Result<String, String> {
    if text.trim().is_empty() {
        return Ok(String::new());
    }

    if source == target {
        return Ok(text.to_string());
    }

    let key = api_key.map(str::trim).filter(|k| !k.is_empty());
    let mut lines = Vec::new();
    for line in text.lines() {
        let mut translated = Vec::new();
        for part in split_text(line, MAX_REQUEST_BYTES) {
            let request = TranslationRequest {
                q: part.to_string(),
                langpair: format!("{}|{}", source, target),
                key: key.map(str::to_string),
            };
            translated.push(send(api_url, client, &request).await?);
        }
        lines.push(translated.join(" "));
    }

    Ok(lines.join("\n"))
}

async fn send(
    api_url: &str,
    client: &Client,
    request: &TranslationRequest,
) -> Result<String, String> {
    let response = client
        .get(api_url)
        .query(request)
        .send()
        .await
        .map_err(|e| format!("Translation request failed: {}", e.without_url()))?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        return Err(format!("Translation error {}: {}", status, body));
    }

    let result: TranslationResponse = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse translation response: {}", e.without_url()))?;

    // MyMemory reports problems with HTTP 200 and the error message in place of the translation.
    if !result.is_ok() {
        return Err(format!(
            "Translation failed: {}",
            result.response_data.translated_text
        ));
    }

    Ok(result.response_data.translated_text)
}

/// Split a line into pieces of at most `max_bytes`, preferably after a sentence, else after a
/// word, never inside a character.
fn split_text(text: &str, max_bytes: usize) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut rest = text.trim();
    while rest.len() > max_bytes {
        let mut limit = max_bytes;
        while !rest.is_char_boundary(limit) {
            limit -= 1;
        }
        let window = &rest[..limit];
        let cut = window
            .char_indices()
            .rfind(|(_, c)| matches!(c, '.' | '!' | '?' | '\u{0964}' | '\u{3002}'))
            .map(|(i, c)| i + c.len_utf8())
            // A very short first sentence would only cost extra requests.
            .filter(|cut| *cut >= max_bytes / 4)
            .or_else(|| window.rfind(char::is_whitespace))
            .filter(|cut| *cut > 0)
            .unwrap_or(limit);
        parts.push(rest[..cut].trim());
        rest = rest[cut..].trim_start();
    }
    if !rest.is_empty() {
        parts.push(rest);
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;
    use httpmock::prelude::*;
    use serde_json::json;

    #[test]
    fn long_text_is_split_between_sentences_and_nothing_is_lost() {
        let sentence = "আমি আজ বাজারে গিয়েছিলাম এবং অনেক কিছু কিনেছি। ";
        let text = sentence.repeat(12);
        let parts = split_text(&text, 480);
        assert!(parts.len() > 1);
        assert!(parts.iter().all(|p| p.len() <= 480 && p.ends_with('\u{0964}')));
        assert_eq!(parts.join(" "), text.trim());

        let word = "a".repeat(1000);
        assert_eq!(split_text(&word, 480).concat(), word);
        assert_eq!(split_text("short", 480), vec!["short"]);
    }

    #[tokio::test]
    async fn service_errors_are_not_pasted_as_a_translation() {
        let server = MockServer::start();
        server.mock(|when, then| {
            when.path("/get");
            then.status(200).json_body(json!({
                "responseData": {"translatedText": "MYMEMORY WARNING: YOU USED ALL AVAILABLE FREE TRANSLATIONS FOR TODAY."},
                "responseStatus": 429
            }));
        });
        let result = translate_at(&server.url("/get"), &Client::new(), "hello", "en", "es", None).await;
        assert!(result.unwrap_err().contains("FREE TRANSLATIONS"));
    }

    #[tokio::test]
    async fn every_part_is_translated_in_order() {
        let server = MockServer::start();
        let mock = server.mock(|when, then| {
            when.path("/get").query_param("langpair", "en|es");
            then.status(200).json_body(json!({
                "responseData": {"translatedText": "parte"},
                "responseStatus": "200"
            }));
        });
        let text = "This is one sentence of the dictation. ".repeat(20);
        let result = translate_at(&server.url("/get"), &Client::new(), &text, "en", "es", None)
            .await
            .unwrap();
        assert_eq!(mock.hits(), 2);
        assert_eq!(result, "parte parte");
    }
}
