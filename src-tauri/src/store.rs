use serde_json::{Map, Value};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

static STORE: Mutex<Option<Store>> = Mutex::new(None);

struct Store {
    path: PathBuf,
    data: Map<String, Value>,
}

fn store_path() -> PathBuf {
    let mut dir = dirs_fallback();
    dir.push("chrultrabook-tools");
    let _ = fs::create_dir_all(&dir);
    dir.push("settings.json");
    dir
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

fn with_store<T>(f: impl FnOnce(&mut Store) -> T) -> T {
    let mut guard = STORE.lock().expect("store lock");
    if guard.is_none() {
        let path = store_path();
        let data = fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<Map<String, Value>>(&text).ok())
            .unwrap_or_default();
        *guard = Some(Store { path, data });
    }
    f(guard.as_mut().unwrap())
}

fn persist(store: &Store) {
    if let Ok(text) = serde_json::to_string_pretty(&store.data) {
        let _ = fs::write(&store.path, text);
    }
}

pub fn get(key: &str) -> String {
    with_store(|store| match store.data.get(key) {
        Some(Value::String(s)) => s.clone(),
        Some(other) => other.to_string(),
        None => String::new(),
    })
}

pub fn set(key: &str, value: &str) {
    with_store(|store| {
        store
            .data
            .insert(key.to_string(), Value::String(value.to_string()));
        persist(store);
    });
}

pub fn remove(key: &str) {
    with_store(|store| {
        store.data.remove(key);
        persist(store);
    });
}

pub fn clear() {
    with_store(|store| {
        store.data.clear();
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
