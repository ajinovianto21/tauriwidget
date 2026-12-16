use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DisplayMode {
    OneLine,
    TwoLine,
}

impl Default for DisplayMode {
    fn default() -> Self {
        Self::TwoLine
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FontSize {
    Small,
    Medium,
    Large,
}

impl Default for FontSize {
    fn default() -> Self {
        Self::Medium
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub x: Option<i32>,
    pub y: Option<i32>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub display_mode: DisplayMode,
    pub font_size: FontSize,
    pub offset_ms: i64,
    pub auto_hide_fullscreen: bool,
    pub overlay_visible: bool,
    pub romanize_korean: bool,
    pub mini_player_visible: bool,
    pub mini_x: Option<i32>,
    pub mini_y: Option<i32>,
    pub mini_width: Option<u32>,
    pub mini_height: Option<u32>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            width: None,
            height: None,
            display_mode: DisplayMode::TwoLine,
            font_size: FontSize::Medium,
            offset_ms: 0,
            auto_hide_fullscreen: true,
            overlay_visible: true,
            romanize_korean: true,
            mini_player_visible: true,
            mini_x: None,
            mini_y: None,
            mini_width: None,
            mini_height: None,
        }
    }
}

pub fn get_app_dir(app: &AppHandle) -> PathBuf {
    if let Ok(dir) = app.path().app_config_dir() {
        let _ = fs::create_dir_all(&dir);
        return dir;
    }
    let fallback = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("GhostLyrics");
    let _ = fs::create_dir_all(&fallback);
    fallback
}

pub fn config_path(app: &AppHandle) -> PathBuf {
    get_app_dir(app).join("config.json")
}

pub fn load_config(app: &AppHandle) -> AppConfig {
    let path = config_path(app);
    match fs::read_to_string(&path) {
        Ok(contents) => serde_json::from_str(&contents).unwrap_or_default(),
        Err(_) => AppConfig::default(),
    }
}

pub fn save_config(app: &AppHandle, config: &AppConfig) -> Result<(), String> {
    let path = config_path(app);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create config dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(config)
        .map_err(|e| format!("Failed to serialize config: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Failed to write config: {e}"))
}
