//! إعدادات المستخدم (`%APPDATA%\DeskTram\config.json`).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// `auto` | `ar` | `en`
    pub language: String,
    /// `auto` | `normal` | `reversed`
    pub arrows: String,
    pub osd: OsdConfig,
    pub hotkey: HotkeyConfig,
    pub overlay: OverlayConfig,
    /// `off` | `error` | `info` | `debug`
    pub log_level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct OsdConfig {
    pub enabled: bool,
    pub duration_ms: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct HotkeyConfig {
    pub enabled: bool,
    pub next: String,
    pub prev: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct OverlayConfig {
    /// `edge` | `modifier` | `both` | `off`
    pub mode: String,
    pub edge_dwell_ms: u32,
    pub top_offset_px: i32,
    pub follow_window: bool,
    pub cell_width: i32,
    pub cell_height: i32,
    pub max_cells: u32,
    /// فتح شريط التنقّل عند تمرير الماوس على أعلى الشاشة (بدون سحب).
    pub edge_nav: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: "auto".into(),
            arrows: "auto".into(),
            osd: OsdConfig::default(),
            hotkey: HotkeyConfig::default(),
            overlay: OverlayConfig::default(),
            log_level: "info".into(),
        }
    }
}

impl Default for OsdConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            duration_ms: 1300,
        }
    }
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            next: "Win+Shift+Left".into(),
            prev: "Win+Shift+Right".into(),
        }
    }
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            mode: "both".into(),
            edge_dwell_ms: 400,
            top_offset_px: 96,
            follow_window: true,
            cell_width: 180,
            cell_height: 120,
            max_cells: 8,
            edge_nav: true,
        }
    }
}

impl Config {
    pub fn path() -> std::path::PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        base.join("DeskTram").join("config.json")
    }

    /// مسار الإعدادات القديم (قبل إعادة التسمية) للترحيل التلقائي.
    pub fn legacy_path() -> std::path::PathBuf {
        let base = std::env::var_os("APPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        base.join("WinDesktop2").join("config.json")
    }

    /// قراءة مع قيم افتراضية عند الفقدان أو التلف (ويُحفظ `.bak`).
    pub fn load() -> Self {
        let path = Self::path();
        if !path.exists() {
            if let Ok(text) = std::fs::read_to_string(Self::legacy_path()) {
                if let Ok(config) = serde_json::from_str::<Self>(&text) {
                    let _ = config.save();
                    return config;
                }
            }
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            return Self::default();
        };
        match serde_json::from_str(&text) {
            Ok(config) => config,
            Err(_) => {
                let _ = std::fs::rename(&path, path.with_extension("json.bak"));
                Self::default()
            }
        }
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::path();
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let text = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(tmp, path)
    }
}
