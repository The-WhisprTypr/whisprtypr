use crate::{
    database::{Database, LicenseData},
    license::{device::get_device_label, trial, Access, License, LicenseError, LicenseManager, Plan},
    CommandError, CommandResult, DbState, LicenseManagerState, TextInjectorState,
};
use tauri::State;

/// What the License page shows. The full key never reaches the interface.
#[derive(Debug, Default, serde::Serialize)]
pub struct LicenseResponse {
    /// active, trial, trial_expired, not_activated, unconfirmed, expired, disabled, revoked
    status: String,
    plan: Option<Plan>,
    license_key: Option<String>,
    customer_email: Option<String>,
    expires_at: Option<String>,
    checked_at: Option<String>,
    devices_used: Option<u32>,
    device_limit: Option<u32>,
    trial_days_remaining: Option<i64>,
    device_label: String,
}

impl From<License> for LicenseResponse {
    fn from(license: License) -> Self {
        Self {
            status: "active".to_string(),
            plan: Some(license.plan()),
            license_key: Some(crate::security::mask_license_key(&license.key)),
            customer_email: license.email,
            expires_at: license.expires_at,
            checked_at: Some(license.checked_at),
            devices_used: license.devices_used,
            device_limit: license.device_limit,
            trial_days_remaining: None,
            device_label: get_device_label(),
        }
    }
}

fn describe(db: &Database, manager: &LicenseManager) -> CommandResult<LicenseResponse> {
    if let Some(license) = manager.current() {
        return Ok(license.into());
    }
    let stored: LicenseData = db.get_license().map_err(CommandError::Database)?;
    let (status, days) = match manager.access(db) {
        Access::Trial(days) => ("trial", Some(days)),
        // A licence is stored, but nobody has confirmed it for too long.
        _ if stored.is_activated => ("unconfirmed", None),
        _ if matches!(stored.status.as_str(), "expired" | "disabled" | "revoked") => {
            (stored.status.as_str(), None)
        }
        Access::TrialOver => ("trial_expired", Some(0)),
        _ => ("not_activated", None),
    };
    Ok(LicenseResponse {
        status: status.to_string(),
        license_key: stored.license_key.as_deref().map(crate::security::mask_license_key),
        trial_days_remaining: days,
        device_label: get_device_label(),
        ..Default::default()
    })
}

#[tauri::command]
pub async fn get_license(
    db: State<'_, DbState>,
    license_manager: State<'_, LicenseManagerState>,
) -> CommandResult<LicenseResponse> {
    // Confirms a licence whose file was lost, if there is one. The page shows the outcome.
    let _ = license_manager.0.ensure(&db.0).await;
    describe(&db.0, &license_manager.0)
}

#[tauri::command]
pub async fn activate_license(
    db: State<'_, DbState>,
    license_manager: State<'_, LicenseManagerState>,
    license_key: String,
) -> CommandResult<LicenseResponse> {
    Ok(license_manager.0.activate(&db.0, &license_key).await?.into())
}

/// Ask the shop now instead of at the next background check.
#[tauri::command]
pub async fn check_license(
    db: State<'_, DbState>,
    license_manager: State<'_, LicenseManagerState>,
) -> CommandResult<LicenseResponse> {
    match license_manager.0.check(&db.0).await {
        Err(e @ LicenseError::NoAnswer) => Err(e.into()),
        // What the shop said is stored now, and the page shows it.
        _ => describe(&db.0, &license_manager.0),
    }
}

#[tauri::command]
pub async fn deactivate_license(
    db: State<'_, DbState>,
    license_manager: State<'_, LicenseManagerState>,
) -> CommandResult<()> {
    Ok(license_manager.0.deactivate(&db.0).await?)
}

/// Copy the full licence key. The interface only ever gets the masked one.
#[tauri::command]
pub fn copy_license_key(
    db: State<DbState>,
    injector: State<TextInjectorState>,
) -> CommandResult<()> {
    let key = db
        .0
        .get_license()
        .map_err(CommandError::Database)?
        .license_key
        .ok_or(LicenseError::NotActivated)?;
    injector
        .0
        .lock()
        .unwrap()
        .copy_text(&key)
        .map_err(CommandError::TextInjection)
}

#[tauri::command]
pub fn start_trial(
    db: State<DbState>,
    license_manager: State<LicenseManagerState>,
) -> CommandResult<LicenseResponse> {
    if license_manager.0.current().is_none() {
        trial::start(&db.0)?;
    }
    describe(&db.0, &license_manager.0)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccessResponse {
    can_use: bool,
    reason: &'static str,
    days_remaining: Option<i64>,
}

/// Whether this computer has Pro, and why.
#[tauri::command]
pub async fn can_use_app(
    db: State<'_, DbState>,
    license_manager: State<'_, LicenseManagerState>,
) -> CommandResult<AccessResponse> {
    let _ = license_manager.0.ensure(&db.0).await;
    let access = license_manager.0.access(&db.0);
    let (reason, days_remaining) = match access {
        Access::Licensed => ("licensed", None),
        Access::Trial(days) => ("trial", Some(days)),
        Access::TrialOver => ("trial_expired", Some(0)),
        Access::Free => ("no_license", None),
    };
    Ok(AccessResponse { can_use: access.is_pro(), reason, days_remaining })
}
