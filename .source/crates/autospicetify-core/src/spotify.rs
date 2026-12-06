//! Spotify detection, Store/Desktop uninstallation, and official non-Store installation.

use crate::security::{run_hidden_command, secure_download_to_file};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[cfg(target_os = "macos")]
use crate::security::safe_extract_zip;

pub const SPOTIFY_FULL_SETUP_WIN: &str = "https://download.scdn.co/SpotifyFullSetup.exe";
pub const SPOTIFY_WEB_SETUP_WIN: &str = "https://download.scdn.co/SpotifySetup.exe";
pub const SPOTIFY_INSTALLER_MAC: &str = "https://download.scdn.co/SpotifyInstaller.zip";

#[derive(Debug, Clone, Serialize)]
pub struct SpotifyStatus {
    pub desktop_installed: bool,
    pub store_installed: bool,
    pub exe_path: Option<String>,
    pub version: Option<String>,
    pub is_running: bool,
}

/// Locate the standard non-Store Spotify executable.
pub fn spotify_exe_path() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        if let Some(roaming) = dirs::config_dir() {
            let candidate = roaming.join("Spotify").join("Spotify.exe");
            if candidate.exists() {
                return Some(candidate);
            }
        }
        if let Ok(appdata) = std::env::var("APPDATA") {
            let candidate = PathBuf::from(appdata).join("Spotify").join("Spotify.exe");
            if candidate.exists() {
                return Some(candidate);
            }
        }
        None
    }
    #[cfg(target_os = "macos")]
    {
        let app = PathBuf::from("/Applications/Spotify.app/Contents/MacOS/Spotify");
        if app.exists() {
            return Some(app);
        }
        if let Some(home) = dirs::home_dir() {
            let user_app = home.join("Applications/Spotify.app/Contents/MacOS/Spotify");
            if user_app.exists() {
                return Some(user_app);
            }
        }
        None
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        None
    }
}

/// Detect whether the Microsoft Store (UWP/MSIX) Spotify package is installed.
pub fn is_windows_store_spotify_installed() -> bool {
    #[cfg(target_os = "windows")]
    {
        let ps = Path::new("powershell.exe");
        let args = [
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            "if (Get-AppxPackage -Name '*Spotify*' -ErrorAction SilentlyContinue) { 'FOUND' }",
        ];
        if let Ok(out) = run_hidden_command(ps, &args) {
            let stdout = String::from_utf8_lossy(&out.stdout);
            return stdout.contains("FOUND");
        }
        false
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// Read installed Spotify version string if available.
pub fn get_spotify_version() -> Option<String> {
    let exe = spotify_exe_path()?;
    #[cfg(target_os = "windows")]
    {
        let ps = Path::new("powershell.exe");
        let script = format!(
            "(Get-Item -LiteralPath '{}' -ErrorAction SilentlyContinue).VersionInfo.ProductVersion",
            exe.to_string_lossy().replace('\'', "''")
        );
        let args = ["-NoProfile", "-NonInteractive", "-Command", &script];
        if let Ok(out) = run_hidden_command(ps, &args) {
            let ver = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !ver.is_empty() {
                return Some(ver);
            }
        }
        None
    }
    #[cfg(target_os = "macos")]
    {
        let plist = exe.parent()?.parent()?.join("Info.plist");
        let out = run_hidden_command(
            Path::new("defaults"),
            &["read", &plist.to_string_lossy(), "CFBundleShortVersionString"],
        )
        .ok()?;
        let ver = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if ver.is_empty() { None } else { Some(ver) }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        None
    }
}

/// Check if Spotify process is currently running.
pub fn is_spotify_running() -> bool {
    #[cfg(target_os = "windows")]
    {
        if let Ok(out) = run_hidden_command(
            Path::new("tasklist"),
            &["/FI", "IMAGENAME eq Spotify.exe", "/NH"],
        ) {
            let s = String::from_utf8_lossy(&out.stdout);
            return s.to_ascii_lowercase().contains("spotify.exe");
        }
        false
    }
    #[cfg(target_os = "macos")]
    {
        run_hidden_command(Path::new("pgrep"), &["-x", "Spotify"])
            .map(|o| o.status.success())
            .unwrap_or(false)
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        false
    }
}

/// Gather complete Spotify installation status.
pub fn detect_spotify_status() -> SpotifyStatus {
    let exe = spotify_exe_path();
    SpotifyStatus {
        desktop_installed: exe.is_some(),
        store_installed: is_windows_store_spotify_installed(),
        exe_path: exe.map(|p| p.to_string_lossy().to_string()),
        version: get_spotify_version(),
        is_running: is_spotify_running(),
    }
}

/// Gracefully or forcefully stop Spotify before patching or uninstalling.
pub fn stop_spotify() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        if is_spotify_running() {
            let _ = run_hidden_command(Path::new("taskkill"), &["/F", "/IM", "Spotify.exe"]);
            std::thread::sleep(Duration::from_millis(800));
        }
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        if is_spotify_running() {
            let _ = run_hidden_command(Path::new("pkill"), &["-x", "Spotify"]);
            std::thread::sleep(Duration::from_millis(800));
        }
        Ok(())
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        Ok(())
    }
}

/// Remove Microsoft Store Spotify AND/OR existing Desktop Spotify cleanly.
pub fn uninstall_existing_spotify(progress: &mut dyn FnMut(&str)) -> Result<(), String> {
    stop_spotify()?;

    #[cfg(target_os = "windows")]
    {
        if is_windows_store_spotify_installed() {
            progress("Removing Microsoft Store Spotify package...");
            let ps = Path::new("powershell.exe");
            let args = [
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                "Get-AppxPackage -AllUsers *Spotify* | Remove-AppxPackage -AllUsers -ErrorAction SilentlyContinue; Get-AppxPackage *Spotify* | Remove-AppxPackage -ErrorAction SilentlyContinue",
            ];
            let _ = run_hidden_command(ps, &args);
        }

        if let Some(exe) = spotify_exe_path() {
            progress("Uninstalling existing Spotify desktop client...");
            if let Some(dir) = exe.parent() {
                let uninst = dir.join("Uninstall.exe");
                if uninst.exists() {
                    let _ = run_hidden_command(&uninst, &["/S"]);
                    std::thread::sleep(Duration::from_secs(2));
                }
                let _ = fs::remove_dir_all(dir);
            }
        }
        if let Some(local) = dirs::data_local_dir() {
            let cache_dir = local.join("Spotify");
            if cache_dir.exists() {
                let _ = fs::remove_dir_all(cache_dir);
            }
        }
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let app = Path::new("/Applications/Spotify.app");
        if app.exists() {
            progress("Removing existing Spotify.app...");
            fs::remove_dir_all(app).map_err(|e| format!("Failed removing Spotify.app: {e}"))?;
        }
        Ok(())
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = progress;
        Ok(())
    }
}

/// Download and silently install official non-Store Desktop Spotify.
pub fn install_official_desktop_spotify(progress: &mut dyn FnMut(&str)) -> Result<PathBuf, String> {
    stop_spotify()?;

    #[cfg(target_os = "windows")]
    {
        let temp_dir = std::env::temp_dir().join("AutoSpicetifySetup");
        fs::create_dir_all(&temp_dir).map_err(|e| format!("Temp dir error: {e}"))?;
        let setup_path = temp_dir.join("SpotifyFullSetup.exe");

        progress("Downloading official Spotify Desktop installer...");
        if secure_download_to_file(SPOTIFY_FULL_SETUP_WIN, &setup_path).is_err() {
            progress("Retrying with Spotify web setup...");
            let web_setup = temp_dir.join("SpotifySetup.exe");
            secure_download_to_file(SPOTIFY_WEB_SETUP_WIN, &web_setup)?;
            progress("Installing Spotify Desktop silently...");
            let _ = run_hidden_command(&web_setup, &["/silent", "/skip-app-launch"]);
        } else {
            progress("Installing Spotify Desktop silently...");
            let _ = run_hidden_command(&setup_path, &["/silent", "/skip-app-launch"]);
        }

        // Wait up to 90s for Spotify.exe to appear
        let deadline = Instant::now() + Duration::from_secs(90);
        while Instant::now() < deadline {
            if let Some(exe) = spotify_exe_path() {
                // Ensure setup didn't auto-launch Spotify
                std::thread::sleep(Duration::from_secs(2));
                let _ = stop_spotify();
                let _ = fs::remove_dir_all(&temp_dir);
                return Ok(exe);
            }
            std::thread::sleep(Duration::from_millis(800));
        }
        Err("Timed out waiting for Spotify Desktop installation to complete".to_string())
    }

    #[cfg(target_os = "macos")]
    {
        let temp_dir = std::env::temp_dir().join("AutoSpicetifySetup");
        fs::create_dir_all(&temp_dir).map_err(|e| format!("Temp dir error: {e}"))?;
        let zip_path = temp_dir.join("SpotifyInstaller.zip");
        progress("Downloading official Spotify macOS installer...");
        secure_download_to_file(SPOTIFY_INSTALLER_MAC, &zip_path)?;
        progress("Extracting Spotify installer...");
        crate::security::safe_extract_zip(&zip_path, &temp_dir)?;
        let installer_app = temp_dir.join("Install Spotify.app");
        if installer_app.exists() {
            progress("Running Spotify installer...");
            let bin = installer_app.join("Contents/MacOS/Install Spotify");
            let _ = run_hidden_command(&bin, &[]);
        }
        let deadline = Instant::now() + Duration::from_secs(120);
        while Instant::now() < deadline {
            if let Some(exe) = spotify_exe_path() {
                let _ = stop_spotify();
                let _ = fs::remove_dir_all(&temp_dir);
                return Ok(exe);
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        Err("Timed out waiting for Spotify.app installation on macOS".to_string())
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = progress;
        Err("Unsupported OS".to_string())
    }
}

/// Launch installed Spotify Desktop client (detached, no console window).
pub fn launch_spotify_client() -> Result<(), String> {
    launch_spotify_client_with_opts(false)
}

/// Launch installed Spotify Desktop client, optionally minimized.
pub fn launch_spotify_client_with_opts(minimized: bool) -> Result<(), String> {
    let exe = spotify_exe_path().ok_or("Spotify Desktop is not installed")?;
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let mut cmd = std::process::Command::new(&exe);
        if minimized {
            cmd.arg("--minimized");
        }
        cmd.creation_flags(crate::security::CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Failed launching Spotify: {e}"))?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let mut cmd = std::process::Command::new("open");
        if minimized {
            cmd.arg("-g");
        }
        cmd.args(["-a", "/Applications/Spotify.app"])
            .spawn()
            .map_err(|e| format!("Failed opening Spotify.app: {e}"))?;
        Ok(())
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = (exe, minimized);
        Err("Unsupported OS".to_string())
    }
}

/// Read key-value settings from Spotify's `prefs` file.
pub fn read_spotify_prefs() -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    let Some(roaming) = dirs::config_dir() else { return map; };
    let prefs_path = roaming.join("Spotify").join("prefs");
    let Ok(raw) = fs::read_to_string(prefs_path) else { return map; };
    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = t.split_once('=') {
            map.insert(k.trim().to_string(), v.trim().trim_matches('"').to_string());
        }
    }
    map
}

/// Update a single preference in Spotify's `prefs` file safely.
pub fn write_spotify_pref(key: &str, value: &str, is_string: bool) -> Result<(), String> {
    let allowed = [
        "language",
        "app.autostart-mode",
        "audio.explicit_filter",
        "audio.autoplay",
        "audio.normalize_v2",
        "ui.compact_mode",
        "app.enable_hardware_acceleration",
    ];
    if !allowed.contains(&key) {
        return Err("Unsupported Spotify preference key".to_string());
    }
    let roaming = dirs::config_dir().ok_or("No config dir")?;
    let spotify_dir = roaming.join("Spotify");
    fs::create_dir_all(&spotify_dir).map_err(|e| format!("Dir error: {e}"))?;
    let prefs_path = spotify_dir.join("prefs");
    let existing = fs::read_to_string(&prefs_path).unwrap_or_default();

    let formatted = if is_string {
        format!("{key}=\"{}\"", value.replace('"', ""))
    } else {
        let bool_val = if value == "true" || value == "1" { "true" } else { "false" };
        format!("{key}={bool_val}")
    };

    let mut lines: Vec<String> = existing.lines().map(|s| s.to_string()).collect();
    let mut replaced = false;
    for l in &mut lines {
        if let Some((k, _)) = l.split_once('=') {
            if k.trim() == key {
                *l = formatted.clone();
                replaced = true;
                break;
            }
        }
    }
    if !replaced {
        lines.push(formatted);
    }
    fs::write(&prefs_path, lines.join("\n") + "\n").map_err(|e| format!("Write prefs failed: {e}"))
}
