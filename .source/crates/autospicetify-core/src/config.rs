//! Local-only, GDPR-compliant configuration management.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Supported language codes (36 European + major global languages + English).
pub const SUPPORTED_LANGS: &[&str] = &[
    "en", "fr", "es", "de", "it", "pt", "nl", "pl", "ro", "cs", "sk", "hu", "sv", "da", "nb",
    "fi", "el", "bg", "hr", "sr", "uk", "ru", "lt", "lv", "et", "sl", "ga", "ca", "zh-CN", "ja",
    "ko", "ar", "hi", "tr", "id", "vi",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StartupMode {
    Off,
    Normal,
    Minimized,
}

impl Default for StartupMode {
    fn default() -> Self {
        Self::Normal
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct AutoSpicetifyConfig {
    pub schema_version: u32,
    pub language: String,
    pub ui_theme: String,
    pub install_dir: String,
    pub launch_at_startup: bool,
    pub startup_mode: StartupMode,
    pub always_reapply_on_launch: bool,
    pub smart_patch_only_on_update: bool,
    pub repair_shortcuts_on_launch: bool,
    pub replace_spotify_shortcut: bool,
    pub install_marketplace: bool,
    pub gdpr_consent_accepted: bool,
    pub gdpr_consent_timestamp_utc: Option<String>,
    pub local_diagnostics_enabled: bool,
    pub last_patched_spotify_version: Option<String>,
    pub auto_check_updates: bool,
}

impl Default for AutoSpicetifyConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            language: detect_system_language(),
            ui_theme: "system".to_string(),
            install_dir: default_install_dir().to_string_lossy().to_string(),
            launch_at_startup: true,
            startup_mode: StartupMode::Normal,
            always_reapply_on_launch: true,
            smart_patch_only_on_update: false,
            repair_shortcuts_on_launch: true,
            replace_spotify_shortcut: false,
            install_marketplace: true,
            gdpr_consent_accepted: false,
            gdpr_consent_timestamp_utc: None,
            local_diagnostics_enabled: true,
            last_patched_spotify_version: None,
            auto_check_updates: true,
        }
    }
}

/// Default installation directory per OS.
pub fn default_install_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(pf) = std::env::var("ProgramFiles") {
            return PathBuf::from(pf).join("AutoSpicetify");
        }
        PathBuf::from(r"C:\Program Files\AutoSpicetify")
    }
    #[cfg(target_os = "macos")]
    {
        PathBuf::from("/Applications/AutoSpicetify")
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("AutoSpicetify")
    }
}

/// Returns the per-user configuration directory (strictly local, zero cloud sync).
pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("AutoSpicetify")
}

/// Returns the configuration file path (`config.json`).
pub fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

/// Returns the local diagnostics log path (`logs/autospicetify.log`).
pub fn log_path() -> PathBuf {
    config_dir().join("logs").join("autospicetify.log")
}

/// Returns the installer log path (`logs/install.log`).
pub fn install_log_path() -> PathBuf {
    config_dir().join("logs").join("install.log")
}

/// Append a line to the installer log file (`install.log`).
pub fn append_install_log(msg: &str) {
    let p = install_log_path();
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&p) {
        use std::io::Write;
        let _ = writeln!(f, "[{}] {}", utc_timestamp_now(), msg);
    }
}

/// Load config from a specific path (useful for unit tests and isolation).
pub fn load_config_from(path: &Path) -> AutoSpicetifyConfig {
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str::<AutoSpicetifyConfig>(&raw).unwrap_or_default(),
        Err(_) => AutoSpicetifyConfig::default(),
    }
}

/// Load active user config.
pub fn load_config() -> AutoSpicetifyConfig {
    load_config_from(&config_path())
}

/// Atomically persist config to a specific path.
pub fn save_config_to(path: &Path, cfg: &AutoSpicetifyConfig) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed creating config dir: {e}"))?;
    }
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Failed serializing config: {e}"))?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("Failed writing temp config: {e}"))?;
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp, path).map_err(|e| format!("Failed finalizing config: {e}"))?;
    Ok(())
}

/// Persist active user config.
pub fn save_config(cfg: &AutoSpicetifyConfig) -> Result<(), String> {
    save_config_to(&config_path(), cfg)
}

/// GDPR Right of Access / Portability: Export all local AutoSpicetify data as JSON string.
pub fn export_gdpr_data() -> Result<String, String> {
    let cfg = load_config();
    let logs = fs::read_to_string(log_path()).unwrap_or_default();
    let payload = serde_json::json!({
        "gdpr_export_notice": "All AutoSpicetify data is stored exclusively on your local device. Zero data is transmitted to external servers.",
        "config_path": config_path().to_string_lossy(),
        "config": cfg,
        "local_logs_preview": logs.lines().rev().take(100).collect::<Vec<_>>(),
    });
    serde_json::to_string_pretty(&payload).map_err(|e| format!("Export error: {e}"))
}

/// GDPR Right to Erasure: Delete all local AutoSpicetify settings and logs.
pub fn erase_gdpr_data_in(dir: &Path) -> Result<(), String> {
    if dir.exists() {
        fs::remove_dir_all(dir).map_err(|e| format!("Failed erasing local data: {e}"))?;
    }
    Ok(())
}

/// Append a local diagnostic line (only if enabled by user consent, capped at 512 KB).
pub fn append_local_log(cfg: &AutoSpicetifyConfig, msg: &str) {
    if !cfg.local_diagnostics_enabled {
        return;
    }
    let p = log_path();
    if let Some(parent) = p.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(meta) = fs::metadata(&p) {
        if meta.len() > 512 * 1024 {
            let _ = fs::remove_file(&p);
        }
    }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(&p) {
        use std::io::Write;
        let _ = writeln!(f, "[{}] {}", utc_timestamp_now(), msg);
    }
}

/// Lightweight UTC timestamp string without external chrono dependency.
pub fn utc_timestamp_now() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!("unix:{secs}")
}

/// Detect OS UI language mapped to our 36 supported languages.
pub fn detect_system_language() -> String {
    #[cfg(target_os = "windows")]
    {
        if let Ok(key) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
            .open_subkey(r"Control Panel\International")
        {
            if let Ok(locale) = key.get_value::<String, _>("LocaleName") {
                return normalize_lang_tag(&locale);
            }
        }
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(var) {
            if !val.trim().is_empty() {
                return normalize_lang_tag(&val);
            }
        }
    }
    "en".to_string()
}

pub fn normalize_lang_tag(raw: &str) -> String {
    let clean = raw.split('.').next().unwrap_or(raw).trim().replace('_', "-");
    let lower = clean.to_lowercase();
    if lower.starts_with("zh") {
        return "zh-CN".to_string();
    }
    if lower.starts_with("no") || lower.starts_with("nb") || lower.starts_with("nn") {
        return "nb".to_string();
    }
    let primary = lower.split('-').next().unwrap_or("en");
    if SUPPORTED_LANGS.contains(&primary) {
        primary.to_string()
    } else {
        "en".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_lang_tag() {
        assert_eq!(normalize_lang_tag("fr-FR"), "fr");
        assert_eq!(normalize_lang_tag("en_US.UTF-8"), "en");
        assert_eq!(normalize_lang_tag("zh-Hans-CN"), "zh-CN");
        assert_eq!(normalize_lang_tag("no-NO"), "nb");
        assert_eq!(normalize_lang_tag("xx-UNKNOWN"), "en");
    }

    #[test]
    fn test_config_roundtrip_and_gdpr_erase() {
        let tmp = std::env::temp_dir().join("autospicetify_test_cfg");
        let _ = fs::remove_dir_all(&tmp);
        let cfg_file = tmp.join("config.json");
        let mut cfg = AutoSpicetifyConfig::default();
        cfg.language = "fr".to_string();
        cfg.gdpr_consent_accepted = true;
        save_config_to(&cfg_file, &cfg).expect("save");
        let loaded = load_config_from(&cfg_file);
        assert_eq!(loaded.language, "fr");
        assert!(loaded.gdpr_consent_accepted);
        erase_gdpr_data_in(&tmp).expect("erase");
        assert!(!tmp.exists());
    }
}
