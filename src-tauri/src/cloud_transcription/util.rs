use crate::license::get_device_id;
use crate::security::{decrypt_data, encrypt_data};
use reqwest::Client;
use std::io::Cursor;
use std::time::Duration;

pub fn encode_samples_to_wav(samples: &[f32]) -> Result<Vec<u8>, String> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 16000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut cursor = Cursor::new(Vec::with_capacity(44 + samples.len() * 2));
    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec)
            .map_err(|e| format!("Failed to create in-memory WAV writer: {}", e))?;

        for &sample in samples {
            let clamped = (sample * 32767.0).clamp(-32768.0, 32767.0) as i16;
            writer
                .write_sample(clamped)
                .map_err(|e| format!("Failed to write audio sample: {}", e))?;
        }

        writer
            .finalize()
            .map_err(|e| format!("Failed to finalize in-memory WAV: {}", e))?;
    }

    Ok(cursor.into_inner())
}

pub fn encrypt_api_key(api_key: &str) -> Result<String, String> {
    if api_key.trim().is_empty() {
        return Ok(String::new());
    }
    let device_id = get_device_id();
    let encrypted = encrypt_data(api_key.as_bytes(), &device_id)?;
    Ok(hex::encode(encrypted))
}

/// The plain API key, or an empty string when there is none that can be read.
pub fn decrypt_api_key(stored_key: &str) -> String {
    let trimmed = stored_key.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    // Only encrypted keys are hex and long enough for salt, nonce and tag.
    let encrypted = match hex::decode(trimmed) {
        Ok(bytes) if bytes.len() >= 44 => bytes,
        _ => return trimmed.to_string(),
    };

    match decrypt_data(&encrypted, &get_device_id())
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
    {
        Some(key) => key,
        None => {
            // Never send the encrypted text to a provider as if it were the key.
            log::warn!("A stored API key could not be decrypted; it has to be entered again");
            String::new()
        }
    }
}

pub fn mask_key(key: &str) -> String {
    let key = key.trim();
    if key.is_empty() {
        return String::new();
    }
    match crate::security::secret_ends(key) {
        Some((start, end)) => format!("{}••••{}", start, end),
        None => "••••••••".to_string(),
    }
}

pub fn parse_cloud_model_id(model_id: &str) -> Option<(&str, &str)> {
    let (provider, model) = model_id.strip_prefix("cloud:")?.split_once(':')?;
    Some((provider, current_transcription_model(provider, model)))
}

/// Replacement for transcription models that their provider has switched off.
fn current_transcription_model<'a>(provider: &str, model: &'a str) -> &'a str {
    match (provider, model) {
        ("groq", "distil-whisper-large-v3-en") => "whisper-large-v3-turbo",
        // "voxtral-mini" was never a valid API name.
        ("mistral", "voxtral-mini") => "voxtral-mini-latest",
        _ => model,
    }
}

/// Seconds to wait for a transcription: a minute plus time to upload the audio on a slow line.
pub fn upload_timeout_secs(bytes: usize) -> u64 {
    60 + bytes as u64 / 100_000
}

pub fn build_http_client(timeout_secs: u64) -> Result<Client, String> {
    Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_samples_to_wav() {
        let samples = vec![0.0, 0.5, -0.5, 1.0, -1.0];
        let result = encode_samples_to_wav(&samples);
        assert!(result.is_ok());
        let wav = result.unwrap();
        assert!(wav.len() > 44);
        assert_eq!(&wav[0..4], b"RIFF");
    }

    #[test]
    fn test_mask_key() {
        assert_eq!(mask_key("short"), "••••••••");
        assert_eq!(mask_key(""), "");
        let long_key = "abcdefghijklmnopqrstuvwxyz123456";
        let masked = mask_key(long_key);
        assert!(masked.starts_with("abcd"));
        assert!(masked.ends_with("3456"));
        assert!(masked.contains("•"));
    }

    #[test]
    fn test_encrypt_decrypt_api_key_roundtrip() {
        let api_key = "sk-test-key-12345";
        let encrypted = encrypt_api_key(api_key).unwrap();
        assert!(!encrypted.is_empty());
        assert_ne!(encrypted, api_key);
        let decrypted = decrypt_api_key(&encrypted);
        assert_eq!(decrypted, api_key);
    }

    #[test]
    fn test_unreadable_api_key_is_not_passed_on() {
        let other_device = hex::encode(encrypt_data(b"sk-secret", "another-device").unwrap());
        assert_eq!(decrypt_api_key(&other_device), "");
        // Keys saved before encryption was added are still plain text.
        assert_eq!(decrypt_api_key("sk-plain"), "sk-plain");
    }

    #[test]
    fn test_retired_models_are_replaced() {
        assert_eq!(
            parse_cloud_model_id("cloud:groq:distil-whisper-large-v3-en"),
            Some(("groq", "whisper-large-v3-turbo"))
        );
        assert_eq!(
            parse_cloud_model_id("cloud:deepgram:nova-3"),
            Some(("deepgram", "nova-3"))
        );
        assert_eq!(parse_cloud_model_id("base"), None);
    }

    #[test]
    fn test_mask_key_with_non_latin_text() {
        assert_eq!(mask_key("চাবিচাবিচাবি"), "চাবি••••চাবি");
    }

    #[test]
    fn test_encrypt_decrypt_api_key_empty() {
        let encrypted = encrypt_api_key("").unwrap();
        assert!(encrypted.is_empty());
        let decrypted = decrypt_api_key("");
        assert!(decrypted.is_empty());
    }

    #[test]
    fn test_encrypt_decrypt_api_key_wrong_key() {
        let api_key = "sk-test-key-12345";
        let encrypted = encrypt_api_key(api_key).unwrap();
        let wrong_key = "sk-wrong-key-67890";
        let encrypted_wrong = encrypt_api_key(wrong_key).unwrap();
        let decrypted = decrypt_api_key(&encrypted_wrong);
        assert_ne!(decrypted, api_key);
    }

    #[test]
    fn test_encrypt_api_key_deterministic() {
        let key = "sk-deterministic-test";
        let enc1 = encrypt_api_key(key).unwrap();
        let enc2 = encrypt_api_key(key).unwrap();
        assert_eq!(decrypt_api_key(&enc1), key);
        assert_eq!(decrypt_api_key(&enc2), key);
    }
}
