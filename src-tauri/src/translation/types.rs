use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct TranslationRequest {
    pub q: String,
    pub langpair: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct TranslationResponse {
    #[serde(rename = "responseData")]
    pub response_data: ResponseData,
    /// Sent as a number or as text, depending on the outcome.
    #[serde(rename = "responseStatus", default)]
    pub response_status: serde_json::Value,
}

impl TranslationResponse {
    pub fn is_ok(&self) -> bool {
        let status = match &self.response_status {
            serde_json::Value::Number(n) => n.as_u64(),
            serde_json::Value::String(s) => s.parse().ok(),
            _ => Some(200),
        };
        status == Some(200) && !self.response_data.translated_text.starts_with("MYMEMORY WARNING")
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct ResponseData {
    #[serde(rename = "translatedText")]
    pub translated_text: String,
}
