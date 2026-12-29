use serde_json::{Map, Value};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

static STORE: Mutex<Option<Store>> = Mutex::new(None);

const BOARD_KEYS: &[&str] = &[
    "fan_mode",
    "fan_curve",
    "fan_custom_kind",
    "fan_rpm",
    "fan_duty",
    "profiles",
    "fan_boot",
    "charge_override",
    "charge_lower",
    "charge_upper",
    "charge_current_limit",
    "charge_current_boot",
    "rgb_profile",
    "keyboard_backup",
];

struct Store {
    path: PathBuf,
    data: Map<String, Value>,
}

fn store_path() -> PathBuf {
    let config = dirs_fallback();
    let mut dir = config.clone();
    dir.push("chrome-ec-control");
    let mut path = dir.clone();
    path.push("settings.json");
    if !path.exists() {
        let mut old = config;
        old.push("chrultrabook-tools");
        old.push("settings.json");
        if old.exists() {
            let _ = fs::create_dir_all(&dir);
            let _ = fs::copy(&old, &path);
        }
    }
    let _ = fs::create_dir_all(&dir);
    path
}

fn dirs_fallback() -> PathBuf {
    if let Some(config) = std::env::var_os("XDG_CONFIG_HOME") {
        return PathBuf::from(config);
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".config");
    }
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata);
    }
    std::env::temp_dir()
}

fn current_board() -> String {
    let name = crate::ec::client::board_name();
    let trimmed = name.trim();
    if trimmed.is_empty() {
        "Unknown".into()
    } else {
        trimmed.to_string()
    }
}

fn is_board_key(key: &str) -> bool {
    BOARD_KEYS.contains(&key)
}

fn value_to_string(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn board_profile_mut<'a>(
    data: &'a mut Map<String, Value>,
    board: &str,
) -> &'a mut Map<String, Value> {
    let boards = data
        .entry("boards".to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    if !boards.is_object() {
        *boards = Value::Object(Map::new());
    }
    let boards = boards.as_object_mut().expect("boards object");
    let profile = boards
        .entry(board.to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    if !profile.is_object() {
        *profile = Value::Object(Map::new());
    }
    profile.as_object_mut().expect("board profile")
}

fn migrate_flat_board_keys(data: &mut Map<String, Value>, board: &str) -> bool {
    let mut moved = Map::new();
    for key in BOARD_KEYS {
        if let Some(value) = data.remove(*key) {
            moved.insert((*key).to_string(), value);
        }
    }
    if moved.is_empty() {
        return false;
    }
    let profile = board_profile_mut(data, board);
    for (key, value) in moved {
        profile.entry(key).or_insert(value);
    }
    true
}

fn get_from(data: &Map<String, Value>, board: &str, key: &str) -> String {
    if is_board_key(key) {
        data.get("boards")
            .and_then(Value::as_object)
            .and_then(|boards| boards.get(board))
            .and_then(Value::as_object)
            .and_then(|profile| profile.get(key))
            .map(value_to_string)
            .unwrap_or_default()
    } else {
        data.get(key).map(value_to_string).unwrap_or_default()
    }
}

fn set_in(data: &mut Map<String, Value>, board: &str, key: &str, value: &str) {
    if is_board_key(key) {
        board_profile_mut(data, board).insert(key.to_string(), Value::String(value.to_string()));
    } else {
        data.insert(key.to_string(), Value::String(value.to_string()));
    }
}

fn remove_in(data: &mut Map<String, Value>, board: &str, key: &str) {
    if is_board_key(key) {
        if let Some(profile) = data
            .get_mut("boards")
            .and_then(Value::as_object_mut)
            .and_then(|boards| boards.get_mut(board))
            .and_then(Value::as_object_mut)
        {
            profile.remove(key);
        }
    } else {
        data.remove(key);
    }
}

fn clear_current(data: &mut Map<String, Value>, board: &str) {
    let boards = data.remove("boards");
    data.clear();
    if let Some(Value::Object(mut boards)) = boards {
        boards.remove(board);
        if !boards.is_empty() {
            data.insert("boards".into(), Value::Object(boards));
        }
    }
}

fn with_store<T>(f: impl FnOnce(&mut Store) -> T) -> T {
    let mut guard = STORE.lock().expect("store lock");
    if guard.is_none() {
        let path = store_path();
        let mut data = fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<Map<String, Value>>(&text).ok())
            .unwrap_or_default();
        let migrated = migrate_flat_board_keys(&mut data, &current_board());
        let store = Store { path, data };
        if migrated {
            persist(&store);
        }
        *guard = Some(store);
    }
    f(guard.as_mut().unwrap())
}

fn persist(store: &Store) {
    if let Ok(text) = serde_json::to_string_pretty(&store.data) {
        let _ = fs::write(&store.path, text);
    }
}

pub fn get(key: &str) -> String {
    with_store(|store| get_from(&store.data, &current_board(), key))
}

pub fn start_maximized() -> bool {
    get("start_maximized") != "false"
}

pub fn boot_stamp() -> String {
    #[cfg(target_os = "linux")]
    {
        if let Ok(id) = fs::read_to_string("/proc/sys/kernel/random/boot_id") {
            let trimmed = id.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    #[cfg(windows)]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        use windows_sys::Win32::System::SystemInformation::GetTickCount64;
        let uptime_ms = unsafe { GetTickCount64() };
        if let Ok(now) = SystemTime::now().duration_since(UNIX_EPOCH) {
            // Round to seconds so save and later restore agree across restarts.
            return ((now.as_millis() as u64).saturating_sub(uptime_ms) / 1000).to_string();
        }
    }
    String::new()
}

pub fn saved_charge_current() -> Option<u32> {
    if stale_charge_current() {
        return None;
    }
    get("charge_current_limit").parse().ok()
}

pub fn save_charge_current(milliamps: u32) {
    set("charge_current_limit", &milliamps.to_string());
    set("charge_current_boot", &boot_stamp());
}

/// True when a previous boot left a charge-current value in settings.
/// The EC can keep that limit across an AP reboot, so the app must clear it.
pub fn stale_charge_current() -> bool {
    charge_current_stamp_stale(
        &get("charge_current_boot"),
        &get("charge_current_limit"),
        &boot_stamp(),
    )
}

fn charge_current_stamp_stale(saved_boot: &str, saved_limit: &str, stamp: &str) -> bool {
    if saved_boot.is_empty() && saved_limit.is_empty() {
        return false;
    }
    stamp.is_empty() || saved_boot != stamp
}

pub fn clear_saved_charge_current() {
    remove("charge_current_limit");
    remove("charge_current_boot");
}

pub fn set(key: &str, value: &str) {
    with_store(|store| {
        set_in(&mut store.data, &current_board(), key, value);
        persist(store);
    });
}

pub fn remove(key: &str) {
    with_store(|store| {
        remove_in(&mut store.data, &current_board(), key);
        persist(store);
    });
}

pub fn clear() {
    with_store(|store| {
        clear_current(&mut store.data, &current_board());
        persist(store);
    });
}

pub fn local_storage(function: &str, option: &str, value: &str) -> String {
    match function {
        "get" => get(option),
        "save" => {
            set(option, value);
            String::new()
        }
        "remove" => {
            remove(option);
            String::new()
        }
        "clear" => {
            clear();
            String::new()
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Map<String, Value> {
        let mut data = Map::new();
        data.insert("start_app_tray".into(), Value::String("true".into()));
        set_in(&mut data, "Banshee", "fan_mode", "custom");
        set_in(&mut data, "Banshee", "charge_upper", "80");
        set_in(&mut data, "Redrix", "fan_mode", "auto");
        data
    }

    #[test]
    fn board_settings_stay_isolated() {
        let data = sample();
        assert_eq!(get_from(&data, "Banshee", "fan_mode"), "custom");
        assert_eq!(get_from(&data, "Redrix", "fan_mode"), "auto");
        assert_eq!(get_from(&data, "Redrix", "charge_upper"), "");
        assert_eq!(get_from(&data, "Banshee", "start_app_tray"), "true");
        assert_eq!(get_from(&data, "Redrix", "start_app_tray"), "true");
    }

    #[test]
    fn migrates_legacy_flat_keys_into_current_board() {
        let mut data = Map::new();
        data.insert("fan_mode".into(), Value::String("custom".into()));
        data.insert("charge_lower".into(), Value::String("40".into()));
        data.insert("start_app_tray".into(), Value::String("true".into()));
        assert!(migrate_flat_board_keys(&mut data, "Banshee"));
        assert_eq!(get_from(&data, "Banshee", "fan_mode"), "custom");
        assert_eq!(get_from(&data, "Banshee", "charge_lower"), "40");
        assert_eq!(get_from(&data, "Redrix", "fan_mode"), "");
        assert_eq!(get_from(&data, "Banshee", "start_app_tray"), "true");
        assert!(!data.contains_key("fan_mode"));
    }

    #[test]
    fn reset_keeps_other_board_profiles() {
        let mut data = sample();
        clear_current(&mut data, "Banshee");
        assert_eq!(get_from(&data, "Banshee", "fan_mode"), "");
        assert_eq!(get_from(&data, "Redrix", "fan_mode"), "auto");
        assert_eq!(get_from(&data, "Redrix", "start_app_tray"), "");
    }

    #[test]
    fn start_maximized_defaults_on_until_disabled() {
        let data = sample();
        assert_eq!(get_from(&data, "Banshee", "start_maximized"), "");
        let mut disabled = sample();
        disabled.insert("start_maximized".into(), Value::String("false".into()));
        assert_eq!(get_from(&disabled, "Banshee", "start_maximized"), "false");
        assert_eq!(get_from(&disabled, "Redrix", "start_maximized"), "false");
    }

    #[test]
    fn charge_current_from_another_boot_is_stale() {
        assert!(charge_current_stamp_stale("old-boot", "1500", "new-boot"));
        assert!(!charge_current_stamp_stale(
            "same-boot",
            "1500",
            "same-boot"
        ));
        assert!(!charge_current_stamp_stale("", "", "same-boot"));
        assert!(charge_current_stamp_stale("same-boot", "1500", ""));
    }
}
