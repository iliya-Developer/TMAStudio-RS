use std::fs;
use std::path::PathBuf;
use tma_core::models::{Preferences, TelegramPlatform};

pub fn app_data_dir() -> PathBuf {
    let base = dirs::data_dir()
        .or_else(dirs::config_dir)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("tma-studio-rs")
}

pub fn preferences_path() -> PathBuf {
    app_data_dir().join("preferences.json")
}

pub fn partition_dir(project_id: &str, platform: TelegramPlatform) -> PathBuf {
    app_data_dir()
        .join("partitions")
        .join(format!("{project_id}-{}", platform.as_str()))
}

pub fn load_preferences() -> Preferences {
    let path = preferences_path();
    let Ok(raw) = fs::read_to_string(&path) else {
        return Preferences::default();
    };
    serde_json::from_str::<Preferences>(&raw).unwrap_or_default()
}

pub fn save_preferences(prefs: &Preferences) {
    let path = preferences_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(prefs) {
        let _ = fs::write(path, json);
    }
}

pub fn fetch_github_stars_blocking() -> Option<u64> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("TMAStudio-RS/1.3.4")
        .build()
        .ok()?;
    let resp = client
        .get("https://api.github.com/repos/iliya-Developer/TMAStudio-RS")
        .send()
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let json: serde_json::Value = resp.json().ok()?;
    json.get("stargazers_count").and_then(|v| v.as_u64())
}

pub fn probe_media_type_blocking(url: &str) -> &'static str {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return "error";
    }
    let Ok(client) = reqwest::blocking::Client::builder()
        .user_agent("TMAStudio-RS/1.3.4")
        .build()
    else {
        return "error";
    };
    let Ok(resp) = client.head(trimmed).send() else {
        return "error";
    };
    if !resp.status().is_success() {
        return "error";
    }
    let Some(ct) = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
    else {
        return "unknown";
    };
    if ct.starts_with("image/") {
        "image"
    } else if ct.starts_with("video/") {
        "video"
    } else {
        "unknown"
    }
}
