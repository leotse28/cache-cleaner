use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleConfig {
    pub enabled: bool,
    pub freq: String, // "daily" | "weekly"
    pub time: String, // "HH:MM"
}

impl Default for ScheduleConfig {
    fn default() -> Self {
        Self { enabled: false, freq: "weekly".into(), time: "03:00".into() }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub whitelist: Vec<String>,
    pub schedule: ScheduleConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self { whitelist: vec![], schedule: ScheduleConfig::default() }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub time: String,
    pub categories: Vec<String>,
    pub freed_bytes: u64,
    pub status: String, // "ok" | "partial" | "error"
    pub errors: Vec<String>,
}

pub fn data_dir() -> PathBuf {
    // 存于 exe 同目录 data/
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join("data");
        }
    }
    PathBuf::from("data")
}

pub fn load_config() -> Config {
    let p = data_dir().join("config.json");
    if let Ok(txt) = std::fs::read_to_string(&p) {
        if let Ok(c) = serde_json::from_str::<Config>(&txt) {
            return c;
        }
    }
    Config::default()
}

pub fn save_config(c: &Config) {
    let d = data_dir();
    let _ = std::fs::create_dir_all(&d);
    if let Ok(txt) = serde_json::to_string_pretty(c) {
        let _ = std::fs::write(d.join("config.json"), txt);
    }
}

pub fn load_history() -> Vec<HistoryEntry> {
    let p = data_dir().join("history.json");
    if let Ok(txt) = std::fs::read_to_string(&p) {
        if let Ok(h) = serde_json::from_str::<Vec<HistoryEntry>>(&txt) {
            return h;
        }
    }
    vec![]
}

pub fn append_history(entry: HistoryEntry) -> Vec<HistoryEntry> {
    let mut h = load_history();
    h.insert(0, entry);
    if h.len() > 100 {
        h.truncate(100);
    }
    let d = data_dir();
    let _ = std::fs::create_dir_all(&d);
    if let Ok(txt) = serde_json::to_string_pretty(&h) {
        let _ = std::fs::write(d.join("history.json"), txt);
    }
    h
}
