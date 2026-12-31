use log::{debug, info, warn};
use std::sync::Mutex;

use crate::license::device::{
    calculate_integrity_hash, decrypt_data, encrypt_data, get_cache_dir, get_cache_path,
    get_device_id,
};
use crate::license::models::{CachedLicense, CACHE_VERSION};

pub fn store_cache(cache: &CachedLicense) -> Result<(), String> {
    let cache_dir = get_cache_dir().ok_or("Failed to get cache directory")?;

    std::fs::create_dir_all(&cache_dir)
        .map_err(|e| format!("Failed to create cache directory: {}", e))?;

    let cache_path = get_cache_path().ok_or("Failed to get cache path")?;

    let mut cache_with_hash = cache.clone();
    cache_with_hash.integrity_hash = calculate_integrity_hash(cache);
    cache_with_hash.cache_version = CACHE_VERSION;

    let json = serde_json::to_string(&cache_with_hash)
        .map_err(|e| format!("Failed to serialize cache: {}", e))?;

    let encrypted =
        encrypt_data(json.as_bytes()).map_err(|e| format!("Failed to encrypt cache: {}", e))?;

    std::fs::write(&cache_path, encrypted).map_err(|e| format!("Failed to write cache: {}", e))?;

    debug!("License cache stored successfully");
    Ok(())
}

/// Last decrypted cache file. Deriving the key is slow on purpose (Argon2), and the licence is
/// checked several times for every dictation.
static LAST_LOADED: Mutex<Option<(Vec<u8>, CachedLicense)>> = Mutex::new(None);

pub fn load_cache() -> Option<CachedLicense> {
    let encrypted = std::fs::read(get_cache_path()?).ok()?;

    let mut last = LAST_LOADED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((bytes, cache)) = last.as_ref() {
        if *bytes == encrypted {
            return Some(cache.clone());
        }
    }

    let cache = decode_cache(&encrypted)?;
    *last = Some((encrypted, cache.clone()));
    Some(cache)
}

fn decode_cache(encrypted: &[u8]) -> Option<CachedLicense> {
    let decrypted = decrypt_data(encrypted).ok()?;
    let json = String::from_utf8(decrypted).ok()?;
    let cache: CachedLicense = serde_json::from_str(&json).ok()?;

    let expected_hash = calculate_integrity_hash(&cache);
    if cache.integrity_hash != expected_hash {
        warn!("License cache integrity check failed - possible tampering");
        return None;
    }

    if cache.device_id != get_device_id() {
        warn!("License cache device mismatch");
        return None;
    }

    if cache.cache_version != CACHE_VERSION {
        warn!("License cache version mismatch");
        return None;
    }

    debug!("License cache loaded successfully");
    Some(cache)
}

pub fn clear_cache() -> Result<(), String> {
    if let Some(path) = get_cache_path() {
        if path.exists() {
            std::fs::remove_file(&path).map_err(|e| format!("Failed to delete cache: {}", e))?;
        }
    }
    info!("License cache cleared");
    Ok(())
}
