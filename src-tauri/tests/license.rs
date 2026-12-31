//! Whole customer stories, against small copies of Creem and Polar that keep to their rules.
use chrono::{Duration, Utc};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};
use whisprtypr_lib::database::{Database, LicenseData};
use whisprtypr_lib::license::{
    clear_cache, creem, store, trial, trial::Trial, Access, LicenseError, LicenseManager, LicenseStatus, Plan,
};

/// All tests share the one licence file of this computer, so they take turns.
static TURN: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

struct Key {
    product: &'static str,
    status: &'static str,
    limit: Option<u32>,
    instances: Vec<(String, bool)>,
}

#[derive(Default)]
struct Shop {
    keys: HashMap<String, Key>,
    /// "Let apps check keys without an API key" is off.
    switched_off: bool,
    /// Answer everything with this instead.
    trouble: Option<(u16, &'static str)>,
    calls: Vec<String>,
}

impl Shop {
    fn used(key: &Key) -> u32 {
        key.instances.iter().filter(|i| i.1).count() as u32
    }

    /// https://docs.creem.io/features/addons/licenses
    fn creem(&mut self, action: &str, body: &Value) -> (u16, String) {
        self.calls.push(action.to_string());
        if let Some((status, text)) = self.trouble {
            return (status, text.to_string());
        }
        let no = |status: u16, why: &str| {
            (status, json!({ "trace_id": "t", "status": status, "error": "Bad Request", "message": [why], "timestamp": 1 }).to_string())
        };
        let text = body["key"].as_str().unwrap_or_default().to_string();
        let off = self.switched_off;
        let Some(key) = self.keys.get_mut(&text).filter(|_| !off) else {
            return no(404, "License not found");
        };
        let wanted = body["instance_id"].as_str().map(str::to_string);
        let mut shown = None;
        match action {
            "activate" => {
                if key.status == "disabled" || key.status == "expired" {
                    return no(400, "License is not active");
                }
                if key.limit.is_some_and(|l| Self::used(key) >= l) {
                    return no(400, "Activation limit reached");
                }
                assert!(body["instance_name"].is_string());
                // Always a new one, even for the same name.
                shown = Some(key.instances.len());
                key.instances.push((format!("lki_{}", key.instances.len() + 1), true));
                key.status = "active";
            }
            _ => {
                if let Some(id) = &wanted {
                    let Some(at) = key.instances.iter().position(|i| i.0 == *id) else {
                        return no(404, "License instance not found");
                    };
                    if action == "deactivate" {
                        if !key.instances[at].1 {
                            return no(400, "Already deactivated");
                        }
                        key.instances[at].1 = false;
                    }
                    shown = Some(at);
                }
            }
        }
        let instance = shown.map(|at| {
            let (id, on) = &key.instances[at];
            json!({ "id": id, "object": "license-instance", "mode": "prod", "name": "PC", "status": if *on { "active" } else { "deactivated" }, "created_at": "2027-01-01T00:00:00Z" })
        });
        (200, json!({
            "id": "lk_1", "object": "license", "mode": "prod", "store_id": "sto_1", "product_id": key.product, "status": key.status, "key": text,
            "activation": Self::used(key), "activation_limit": key.limit, "expires_at": null, "created_at": "2027-01-01T00:00:00Z", "instance": instance,
        }).to_string())
    }

    fn polar(&mut self, action: &str, body: &Value) -> (u16, String) {
        self.calls.push(format!("polar {action}"));
        assert!(body["organization_id"].is_string());
        if body["key"] != "OLD-KEY" {
            return (404, json!({ "error": "ResourceNotFound", "detail": "Not found" }).to_string());
        }
        let key = json!({ "id": "p1", "organization_id": "o", "customer_id": "c", "customer": { "id": "c", "email": "old@customer.test", "name": null },
            "benefit_id": "ben", "key": "OLD-KEY", "display_key": "****", "status": "granted", "limit_activations": 3, "usage": 0, "limit_usage": null, "validations": 1, "last_validated_at": null, "expires_at": null });
        match action {
            "activate" => (200, json!({ "id": "act_1", "license_key_id": "p1", "label": "PC", "created_at": "2026-10-01T00:00:00Z", "license_key": key }).to_string()),
            "validate" => (200, key.to_string()),
            _ => (204, String::new()),
        }
    }
}

fn open(shop: Shop) -> (LicenseManager, Arc<Mutex<Shop>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let shop = Arc::new(Mutex::new(shop));
    let inside = shop.clone();
    std::thread::spawn(move || {
        for socket in listener.incoming() {
            let mut socket = socket.unwrap();
            let (mut request, mut chunk) = (Vec::new(), [0u8; 4096]);
            let (path, body) = loop {
                let n = socket.read(&mut chunk).unwrap();
                request.extend_from_slice(&chunk[..n]);
                let text = String::from_utf8_lossy(&request).to_string();
                let Some((head, body)) = text.split_once("\r\n\r\n") else { continue };
                let length: usize = head.lines().find_map(|l| l.to_lowercase().strip_prefix("content-length: ").map(|v| v.trim().parse().unwrap())).unwrap_or(0);
                if body.len() >= length {
                    break (head.split(' ').nth(1).unwrap().to_string(), body.to_string());
                }
            };
            let body: Value = serde_json::from_str(&body).unwrap();
            let mut parts = path.trim_start_matches('/').split('/');
            let (who, action) = (parts.next().unwrap(), parts.next().unwrap());
            let (status, answer) = {
                let mut shop = inside.lock().unwrap();
                if who == "creem" { shop.creem(action, &body) } else { shop.polar(action, &body) }
            };
            let _ = write!(socket, "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}", answer.len());
        }
    });
    (LicenseManager::with_servers(&format!("{base}/creem"), &format!("{base}/polar")), shop)
}

fn with_key(key: &str, product: &'static str, limit: u32) -> Shop {
    let mut shop = Shop::default();
    shop.keys.insert(key.to_string(), Key { product, status: "inactive", limit: Some(limit), instances: vec![] });
    shop
}
fn database() -> (tempfile::TempDir, Database) {
    let dir = tempfile::tempdir().unwrap();
    let db = Database::new(dir.path().to_path_buf()).unwrap();
    (dir, db)
}
/// As if the shop had last been asked this long ago.
fn age(hours: i64) {
    let mut license = store::load().unwrap();
    license.checked_at = (Utc::now() - Duration::hours(hours)).to_rfc3339();
    store::save(&license).unwrap();
}

#[tokio::test]
async fn bought_used_moved_and_given_back() {
    let _turn = TURN.lock().await;
    clear_cache().unwrap();
    let (_dir, db) = database();
    let (manager, shop) = open(with_key("PRO-KEY", creem::PRO, 3));
    assert_eq!(manager.access(&db), Access::Free);

    // Pasted from a mail, with a line break in it.
    let license = manager.activate(&db, " PRO-\n KEY ").await.unwrap();
    assert_eq!((license.plan(), license.devices_used, license.device_limit), (Plan::Pro, Some(1), Some(3)));
    assert_eq!(manager.access(&db), Access::Licensed);
    assert!(db.get_license().unwrap().is_activated);

    // The same key again on the same computer must not use up a second activation.
    manager.activate(&db, "PRO-KEY").await.unwrap();
    assert_eq!(Shop::used(&shop.lock().unwrap().keys["PRO-KEY"]), 1);

    // Dictating never asks the shop.
    let before = shop.lock().unwrap().calls.len();
    for _ in 0..5 {
        manager.ensure(&db).await.unwrap();
        manager.renew(&db).await;
    }
    assert_eq!(shop.lock().unwrap().calls.len(), before);

    manager.deactivate(&db).await.unwrap();
    assert_eq!(Shop::used(&shop.lock().unwrap().keys["PRO-KEY"]), 0);
    assert_eq!(manager.access(&db), Access::Free);
    assert_eq!(manager.deactivate(&db).await, Err(LicenseError::NotActivated));
}

#[tokio::test]
async fn a_refund_ends_pro_for_good() {
    let _turn = TURN.lock().await;
    clear_cache().unwrap();
    let (_dir, db) = database();
    let (manager, shop) = open(with_key("K", creem::TEAM, 15));
    assert_eq!(manager.activate(&db, "K").await.unwrap().plan(), Plan::Team);

    shop.lock().unwrap().keys.get_mut("K").unwrap().status = "disabled";
    age(13);
    manager.renew(&db).await;
    assert_eq!(manager.access(&db), Access::Free);
    // Not through the back door either: the database only remembers why.
    assert_eq!(manager.ensure(&db).await.unwrap_err(), LicenseError::NotActivated);
    let row = db.get_license().unwrap();
    assert_eq!((row.status.as_str(), row.is_activated), ("disabled", false));
    assert_eq!(manager.activate(&db, "K").await.unwrap_err(), LicenseError::Ended(LicenseStatus::Disabled));
}

#[tokio::test]
async fn freed_from_far_and_entered_again() {
    let _turn = TURN.lock().await;
    clear_cache().unwrap();
    let (_dir, db) = database();
    let (manager, shop) = open(with_key("K", creem::PRO, 1));
    manager.activate(&db, "K").await.unwrap();
    shop.lock().unwrap().keys.get_mut("K").unwrap().instances[0].1 = false;
    assert_eq!(manager.check(&db).await.unwrap_err(), LicenseError::Ended(LicenseStatus::Revoked));
    assert_eq!(manager.access(&db), Access::Free);
    manager.activate(&db, "K").await.unwrap();
    assert_eq!(manager.access(&db), Access::Licensed);
    let _ = clear_cache();
}

#[tokio::test]
async fn keys_that_do_not_work_say_why_and_use_up_nothing() {
    let _turn = TURN.lock().await;
    clear_cache().unwrap();
    let (_dir, db) = database();
    let mut shop = with_key("FULL", creem::PRO, 1);
    shop.keys.get_mut("FULL").unwrap().instances.push(("lki_other".into(), true));
    shop.keys.insert("OTHER-PRODUCT".into(), Key { product: "prod_somebody_else", status: "inactive", limit: Some(5), instances: vec![] });
    shop.keys.insert("ENDED".into(), Key { product: creem::PRO, status: "expired", limit: Some(5), instances: vec![] });
    let (manager, shop) = open(shop);

    assert_eq!(manager.activate(&db, "FULL").await.unwrap_err(), LicenseError::LimitReached(Some(1)));
    assert_eq!(manager.activate(&db, "OTHER-PRODUCT").await.unwrap_err(), LicenseError::NotFound);
    assert_eq!(manager.activate(&db, "ENDED").await.unwrap_err(), LicenseError::Ended(LicenseStatus::Expired));
    assert_eq!(manager.activate(&db, "TYPO").await.unwrap_err(), LicenseError::NotFound);
    assert_eq!(manager.activate(&db, "  ").await.unwrap_err(), LicenseError::NotFound);
    assert!(!shop.lock().unwrap().calls.iter().any(|c| c == "activate"));
    assert_eq!(manager.access(&db), Access::Free);
}

#[tokio::test]
async fn trouble_at_the_shop_never_takes_a_licence_away() {
    let _turn = TURN.lock().await;
    clear_cache().unwrap();
    let (_dir, db) = database();
    let (manager, shop) = open(with_key("K", creem::PRO, 3));
    manager.activate(&db, "K").await.unwrap();

    for trouble in [(500, "{}"), (429, "{\"status\":429}"), (502, "<html>Bad gateway</html>"), (404, "<html>Log in to the hotel Wi-Fi</html>"), (200, "<html>Welcome</html>")] {
        shop.lock().unwrap().trouble = Some(trouble);
        assert!(manager.check(&db).await.is_ok(), "{trouble:?}");
        assert_eq!(manager.deactivate(&db).await, Err(LicenseError::NoAnswer), "{trouble:?}");
        assert_eq!(manager.access(&db), Access::Licensed);
    }
    shop.lock().unwrap().trouble = None;
    // The switch in the dashboard is turned off by mistake: every key is a 404 now.
    shop.lock().unwrap().switched_off = true;
    assert!(manager.check(&db).await.is_ok());
    assert!(manager.activate(&db, "K").await.is_ok());

    // After thirty days without a good answer it stops, and one good answer brings it back.
    age(30 * 24);
    assert_eq!(manager.access(&db), Access::Free);
    assert!(manager.ensure(&db).await.is_err());
    let calls = shop.lock().unwrap().calls.len();
    assert_eq!(manager.ensure(&db).await.unwrap_err(), LicenseError::NoAnswer);
    assert_eq!(shop.lock().unwrap().calls.len(), calls, "dictating must not wait for the shop every time");
    shop.lock().unwrap().switched_off = false;
    manager.renew(&db).await;
    assert_eq!(manager.access(&db), Access::Licensed);
    let _ = clear_cache();
}

#[tokio::test]
async fn a_lost_file_is_restored_and_an_edited_database_is_not_enough() {
    let _turn = TURN.lock().await;
    clear_cache().unwrap();
    let (_dir, db) = database();
    let (manager, shop) = open(with_key("K", creem::PRO, 3));
    manager.activate(&db, "K").await.unwrap();
    clear_cache().unwrap();
    assert_eq!(manager.access(&db), Access::Free);
    manager.ensure(&db).await.unwrap();
    assert_eq!(manager.access(&db), Access::Licensed);
    assert_eq!(Shop::used(&shop.lock().unwrap().keys["K"]), 1);

    clear_cache().unwrap();
    let (_dir, db) = database();
    db.save_license(&LicenseData {
        license_key: Some("INVENTED".into()), activation_id: Some("creem:invented".into()), status: "active".into(), is_activated: true,
        last_validated_at: Some(Utc::now().to_rfc3339()), ..LicenseData::default()
    }).unwrap();
    assert_eq!(manager.access(&db), Access::Free);
    let (manager, _) = open(Shop::default());
    assert!(manager.ensure(&db).await.is_err());
    assert_eq!(manager.access(&db), Access::Free);
}

#[tokio::test]
async fn keys_from_polar_keep_working() {
    let _turn = TURN.lock().await;
    clear_cache().unwrap();
    let (_dir, db) = database();
    let (manager, shop) = open(with_key("NEW-KEY", creem::TEAM, 15));
    let old = manager.activate(&db, "OLD-KEY").await.unwrap();
    assert_eq!((old.activation_id.as_str(), old.plan(), old.email.as_deref()), ("act_1", Plan::Pro, Some("old@customer.test")));
    age(13);
    manager.renew(&db).await;
    assert!(store::load().unwrap().age_hours() < 1);
    // Creem being down must not lock out somebody with an old key, nor call a new key unknown.
    shop.lock().unwrap().trouble = Some((503, "{}"));
    assert_eq!(manager.activate(&db, "NEW-KEY").await.unwrap_err(), LicenseError::NoAnswer);
    assert_eq!(manager.access(&db), Access::Licensed);
    shop.lock().unwrap().trouble = None;
    // Changing to a new key frees the old one.
    assert_eq!(manager.activate(&db, "NEW-KEY").await.unwrap().plan(), Plan::Team);
    assert_eq!(shop.lock().unwrap().calls.last().unwrap(), "polar deactivate");
    let _ = clear_cache();
}

#[tokio::test]
async fn one_trial_per_computer_also_after_a_licence() {
    let _turn = TURN.lock().await;
    clear_cache().unwrap();
    let (_dir, db) = database();
    let (manager, _shop) = open(with_key("K", creem::PRO, 3));
    trial::start(&db).unwrap();
    assert_eq!(manager.access(&db), Access::Trial(7));
    trial::start(&db).unwrap();

    manager.activate(&db, "K").await.unwrap();
    manager.deactivate(&db).await.unwrap();
    assert_eq!(manager.access(&db), Access::Trial(7), "the days that were left");

    let row = db.get_license().unwrap();
    let day = |days: i64| trial::trial_at(&row, Utc::now() + Duration::days(days));
    assert_eq!((day(1), day(6), day(7)), (Trial::Running(6), Trial::Running(1), Trial::Over));
    assert_eq!(day(-1), Trial::Over, "a clock that was turned back");

    let later = LicenseData { trial_started_at: Some((Utc::now() + Duration::minutes(-1)).to_rfc3339()), ..row.clone() };
    assert_eq!(trial::trial_at(&later, Utc::now()), Trial::Over, "a start date edited by hand");
    db.save_license(&later).unwrap();
    assert!(matches!(trial::start(&db), Err(LicenseError::Trial(_))));
    assert_eq!(manager.access(&db), Access::TrialOver);
}
