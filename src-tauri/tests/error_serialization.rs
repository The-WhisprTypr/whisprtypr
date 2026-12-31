use serde_json;
use whisprtypr_lib::license::{LicenseError, LicenseStatus};
use whisprtypr_lib::CommandError;

/// The interface shows these word for word.
#[test]
fn license_errors_reach_the_user_as_plain_sentences() {
    for error in [
        LicenseError::NotActivated,
        LicenseError::NotFound,
        LicenseError::LimitReached(Some(3)),
        LicenseError::Ended(LicenseStatus::Expired),
        LicenseError::NoAnswer,
        LicenseError::NotSaved,
    ] {
        let sentence = error.to_string();
        let sent = serde_json::to_string(&CommandError::from(error)).unwrap();
        assert_eq!(sent, serde_json::to_string(&sentence).unwrap());
        assert!(sentence.ends_with('.') && !sentence.contains("HTTP"));
    }
}

#[test]
fn test_other_errors_serialize_normally() {
    let err = CommandError::Recording("Device missing".to_string());
    let serialized = serde_json::to_string(&err).unwrap();
    assert_eq!(serialized, "\"Recording error: Device missing\"");

    let err = CommandError::Transcription("No model loaded".to_string());
    let serialized = serde_json::to_string(&err).unwrap();
    assert_eq!(serialized, "\"Transcription error: No model loaded\"");
}
