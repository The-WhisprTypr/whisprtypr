pub mod crypto;
pub use crypto::decrypt_data;
pub use crypto::encrypt_data;

/// First and last four characters of a secret, or `None` when it is too short to show any.
pub fn secret_ends(secret: &str) -> Option<(String, String)> {
    let chars: Vec<char> = secret.chars().collect();
    if chars.len() <= 8 {
        return None;
    }
    Some((
        chars[..4].iter().collect(),
        chars[chars.len() - 4..].iter().collect(),
    ))
}

pub fn mask_license_key(key: &str) -> String {
    match secret_ends(key) {
        Some((start, end)) => format!("{}****{}", start, end),
        None => "****".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::crypto;
    use super::mask_license_key;

    #[test]
    fn test_encryption_decryption_roundtrip() {
        let device_id = "test-device-456";
        let original_data = b"Hello, Whisprtypr Secure Data!";

        let encrypted = crypto::encrypt_data(original_data, device_id).unwrap();
        assert_ne!(encrypted, original_data);
        assert!(encrypted.len() > original_data.len());

        let decrypted = crypto::decrypt_data(&encrypted, device_id).unwrap();
        assert_eq!(decrypted, original_data);
    }

    #[test]
    fn test_encryption_uses_random_salt() {
        let device_id = "test-device-456";
        let original_data = b"Hello, Whisprtypr Secure Data!";

        let first = crypto::encrypt_data(original_data, device_id).unwrap();
        let second = crypto::encrypt_data(original_data, device_id).unwrap();
        assert_ne!(first, second);
        assert_eq!(crypto::decrypt_data(&first, device_id).unwrap(), original_data);
        assert_eq!(crypto::decrypt_data(&second, device_id).unwrap(), original_data);
    }

    #[test]
    fn test_decryption_with_wrong_device_id() {
        let data = b"Secret message";
        let encrypted = crypto::encrypt_data(data, "device-1").unwrap();
        let result = crypto::decrypt_data(&encrypted, "device-2");
        assert!(result.is_err());
    }

    #[test]
    fn test_decryption_invalid_data() {
        let result = crypto::decrypt_data(b"too-short", "test");
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), "Invalid encrypted data: too short");
    }

    #[test]
    fn test_mask_license_key() {
        assert_eq!(mask_license_key("123"), "****");
        assert_eq!(mask_license_key("12345678"), "****");
        assert_eq!(mask_license_key("1234-5678-9012"), "1234****9012");
        assert_eq!(mask_license_key("ABCDE-KEY-ABC-DEF"), "ABCD****-DEF");
        // Pasted with a stray non-Latin character: used to crash the app at every start.
        assert_eq!(mask_license_key("কী১২৩৪৫৬৭৮৯"), "কী১২****৬৭৮৯");
    }
}