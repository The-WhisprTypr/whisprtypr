use log::warn;
use std::sync::Mutex;

use super::device::{
    calculate_integrity_hash, decrypt_data, encrypt_data, get_cache_dir, get_cache_path,
    get_device_id,
};
use super::types::{License, LicenseError};

const VERSION: i32 = 3;

pub fn save(license: &License) -> Result<(), LicenseError> {
    write(license).map_err(|e| {
        warn!("The licence could not be stored: {}", e);
        LicenseError::NotSaved
    })
}

fn write(license: &License) -> Result<(), String> {
    let dir = get_cache_dir().ok_or("no folder for app data")?;
    let path = get_cache_path().ok_or("no folder for app data")?;
    let mut license = license.clone();
    license.integrity_hash = calculate_integrity_hash(&license);
    license.cache_version = VERSION;
    let json = serde_json::to_string(&license).map_err(|e| e.to_string())?;
    let encrypted = encrypt_data(json.as_bytes())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // Rename into place, so that a crash can never leave half a licence behind.
    let temporary = path.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&temporary, encrypted).map_err(|e| e.to_string())?;
    std::fs::rename(&temporary, &path).map_err(|e| e.to_string())
}

/// The last file that was decrypted. Deriving the key is slow on purpose (Argon2), and the licence
/// is looked at several times for every dictation.
static LAST: Mutex<Option<(Vec<u8>, License)>> = Mutex::new(None);

pub fn load() -> Option<License> {
    let encrypted = std::fs::read(get_cache_path()?).ok()?;
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((bytes, license)) = last.as_ref() {
        if *bytes == encrypted {
            return Some(license.clone());
        }
    }
    let license = decode(&encrypted)?;
    *last = Some((encrypted, license.clone()));
    Some(license)
}

fn decode(encrypted: &[u8]) -> Option<License> {
    let license: License = serde_json::from_slice(&decrypt_data(encrypted).ok()?).ok()?;
    if license.integrity_hash != calculate_integrity_hash(&license)
        || license.device_id != get_device_id()
        || license.cache_version != VERSION
    {
        warn!("The stored licence was changed or belongs to another computer");
        return None;
    }
    Some(license)
}

pub fn clear_cache() -> Result<(), String> {
    match get_cache_path().map(std::fs::remove_file) {
        Some(Err(e)) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}
