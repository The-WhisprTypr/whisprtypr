use serde::{Deserialize, Serialize};

pub const DEFAULT_GEMINI_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";
pub const DEFAULT_ANTHROPIC_BASE_URL: &str = "https://api.anthropic.com/v1";
pub const DEFAULT_OPENAI_BASE_URL: &str = "https://api.openai.com/v1";
pub const DEFAULT_DEEPSEEK_BASE_URL: &str = "https://api.deepseek.com/v1";

pub const AI_FORMATTING_PROVIDER_IDS: &[&str] =
    &[local::PROVIDER_ID, codex::PROVIDER_ID, "gemini", "anthropic", "openai", "deepseek", "custom"];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiFormattingProviderInfo {
    pub id: String,
    pub name: String,
    pub configured: bool,
    pub masked_key: String,
    pub base_url: Option<String>,
    pub custom_model: Option<String>,
}

pub mod codex;
pub mod local;
pub mod types;
pub use types::*;

pub mod formatting;
pub use formatting::{build_formatting_prompt, format_text_with_ai, test_ai_provider_connection};

pub fn default_base_url_for_provider(provider: &str) -> &str {
    match provider.to_lowercase().as_str() {
        "openai" => DEFAULT_OPENAI_BASE_URL,
        "deepseek" => DEFAULT_DEEPSEEK_BASE_URL,
        "anthropic" => DEFAULT_ANTHROPIC_BASE_URL,
        "gemini" => DEFAULT_GEMINI_BASE_URL,
        _ => "http://localhost:8000/v1",
    }
}

pub fn default_model_for_provider(provider: &str) -> &'static str {
    match provider.to_lowercase().as_str() {
        "openai" => "gpt-6-luna",
        "deepseek" => "deepseek-flash",
        "anthropic" => "claude-haiku-5-5",
        "gemini" => "gemini-3.5-flash-lite",
        _ => "gpt-6-luna",
    }
}

/// The model to use for a request: `model`, or the default when it is empty or has been switched
/// off by its provider (earlier versions of the app saved those names).
pub fn current_model<'a>(provider: &str, model: &'a str) -> &'a str {
    let model = model.trim();
    let retired = match provider.to_lowercase().as_str() {
        "openai" => matches!(model, "gpt-4o-mini" | "gpt-4o"),
        "deepseek" => matches!(model, "deepseek-chat" | "deepseek-reasoner"),
        "anthropic" => model.starts_with("claude-3"),
        "gemini" => {
            let name = model.trim_start_matches("models/");
            name.starts_with("gemini-1") || name.starts_with("gemini-2.0")
        }
        _ => false,
    };
    if model.is_empty() || retired {
        default_model_for_provider(provider)
    } else {
        model
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_retired_models_fall_back_to_the_default() {
        assert_eq!(current_model("openai", "gpt-4o-mini"), "gpt-6-luna");
        assert_eq!(current_model("deepseek", "deepseek-chat"), "deepseek-flash");
        assert_eq!(
            current_model("anthropic", "claude-3-5-sonnet-20241022"),
            "claude-haiku-5-5"
        );
        assert_eq!(
            current_model("gemini", "models/gemini-1.5-flash"),
            "gemini-3.5-flash-lite"
        );
        // A model the user picked, or runs on their own server, is left alone.
        assert_eq!(current_model("openai", "gpt-6-sol"), "gpt-6-sol");
        assert_eq!(current_model("custom", "gpt-4o-mini"), "gpt-4o-mini");
    }

    #[test]
    fn test_default_base_url_for_provider() {
        assert_eq!(
            default_base_url_for_provider("openai"),
            DEFAULT_OPENAI_BASE_URL
        );
        assert_eq!(
            default_base_url_for_provider("deepseek"),
            DEFAULT_DEEPSEEK_BASE_URL
        );
        assert_eq!(
            default_base_url_for_provider("anthropic"),
            DEFAULT_ANTHROPIC_BASE_URL
        );
        assert_eq!(
            default_base_url_for_provider("gemini"),
            DEFAULT_GEMINI_BASE_URL
        );
        assert_eq!(
            default_base_url_for_provider("custom"),
            "http://localhost:8000/v1"
        );
    }

    #[test]
    fn test_formatting_prompt_structure() {
        let prompt = formatting::build_formatting_prompt("Clean the text.", "Hello world");
        assert!(prompt.contains("system"));
        assert!(prompt.contains("user"));
        assert!(prompt.contains("Hello world"));
        assert!(prompt.contains("Clean the text."));
    }
}
