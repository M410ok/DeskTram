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
    pub side_dwell_ms: u32,
    pub top_offset_px: i32,
    pub follow_window: bool,
    pub cell_width: i32,
    pub cell_height: i32,
    /// فتح شريط التنقّل عند تمرير الماوس على أعلى الشاشة (بدون سحب).
    pub edge_nav: bool,
    /// تبديل سطح المكتب عند لمس الحافة اليمنى/اليسرى للشاشة.
    pub side_nav: bool,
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
            edge_dwell_ms: 300,
            side_dwell_ms: 500,
            top_offset_px: 96,
            follow_window: true,
            cell_width: 180,
            cell_height: 120,
            edge_nav: true,
            side_nav: true,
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
                if let Ok(mut config) = serde_json::from_str::<Self>(&text) {
                    config.clamp();
                    let _ = config.save();
                    return config;
                }
            }
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            return Self::default();
        };
        match serde_json::from_str::<Self>(&text) {
            Ok(mut config) => {
                if config.clamp() {
                    let _ = config.save();
                }
                config
            }
            Err(_) => {
                let _ = std::fs::rename(&path, path.with_extension("json.bak"));
                Self::default()
            }
        }
    }

    /// يقصّ الأرقام ويصلح النصوص، ويعيد هل تغيّر شيء.
    fn clamp(&mut self) -> bool {
        let mut changed = false;
        let duration = self.osd.duration_ms.clamp(400, 8000);
        changed |= duration != self.osd.duration_ms;
        self.osd.duration_ms = duration;
        let edge = self.overlay.edge_dwell_ms.clamp(100, 2000);
        changed |= edge != self.overlay.edge_dwell_ms;
        self.overlay.edge_dwell_ms = edge;
        let side = self.overlay.side_dwell_ms.clamp(100, 2000);
        changed |= side != self.overlay.side_dwell_ms;
        self.overlay.side_dwell_ms = side;
        let top = self.overlay.top_offset_px.clamp(64, 160);
        changed |= top != self.overlay.top_offset_px;
        self.overlay.top_offset_px = top;
        let width = self.overlay.cell_width.clamp(120, 260);
        changed |= width != self.overlay.cell_width;
        self.overlay.cell_width = width;
        let height = self.overlay.cell_height.clamp(90, 180);
        changed |= height != self.overlay.cell_height;
        self.overlay.cell_height = height;
        if !matches!(
            self.overlay.mode.as_str(),
            "edge" | "modifier" | "both" | "off"
        ) {
            self.overlay.mode = "both".into();
            changed = true;
        }
        if !matches!(self.language.as_str(), "auto" | "ar" | "en") {
            self.language = "auto".into();
            changed = true;
        }
        if !matches!(self.arrows.as_str(), "auto" | "normal" | "reversed") {
            self.arrows = "auto".into();
            changed = true;
        }
        if !matches!(self.log_level.as_str(), "off" | "info") {
            self.log_level = "info".into();
            changed = true;
        }
        changed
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_unchanged_by_clamp() {
        let mut config = Config::default();
        config.clamp();
        assert_eq!(config.osd.duration_ms, 1300);
        assert_eq!(config.overlay.edge_dwell_ms, 300);
        assert_eq!(config.overlay.top_offset_px, 96);
        assert_eq!(config.overlay.cell_width, 180);
        assert_eq!(config.overlay.cell_height, 120);
    }

    #[test]
    fn out_of_range_values_clamp_to_bounds() {
        let mut config = Config::default();
        config.osd.duration_ms = 100;
        config.overlay.edge_dwell_ms = 9000;
        config.overlay.top_offset_px = 0;
        config.overlay.cell_width = 500;
        config.overlay.cell_height = 1;
        config.clamp();
        assert_eq!(config.osd.duration_ms, 400);
        assert_eq!(config.overlay.edge_dwell_ms, 2000);
        assert_eq!(config.overlay.top_offset_px, 64);
        assert_eq!(config.overlay.cell_width, 260);
        assert_eq!(config.overlay.cell_height, 90);
    }

    #[test]
    fn invalid_text_enums_are_repaired() {
        let mut config = Config::default();
        config.overlay.mode = "bogus".into();
        config.language = "fr".into();
        config.arrows = "sideways".into();
        config.log_level = "loud".into();
        assert!(config.clamp());
        assert_eq!(config.overlay.mode, "both");
        assert_eq!(config.language, "auto");
        assert_eq!(config.arrows, "auto");
        assert_eq!(config.log_level, "info");
    }

    #[test]
    fn side_nav_defaults_to_true() {
        assert!(Config::default().overlay.side_nav);
        assert_eq!(Config::default().overlay.side_dwell_ms, 500);
    }

    #[test]
    fn valid_config_is_untouched() {
        let mut config = Config::default();
        config.overlay.mode = "edge".into();
        config.language = "ar".into();
        config.arrows = "reversed".into();
        config.log_level = "off".into();
        assert!(!config.clamp());
        assert_eq!(config.overlay.mode, "edge");
        assert_eq!(config.language, "ar");
        assert_eq!(config.arrows, "reversed");
        assert_eq!(config.log_level, "off");
    }
}
