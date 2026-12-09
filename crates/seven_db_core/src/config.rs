use std::fs;
use std::path::{Path, PathBuf};

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CaptureFormat {
    Png,
    Jpeg,
    Webp,
}

impl Default for CaptureFormat {
    fn default() -> Self {
        Self::Png
    }
}

impl CaptureFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Png => "png",
            Self::Jpeg => "jpg",
            Self::Webp => "webp",
        }
    }

    pub fn mime_type(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HotkeyConfig {
    pub region: String,
    pub fullscreen: String,
    pub active_window: String,
    pub clipboard: String,
    pub upload_file: String,
    pub toggle_uploads: String,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            region: "Ctrl+Shift+4".to_string(),
            fullscreen: "Ctrl+Shift+3".to_string(),
            active_window: "Ctrl+Shift+2".to_string(),
            clipboard: "Ctrl+Shift+5".to_string(),
            upload_file: "Ctrl+Shift+U".to_string(),
            toggle_uploads: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SoundEffect {
    Alert,
    Classic,
    Off,
}

impl Default for SoundEffect {
    fn default() -> Self {
        Self::Alert
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClientConfig {
    pub server_url: String,
    pub email: Option<String>,
    pub api_key: Option<String>,
    pub capture_format: CaptureFormat,
    pub jpeg_quality: u8,
    pub copy_url_to_clipboard: bool,
    pub open_url_in_browser: bool,
    pub show_notifications: bool,
    pub sound_effect: SoundEffect,
    pub save_local_copy: bool,
    pub save_local_dir: Option<String>,
    pub fullscreen_all_monitors: bool,
    pub uploads_disabled: bool,
    pub launch_on_startup: bool,
    pub check_updates_on_startup: bool,
    pub remember_me: bool,
    pub require_biometrics: bool,
    pub proxy_url: Option<String>,
    pub hotkeys: HotkeyConfig,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            server_url: "https://7db.pw".to_string(),
            email: None,
            api_key: None,
            capture_format: CaptureFormat::Png,
            jpeg_quality: 90,
            copy_url_to_clipboard: true,
            open_url_in_browser: false,
            show_notifications: true,
            sound_effect: SoundEffect::Alert,
            save_local_copy: false,
            save_local_dir: None,
            fullscreen_all_monitors: false,
            uploads_disabled: false,
            launch_on_startup: false,
            check_updates_on_startup: true,
            remember_me: true,
            require_biometrics: false,
            proxy_url: None,
            hotkeys: HotkeyConfig::default(),
        }
    }
}

impl ClientConfig {
    pub fn default_config_path() -> Option<PathBuf> {
        ProjectDirs::from("pw", "7db", "7DataBin").map(|dirs| dirs.config_dir().join("config.json"))
    }

    pub fn load_default() -> Result<Self, CoreError> {
        let Some(path) = Self::default_config_path() else {
            return Ok(Self::default());
        };
        Self::load_from_path(&path)
    }

    pub fn save_default(&self) -> Result<(), CoreError> {
        let Some(path) = Self::default_config_path() else {
            return Ok(());
        };
        self.save_to_path(&path)
    }

    pub fn load_from_path(path: &Path) -> Result<Self, CoreError> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(path)?;
        let cfg: Self = serde_json::from_str(&raw)?;
        Ok(cfg)
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), CoreError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }

    pub fn is_authenticated(&self) -> bool {
        self.api_key
            .as_deref()
            .map(|k| !k.trim().is_empty())
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn config_roundtrip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("config.json");

        let mut cfg = ClientConfig::default();
        cfg.server_url = "https://example.com".to_string();
        cfg.email = Some("user@example.com".to_string());
        cfg.api_key = Some("abcdef0123456789".to_string());
        cfg.capture_format = CaptureFormat::Jpeg;
        cfg.jpeg_quality = 85;

        cfg.save_to_path(&path).unwrap();
        let loaded = ClientConfig::load_from_path(&path).unwrap();
        assert_eq!(cfg, loaded);
        assert!(loaded.is_authenticated());
    }

    #[test]
    fn missing_config_returns_default() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("does-not-exist.json");
        let loaded = ClientConfig::load_from_path(&path).unwrap();
        assert_eq!(loaded, ClientConfig::default());
        assert!(!loaded.is_authenticated());
    }
}
