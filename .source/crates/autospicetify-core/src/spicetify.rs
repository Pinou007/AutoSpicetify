//! Spicetify CLI discovery, verified GitHub installation, Marketplace, config & plugin management.

use crate::security::{
    run_hidden_command, safe_extract_targz, safe_extract_zip, secure_download_to_file,
    secure_get_text, strip_ansi_codes, validate_item_name, verify_sha256,
};
use crate::spotify::{spotify_exe_path, stop_spotify};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const SPICETIFY_CLI_API: &str = "https://api.github.com/repos/spicetify/cli/releases/latest";
const MARKETPLACE_API: &str = "https://api.github.com/repos/spicetify/marketplace/releases/latest";

#[derive(Debug, Clone, Serialize)]
pub struct ExtensionItem {
    pub name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct CustomAppItem {
    pub name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ThemeItem {
    pub name: String,
    pub color_schemes: Vec<String>,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SpicetifyStatus {
    pub cli_installed: bool,
    pub cli_version: Option<String>,
    pub cli_path: Option<String>,
    pub user_data_dir: String,
    pub backup_exists: bool,
    pub marketplace_installed: bool,
    pub current_theme: String,
    pub color_scheme: String,
    pub inject_css: bool,
    pub replace_colors: bool,
    pub overwrite_assets: bool,
    pub sidebar_config: bool,
    pub themes: Vec<ThemeItem>,
    pub extensions: Vec<ExtensionItem>,
    pub custom_apps: Vec<CustomAppItem>,
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
}

/// Directory where Spicetify stores themes, extensions, custom apps, and config-xpui.ini.
pub fn spicetify_userdata_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("spicetify")
    }
    #[cfg(not(target_os = "windows"))]
    {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".config")
            .join("spicetify")
    }
}

/// Directory where Spicetify CLI binary is installed.
pub fn spicetify_bin_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("spicetify")
    }
    #[cfg(not(target_os = "windows"))]
    {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".spicetify")
    }
}

/// Locate the installed `spicetify` executable.
pub fn find_spicetify_bin() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let bin_name = "spicetify.exe";
    #[cfg(not(target_os = "windows"))]
    let bin_name = "spicetify";

    let primary = spicetify_bin_dir().join(bin_name);
    if primary.exists() {
        return Some(primary);
    }

    #[cfg(target_os = "macos")]
    {
        for p in ["/opt/homebrew/bin/spicetify", "/usr/local/bin/spicetify"] {
            let candidate = PathBuf::from(p);
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }

    if let Ok(path_var) = std::env::var("PATH") {
        for entry in std::env::split_paths(&path_var) {
            let candidate = entry.join(bin_name);
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Detect whether the current Windows process has High/Administrator integrity.
fn is_windows_elevated() -> bool {
    #[cfg(target_os = "windows")]
    {
        if let Ok(out) = run_hidden_command(Path::new("whoami"), &["/groups"]) {
            let s = String::from_utf8_lossy(&out.stdout);
            return s.contains("S-1-16-12288") || s.contains("S-1-16-16384");
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// Ensure standard Windows Users have Modify access to Spotify & Spicetify folders
/// after an elevated install so Spotify (running as standard user) never hits a black screen.
#[cfg(target_os = "windows")]
fn ensure_user_permissions_for_spotify() {
    if let Some(roaming) = dirs::config_dir() {
        for folder in ["Spotify", "spicetify"] {
            let p = roaming.join(folder);
            if p.exists() {
                let p_str = p.to_string_lossy().to_string();
                let _ = run_hidden_command(
                    Path::new("icacls.exe"),
                    &[&p_str, "/grant", "*S-1-5-32-545:(OI)(CI)F", "/T", "/Q"],
                );
            }
        }
    }
}

/// Execute `spicetify` safely with hidden window (ZERO terminal flashes) and clean error text.
pub fn run_spicetify(args: &[&str]) -> Result<String, String> {
    let bin = find_spicetify_bin().ok_or("Spicetify CLI is not installed")?;

    let mut full_args: Vec<&str> = args.to_vec();
    #[cfg(target_os = "windows")]
    if is_windows_elevated() {
        let is_version_flag = args.len() == 1 && args[0] == "--version";
        if !is_version_flag && !full_args.contains(&"--bypass-admin") {
            full_args.push("--bypass-admin");
        }
    }

    let out = run_hidden_command(&bin, &full_args)?;
    let stdout = strip_ansi_codes(&String::from_utf8_lossy(&out.stdout));
    let stderr = strip_ansi_codes(&String::from_utf8_lossy(&out.stderr));

    #[cfg(target_os = "windows")]
    if is_windows_elevated() {
        ensure_user_permissions_for_spotify();
    }

    if out.status.success() {
        Ok(format!("{stdout}\n{stderr}").trim().to_string())
    } else {
        Err(format!(
            "spicetify {:?} failed: {} {}",
            args,
            stdout.trim(),
            stderr.trim()
        ))
    }
}

/// Download and verify the latest Spicetify CLI release directly from GitHub.
pub fn install_or_upgrade_spicetify_cli(progress: &mut dyn FnMut(&str)) -> Result<PathBuf, String> {
    progress("Fetching latest Spicetify CLI release metadata...");
    let raw = secure_get_text(SPICETIFY_CLI_API)?;
    let release: GhRelease =
        serde_json::from_str(&raw).map_err(|e| format!("Invalid GitHub release JSON: {e}"))?;

    let target_suffix = current_spicetify_asset_suffix();
    let asset = release
        .assets
        .iter()
        .find(|a| a.name.contains(target_suffix))
        .ok_or_else(|| format!("No Spicetify CLI binary found for {target_suffix}"))?;

    let temp_dir = std::env::temp_dir().join("AutoSpicetifyCLI");
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).map_err(|e| format!("Temp dir error: {e}"))?;
    let archive_path = temp_dir.join(&asset.name);

    progress(&format!("Downloading Spicetify CLI {}...", release.tag_name));
    secure_download_to_file(&asset.browser_download_url, &archive_path)?;

    if let Some(digest) = &asset.digest {
        progress("Verifying Spicetify CLI SHA-256 checksum...");
        verify_sha256(&archive_path, digest)?;
    }

    let bin_dir = spicetify_bin_dir();
    fs::create_dir_all(&bin_dir).map_err(|e| format!("Failed creating spicetify dir: {e}"))?;

    progress("Extracting Spicetify CLI...");
    if asset.name.ends_with(".zip") {
        safe_extract_zip(&archive_path, &bin_dir)?;
    } else {
        safe_extract_targz(&archive_path, &bin_dir)?;
    }

    let _ = fs::remove_dir_all(&temp_dir);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let bin = bin_dir.join("spicetify");
        if bin.exists() {
            if let Ok(meta) = fs::metadata(&bin) {
                let mut perms = meta.permissions();
                perms.set_mode(0o755);
                let _ = fs::set_permissions(&bin, perms);
            }
        }
    }

    add_spicetify_to_user_path(&bin_dir);
    find_spicetify_bin().ok_or_else(|| "Spicetify binary missing after extraction".to_string())
}

fn current_spicetify_asset_suffix() -> &'static str {
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    { "windows-x64.zip" }
    #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
    { "windows-arm64.zip" }
    #[cfg(all(target_os = "windows", target_arch = "x86"))]
    { "windows-x32.zip" }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    { "darwin-arm64.tar.gz" }
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    { "darwin-amd64.tar.gz" }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    { "linux-amd64.tar.gz" }
}

fn add_spicetify_to_user_path(bin_dir: &Path) {
    #[cfg(target_os = "windows")]
    {
        if let Ok(hkcu) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
            .open_subkey_with_flags("Environment", winreg::enums::KEY_READ | winreg::enums::KEY_WRITE)
        {
            let current: String = hkcu.get_value("Path").unwrap_or_default();
            let dir_str = bin_dir.to_string_lossy();
            let already = current
                .split(';')
                .any(|p| p.trim().eq_ignore_ascii_case(&dir_str));
            if !already {
                let next = if current.trim().is_empty() {
                    dir_str.to_string()
                } else {
                    format!("{};{}", current.trim_end_matches(';'), dir_str)
                };
                let _ = hkcu.set_value("Path", &next);
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = bin_dir;
    }
}

/// Ensure Spicetify config points to the installed Desktop Spotify path.
pub fn initialize_spicetify_config() -> Result<(), String> {
    let user_dir = spicetify_userdata_dir();
    fs::create_dir_all(user_dir.join("Themes")).ok();
    fs::create_dir_all(user_dir.join("Extensions")).ok();
    fs::create_dir_all(user_dir.join("CustomApps")).ok();

    let cfg_file = user_dir.join("config-xpui.ini");
    if !cfg_file.exists() {
        let _ = run_spicetify(&["--version"]);
        // Running bare `spicetify` initializes default config-xpui.ini if missing
        let _ = run_spicetify(&[]);
    }

    if let Some(spotify_exe) = spotify_exe_path() {
        #[cfg(target_os = "windows")]
        if let Some(spotify_dir) = spotify_exe.parent() {
            let path_str = spotify_dir.to_string_lossy().to_string();
            let _ = run_spicetify(&["config", "spotify_path", &path_str]);
            if let Some(roaming) = dirs::config_dir() {
                let spotify_roaming = roaming.join("Spotify");
                let _ = fs::create_dir_all(&spotify_roaming);
                let prefs = spotify_roaming.join("prefs");
                if !prefs.exists() {
                    let _ = fs::write(&prefs, "app.autostart-mode=\"off\"\n");
                }
                let prefs_str = prefs.to_string_lossy().to_string();
                let _ = run_spicetify(&["config", "prefs_path", &prefs_str]);
            }
        }
        #[cfg(target_os = "macos")]
        {
            let _ = spotify_exe;
            let _ = run_spicetify(&["config", "spotify_path", "/Applications/Spotify.app/Contents/Resources"]);
            if let Some(sup) = dirs::config_dir() {
                let spotify_sup = sup.join("Spotify");
                let _ = fs::create_dir_all(&spotify_sup);
                let prefs = spotify_sup.join("prefs");
                if !prefs.exists() {
                    let _ = fs::write(&prefs, "app.autostart-mode=\"off\"\n");
                }
                let _ = run_spicetify(&["config", "prefs_path", &prefs.to_string_lossy()]);
            }
        }
    }
    Ok(())
}

/// Install or update Spicetify Marketplace cleanly over HTTPS with SHA-256 check.
pub fn install_marketplace(progress: &mut dyn FnMut(&str)) -> Result<(), String> {
    progress("Fetching latest Spicetify Marketplace release...");
    let raw = secure_get_text(MARKETPLACE_API)?;
    let release: GhRelease =
        serde_json::from_str(&raw).map_err(|e| format!("Invalid Marketplace release JSON: {e}"))?;
    let asset = release
        .assets
        .iter()
        .find(|a| a.name.ends_with(".zip"))
        .ok_or("No Marketplace zip asset found")?;

    let temp_dir = std::env::temp_dir().join("AutoSpicetifyMarketplace");
    let _ = fs::remove_dir_all(&temp_dir);
    fs::create_dir_all(&temp_dir).map_err(|e| format!("Temp dir error: {e}"))?;
    let zip_path = temp_dir.join(&asset.name);

    progress(&format!("Downloading Spicetify Marketplace {}...", release.tag_name));
    secure_download_to_file(&asset.browser_download_url, &zip_path)?;
    if let Some(digest) = &asset.digest {
        progress("Verifying Marketplace SHA-256 checksum...");
        verify_sha256(&zip_path, digest)?;
    }

    let extract_tmp = temp_dir.join("extracted");
    safe_extract_zip(&zip_path, &extract_tmp)?;

    let custom_apps = spicetify_userdata_dir().join("CustomApps");
    fs::create_dir_all(&custom_apps).map_err(|e| format!("CustomApps dir error: {e}"))?;
    let target_dir = custom_apps.join("marketplace");
    if target_dir.exists() {
        let _ = fs::remove_dir_all(&target_dir);
    }

    // Handle either direct files or nested `marketplace-dist` directory inside zip
    let nested = extract_tmp.join("marketplace-dist");
    let source = if nested.exists() { nested } else { extract_tmp.clone() };
    copy_dir_recursive(&source, &target_dir)?;

    let _ = fs::remove_dir_all(&temp_dir);

    if !target_dir.join("manifest.json").exists() {
        return Err("Marketplace extraction failed: manifest.json missing".to_string());
    }

    progress("Enabling Marketplace in Spicetify configuration...");
    run_spicetify(&["config", "custom_apps", "marketplace"])?;
    run_spicetify(&["config", "inject_css", "1"])?;
    run_spicetify(&["config", "replace_colors", "1"])?;
    Ok(())
}

/// Install the built-in `AutoSpicetify Complement` extension into Spicetify.
/// Replaces Spotify's in-app favicon/window icon metadata with Spicetify's official icon.
pub fn install_complement_extension() -> Result<(), String> {
    let ext_dir = spicetify_userdata_dir().join("Extensions");
    fs::create_dir_all(&ext_dir).map_err(|e| format!("Extensions dir error: {e}"))?;
    let ext_path = ext_dir.join("autospicetify-complement.js");
    let js = r##"// AutoSpicetify Complement — Official Spicetify Icon & Integration
(function AutoSpicetifyComplement() {
  const SPICETIFY_ICON_SVG =
    "data:image/svg+xml;utf8," +
    encodeURIComponent(
      '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256"><defs><linearGradient id="g" x1="128" y1="10" x2="128" y2="246" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="#FF9A2E"/><stop offset="55%" stop-color="#FF5E3A"/><stop offset="100%" stop-color="#E91E63"/></linearGradient></defs><circle cx="128" cy="128" r="118" fill="url(#g)"/><path d="M67 104C102 91 148 94 182 114" stroke="#141416" stroke-width="19" stroke-linecap="round"/><path d="M75 135C105 124 143 127 171 144" stroke="#141416" stroke-width="16" stroke-linecap="round"/><path d="M84 164C108 156 136 158 159 172" stroke="#141416" stroke-width="14" stroke-linecap="round"/></svg>'
    );

  function applyIcon() {
    let link = document.querySelector('link[rel*="icon"]');
    if (!link) {
      link = document.createElement("link");
      link.rel = "icon";
      document.head.appendChild(link);
    }
    if (link.href !== SPICETIFY_ICON_SVG) {
      link.href = SPICETIFY_ICON_SVG;
    }
  }

  applyIcon();
  new MutationObserver(applyIcon).observe(document.head, { childList: true });
})();
"##;
    fs::write(&ext_path, js).map_err(|e| format!("Failed writing complement extension: {e}"))?;
    let _ = run_spicetify(&["config", "extensions", "autospicetify-complement.js"]);
    Ok(())
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), String> {
    fs::create_dir_all(dst).map_err(|e| format!("Create dir error: {e}"))?;
    for entry in fs::read_dir(src).map_err(|e| format!("Read dir error: {e}"))? {
        let entry = entry.map_err(|e| format!("Dir entry error: {e}"))?;
        let ty = entry.file_type().map_err(|e| format!("File type error: {e}"))?;
        let target = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else if ty.is_file() {
            fs::copy(entry.path(), &target).map_err(|e| format!("Copy file error: {e}"))?;
        }
    }
    Ok(())
}

/// Run `spicetify backup apply` safely (handling existing backups via `restore backup apply`).
pub fn backup_and_apply() -> Result<String, String> {
    stop_spotify()?;
    initialize_spicetify_config()?;
    match run_spicetify(&["backup", "apply"]) {
        Ok(out) => Ok(out),
        Err(err)
            if err.contains("backup is available")
                || err.contains("restore first")
                || err.contains("cannot be backed up again") =>
        {
            match run_spicetify(&["restore", "backup", "apply"]) {
                Ok(out) => Ok(out),
                Err(_) => run_spicetify(&["apply"]),
            }
        }
        Err(err) => Err(err),
    }
}

pub fn restore_vanilla() -> Result<String, String> {
    stop_spotify()?;
    run_spicetify(&["restore"])
}

pub fn create_backup_only() -> Result<String, String> {
    stop_spotify()?;
    run_spicetify(&["backup"])
}

pub fn apply_only() -> Result<String, String> {
    stop_spotify()?;
    run_spicetify(&["apply"])
}

pub fn hot_update() -> Result<String, String> {
    run_spicetify(&["update"])
}

pub fn clear_backup() -> Result<String, String> {
    run_spicetify(&["backup", "clear"])
}

pub fn set_theme(theme: &str, color_scheme: &str) -> Result<String, String> {
    let clean_theme = validate_item_name(theme)?;
    if color_scheme.trim().is_empty() {
        run_spicetify(&["config", "current_theme", &clean_theme])?;
    } else {
        let clean_scheme = validate_item_name(color_scheme)?;
        run_spicetify(&["config", "current_theme", &clean_theme, "color_scheme", &clean_scheme])?;
    }
    apply_only()
}

pub fn set_config_flag(key: &str, enabled: bool) -> Result<String, String> {
    match key {
        "inject_css" | "replace_colors" | "overwrite_assets" | "sidebar_config" => {}
        _ => return Err("Unsupported config flag".to_string()),
    }
    let val = if enabled { "1" } else { "0" };
    run_spicetify(&["config", key, val])?;
    apply_only()
}

pub fn toggle_extension(name: &str, enable: bool) -> Result<String, String> {
    let clean = validate_item_name(name)?;
    let arg = if enable { clean } else { format!("{clean}-") };
    run_spicetify(&["config", "extensions", &arg])?;
    apply_only()
}

pub fn uninstall_extension(name: &str) -> Result<String, String> {
    let clean = validate_item_name(name)?;
    let _ = run_spicetify(&["config", "extensions", &format!("{clean}-")]);
    let target = spicetify_userdata_dir().join("Extensions").join(&clean);
    if target.exists() && target.is_file() {
        fs::remove_file(&target).map_err(|e| format!("Failed deleting extension: {e}"))?;
    }
    apply_only()
}

pub fn toggle_custom_app(name: &str, enable: bool) -> Result<String, String> {
    let clean = validate_item_name(name)?;
    let arg = if enable { clean } else { format!("{clean}-") };
    run_spicetify(&["config", "custom_apps", &arg])?;
    apply_only()
}

pub fn uninstall_custom_app(name: &str) -> Result<String, String> {
    let clean = validate_item_name(name)?;
    let _ = run_spicetify(&["config", "custom_apps", &format!("{clean}-")]);
    let target = spicetify_userdata_dir().join("CustomApps").join(&clean);
    if target.exists() && target.is_dir() {
        fs::remove_dir_all(&target).map_err(|e| format!("Failed deleting custom app: {e}"))?;
    }
    apply_only()
}

pub fn uninstall_theme(name: &str) -> Result<String, String> {
    let clean = validate_item_name(name)?;
    let status = read_spicetify_status();
    if status.current_theme.eq_ignore_ascii_case(&clean) {
        let _ = run_spicetify(&["config", "current_theme", "marketplace"]);
    }
    let target = spicetify_userdata_dir().join("Themes").join(&clean);
    if target.exists() && target.is_dir() {
        fs::remove_dir_all(&target).map_err(|e| format!("Failed deleting theme: {e}"))?;
    }
    Ok(format!("Removed theme {clean}"))
}

/// Parse `config-xpui.ini` key-value map safely without shelling out.
pub fn parse_xpui_ini(ini_text: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for line in ini_text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('[') || trimmed.starts_with(';') || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = trimmed.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    map
}

/// Inspect color schemes from a theme's `color.ini`.
fn parse_color_schemes(color_ini: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(color_ini) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|l| {
            let t = l.trim();
            if t.starts_with('[') && t.ends_with(']') && t.len() > 2 {
                Some(t[1..t.len() - 1].trim().to_string())
            } else {
                None
            }
        })
        .collect()
}

/// Gather complete Spicetify status, themes, extensions, and custom apps.
pub fn read_spicetify_status() -> SpicetifyStatus {
    let bin = find_spicetify_bin();
    let cli_version = bin.as_ref().and_then(|b| {
        run_hidden_command(b, &["--version"])
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .filter(|s| !s.is_empty())
    });

    let user_dir = spicetify_userdata_dir();
    let ini_raw = fs::read_to_string(user_dir.join("config-xpui.ini")).unwrap_or_default();
    let ini = parse_xpui_ini(&ini_raw);

    let current_theme = ini.get("current_theme").cloned().unwrap_or_default();
    let color_scheme = ini.get("color_scheme").cloned().unwrap_or_default();
    let enabled_exts: Vec<String> = ini
        .get("extensions")
        .map(|s| s.split('|').filter(|x| !x.trim().is_empty()).map(|x| x.trim().to_string()).collect())
        .unwrap_or_default();
    let enabled_apps: Vec<String> = ini
        .get("custom_apps")
        .map(|s| s.split('|').filter(|x| !x.trim().is_empty()).map(|x| x.trim().to_string()).collect())
        .unwrap_or_default();

    let mut themes = Vec::new();
    if let Ok(entries) = fs::read_dir(user_dir.join("Themes")) {
        for e in entries.flatten() {
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                let name = e.file_name().to_string_lossy().to_string();
                let schemes = parse_color_schemes(&e.path().join("color.ini"));
                themes.push(ThemeItem {
                    active: name.eq_ignore_ascii_case(&current_theme),
                    name,
                    color_schemes: schemes,
                });
            }
        }
    }

    let mut extensions = Vec::new();
    if let Ok(entries) = fs::read_dir(user_dir.join("Extensions")) {
        for e in entries.flatten() {
            if e.file_type().map(|t| t.is_file()).unwrap_or(false) {
                let name = e.file_name().to_string_lossy().to_string();
                let enabled = enabled_exts.iter().any(|x| x == &name);
                extensions.push(ExtensionItem { name, enabled });
            }
        }
    }

    let mut custom_apps = Vec::new();
    if let Ok(entries) = fs::read_dir(user_dir.join("CustomApps")) {
        for e in entries.flatten() {
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                let name = e.file_name().to_string_lossy().to_string();
                let enabled = enabled_apps.iter().any(|x| x == &name);
                custom_apps.push(CustomAppItem { name, enabled });
            }
        }
    }

    let backup_dir = user_dir.join("Backup");
    let backup_exists = backup_dir.exists()
        && fs::read_dir(&backup_dir).map(|mut d| d.next().is_some()).unwrap_or(false);
    let marketplace_installed = user_dir.join("CustomApps").join("marketplace").exists();

    SpicetifyStatus {
        cli_installed: bin.is_some(),
        cli_version,
        cli_path: bin.map(|p| p.to_string_lossy().to_string()),
        user_data_dir: user_dir.to_string_lossy().to_string(),
        backup_exists,
        marketplace_installed,
        current_theme,
        color_scheme,
        inject_css: ini.get("inject_css").map(|v| v == "1").unwrap_or(false),
        replace_colors: ini.get("replace_colors").map(|v| v == "1").unwrap_or(false),
        overwrite_assets: ini.get("overwrite_assets").map(|v| v == "1").unwrap_or(false),
        sidebar_config: ini.get("sidebar_config").map(|v| v == "1").unwrap_or(false),
        themes,
        extensions,
        custom_apps,
    }
}

/// Export Spicetify config, themes, extensions, and custom apps into a portable ZIP backup.
pub fn export_backup_zip(dest_zip: &Path) -> Result<(), String> {
    let user_dir = spicetify_userdata_dir();
    let file = File::create(dest_zip).map_err(|e| format!("Failed creating backup zip: {e}"))?;
    let mut writer = zip::ZipWriter::new(file);
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    for rel in ["config-xpui.ini", "Themes", "Extensions", "CustomApps"] {
        let p = user_dir.join(rel);
        if p.is_file() {
            writer.start_file(rel, opts).map_err(|e| format!("Zip write error: {e}"))?;
            let bytes = fs::read(&p).map_err(|e| format!("Read error: {e}"))?;
            writer.write_all(&bytes).map_err(|e| format!("Write error: {e}"))?;
        } else if p.is_dir() {
            add_dir_to_zip(&mut writer, &user_dir, &p, opts)?;
        }
    }
    writer.finish().map_err(|e| format!("Zip finalize error: {e}"))?;
    Ok(())
}

fn add_dir_to_zip(
    writer: &mut zip::ZipWriter<File>,
    root: &Path,
    dir: &Path,
    opts: zip::write::SimpleFileOptions,
) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| format!("Read dir error: {e}"))? {
        let entry = entry.map_err(|e| format!("Dir entry error: {e}"))?;
        let path = entry.path();
        if path.is_dir() {
            add_dir_to_zip(writer, root, &path, opts)?;
        } else if path.is_file() {
            let rel = path
                .strip_prefix(root)
                .map_err(|e| format!("Prefix error: {e}"))?
                .to_string_lossy()
                .replace('\\', "/");
            writer.start_file(rel, opts).map_err(|e| format!("Zip file start error: {e}"))?;
            let mut f = File::open(&path).map_err(|e| format!("Open file error: {e}"))?;
            io::copy(&mut f, writer).map_err(|e| format!("Zip copy error: {e}"))?;
        }
    }
    Ok(())
}

/// Restore Spicetify config/themes/extensions from an exported backup ZIP.
pub fn import_backup_zip(src_zip: &Path) -> Result<String, String> {
    let user_dir = spicetify_userdata_dir();
    safe_extract_zip(src_zip, &user_dir)?;
    apply_only()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_xpui_ini() {
        let sample = r#"
[Setting]
current_theme = Sleek
color_scheme = Coral
inject_css = 1
replace_colors = 1
[AdditionalOptions]
extensions = adblock.js|shuffle+.js
custom_apps = marketplace
"#;
        let map = parse_xpui_ini(sample);
        assert_eq!(map.get("current_theme").map(String::as_str), Some("Sleek"));
        assert_eq!(map.get("color_scheme").map(String::as_str), Some("Coral"));
        assert_eq!(map.get("inject_css").map(String::as_str), Some("1"));
        assert_eq!(map.get("custom_apps").map(String::as_str), Some("marketplace"));
    }
}
