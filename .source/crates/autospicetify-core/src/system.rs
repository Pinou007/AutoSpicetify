//! OS integration: startup registration, shortcut replacement, Windows Programs registry, and Spicetify launch flow.

use crate::config::{append_local_log, load_config, save_config, AutoSpicetifyConfig, StartupMode};
use crate::{APP_VERSION, PUBLISHER, WEBSITE_URL};
use crate::spicetify::{backup_and_apply, find_spicetify_bin, initialize_spicetify_config};
use crate::spotify::{detect_spotify_status, launch_spotify_client_with_opts};
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

/// Configure auto-launch of Spicetify at OS login.
pub fn set_startup_enabled(install_dir: &Path, enabled: bool) -> Result<(), String> {
    let mode = if enabled { StartupMode::Normal } else { StartupMode::Off };
    set_startup_mode(install_dir, &mode)
}

/// Configure auto-launch mode (`Off`, `Normal`, or `Minimized`) at OS login.
pub fn set_startup_mode(install_dir: &Path, mode: &StartupMode) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
        let (run_key, _) = hkcu
            .create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Run")
            .map_err(|e| format!("Failed opening Run key: {e}"))?;

        // Prevent vanilla Spotify from bypassing AutoSpicetify on startup
        let _ = run_key.delete_value("Spotify");

        match mode {
            StartupMode::Off => {
                let _ = run_key.delete_value("Spicetify");
            }
            StartupMode::Normal => {
                let exe = install_dir.join("Spicetify.exe");
                let val = format!("\"{}\"", exe.to_string_lossy());
                run_key
                    .set_value("Spicetify", &val)
                    .map_err(|e| format!("Failed writing Spicetify Run key: {e}"))?;
            }
            StartupMode::Minimized => {
                let exe = install_dir.join("Spicetify.exe");
                let val = format!("\"{}\" --minimized", exe.to_string_lossy());
                run_key
                    .set_value("Spicetify", &val)
                    .map_err(|e| format!("Failed writing Spicetify Run key: {e}"))?;
            }
        }
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let agents_dir = dirs::home_dir()
            .ok_or("No home dir")?
            .join("Library/LaunchAgents");
        let plist_path = agents_dir.join("fr.pino007.autospicetify.launcher.plist");
        if *mode != StartupMode::Off {
            fs::create_dir_all(&agents_dir).map_err(|e| format!("LaunchAgents dir error: {e}"))?;
            let bin = install_dir.join("Spicetify");
            let extra = if *mode == StartupMode::Minimized {
                "\n        <string>--minimized</string>"
            } else {
                ""
            };
            let plist = format!(
                r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>fr.pino007.autospicetify.launcher</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>{}
    </array>
    <key>RunAtLoad</key>
    <true/>
</dict>
</plist>
"#,
                bin.to_string_lossy(),
                extra
            );
            fs::write(&plist_path, plist).map_err(|e| format!("Write LaunchAgent error: {e}"))?;
        } else if plist_path.exists() {
            let _ = fs::remove_file(&plist_path);
        }
        Ok(())
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = (install_dir, mode);
        Ok(())
    }
}

/// Create Spicetify & AutoSpicetify shortcuts (keeping Spotify.lnk unless `replace_spotify_shortcut` is enabled).
pub fn install_shortcuts_and_programs(install_dir: &Path) -> Result<(), String> {
    let cfg = load_config();
    #[cfg(target_os = "windows")]
    {
        let spicetify_exe = install_dir.join("Spicetify.exe");
        let auto_exe = install_dir.join("AutoSpicetify.exe");
        let spicetify_ico = install_dir.join("spicetify.ico");
        let auto_ico = install_dir.join("autospicetify.ico");

        for dir in windows_shortcut_dirs() {
            if cfg.replace_spotify_shortcut {
                let old_spotify = dir.join("Spotify.lnk");
                if old_spotify.exists() {
                    let _ = fs::remove_file(&old_spotify);
                }
            }
            let spicetify_lnk = dir.join("Spicetify.lnk");
            let _ = create_windows_shortcut(
                &spicetify_lnk,
                &spicetify_exe,
                &spicetify_ico,
                "Launch Spotify with Spicetify (auto-restored by AutoSpicetify)",
            );
        }

        // Create AutoSpicetify shortcut in Start Menu and User Desktop
        if let Some(desktop) = dirs::desktop_dir() {
            let _ = create_windows_shortcut(
                &desktop.join("AutoSpicetify.lnk"),
                &auto_exe,
                &auto_ico,
                "Configure AutoSpicetify & Spicetify",
            );
        }
        if let Some(start_programs) = windows_user_start_programs() {
            let _ = create_windows_shortcut(
                &start_programs.join("AutoSpicetify.lnk"),
                &auto_exe,
                &auto_ico,
                "Configure AutoSpicetify & Spicetify",
            );
        }
        if let Some(common_programs) = windows_common_start_programs() {
            let _ = create_windows_shortcut(
                &common_programs.join("AutoSpicetify.lnk"),
                &auto_exe,
                &auto_ico,
                "Configure AutoSpicetify & Spicetify",
            );
        }

        register_windows_uninstall_entries(install_dir)?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        let _ = install_dir;
        Ok(())
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = install_dir;
        Ok(())
    }
}

/// Enable or disable replacing the Windows Spotify shortcut with Spicetify.
pub fn set_replace_spotify_shortcut(install_dir: &Path, replace: bool) {
    #[cfg(target_os = "windows")]
    {
        for dir in windows_shortcut_dirs() {
            let spot_lnk = dir.join("Spotify.lnk");
            if replace {
                if spot_lnk.exists() {
                    let _ = fs::remove_file(&spot_lnk);
                }
            } else if !spot_lnk.exists() {
                if let Some(spot_exe) = crate::spotify::spotify_exe_path() {
                    let _ = create_windows_shortcut(&spot_lnk, &spot_exe, &spot_exe, "Spotify");
                }
            }
        }
        let _ = install_dir;
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (install_dir, replace);
    }
}

/// Lightweight shortcut repair if a Spotify update recreated `Spotify.lnk`.
pub fn repair_shortcuts_if_needed(install_dir: &Path) {
    let cfg = load_config();
    #[cfg(target_os = "windows")]
    {
        let spicetify_exe = install_dir.join("Spicetify.exe");
        let spicetify_ico = install_dir.join("spicetify.ico");
        if !spicetify_exe.exists() {
            return;
        }
        for dir in windows_shortcut_dirs() {
            if cfg.replace_spotify_shortcut {
                let old_spotify = dir.join("Spotify.lnk");
                if old_spotify.exists() {
                    let _ = fs::remove_file(&old_spotify);
                }
            }
            let spicetify_lnk = dir.join("Spicetify.lnk");
            if !spicetify_lnk.exists() {
                let _ = create_windows_shortcut(
                    &spicetify_lnk,
                    &spicetify_exe,
                    &spicetify_ico,
                    "Launch Spotify with Spicetify (auto-restored by AutoSpicetify)",
                );
            }
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (install_dir, cfg);
    }
}

#[cfg(target_os = "windows")]
fn windows_user_start_programs() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join(r"Microsoft\Windows\Start Menu\Programs"))
}

#[cfg(target_os = "windows")]
fn windows_common_start_programs() -> Option<PathBuf> {
    std::env::var("ProgramData")
        .ok()
        .map(|d| PathBuf::from(d).join(r"Microsoft\Windows\Start Menu\Programs"))
}

#[cfg(target_os = "windows")]
fn windows_shortcut_dirs() -> Vec<PathBuf> {
    let mut dirs_list = Vec::new();
    if let Some(d) = dirs::desktop_dir() {
        dirs_list.push(d);
    }
    if let Ok(pub_dir) = std::env::var("PUBLIC") {
        let p = PathBuf::from(pub_dir).join("Desktop");
        if p.exists() {
            dirs_list.push(p);
        }
    }
    if let Some(p) = windows_user_start_programs() {
        dirs_list.push(p);
    }
    if let Some(p) = windows_common_start_programs() {
        dirs_list.push(p);
    }
    dirs_list
}

#[cfg(target_os = "windows")]
fn create_windows_shortcut(
    lnk_path: &Path,
    target_path: &Path,
    icon_path: &Path,
    description: &str,
) -> Result<(), String> {
    if let Some(parent) = lnk_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let work_dir = target_path
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_default();

    // Pass all paths via environment variables to avoid shell/PowerShell quoting injection
    let out = std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            "$s=(New-Object -COM WScript.Shell).CreateShortcut($env:ASP_LNK);$s.TargetPath=$env:ASP_TGT;$s.WorkingDirectory=$env:ASP_WRK;$s.IconLocation=$env:ASP_ICO;$s.Description=$env:ASP_DSC;$s.Save()",
        ])
        .env("ASP_LNK", lnk_path)
        .env("ASP_TGT", target_path)
        .env("ASP_WRK", &work_dir)
        .env("ASP_ICO", if icon_path.exists() { icon_path.as_os_str() } else { target_path.as_os_str() })
        .env("ASP_DSC", description)
        .creation_flags(crate::security::CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Shortcut creation failed: {e}"))?;

    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).to_string())
    }
}

#[cfg(target_os = "windows")]
fn register_windows_uninstall_entries(install_dir: &Path) -> Result<(), String> {
    let uninstaller = install_dir.join("AutoSpicetify-Uninstaller.exe");
    let auto_ico = install_dir.join("autospicetify.ico");
    let spice_ico = install_dir.join("spicetify.ico");
    let install_str = install_dir.to_string_lossy().to_string();

    // Try HKLM first (when running elevated), fall back to HKCU
    let root = match winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE)
        .create_subkey(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall")
    {
        Ok((k, _)) => k,
        Err(_) => winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
            .create_subkey(r"Software\Microsoft\Windows\CurrentVersion\Uninstall")
            .map_err(|e| format!("Uninstall key error: {e}"))?
            .0,
    };

    // Entry 1: AutoSpicetify (Configuration Manager & Guardian)
    if let Ok((k, _)) = root.create_subkey("AutoSpicetify") {
        let _ = k.set_value("DisplayName", &"AutoSpicetify");
        let _ = k.set_value("DisplayVersion", &APP_VERSION);
        let _ = k.set_value("Publisher", &PUBLISHER);
        let _ = k.set_value("URLInfoAbout", &WEBSITE_URL);
        let _ = k.set_value("InstallLocation", &install_str);
        let _ = k.set_value("DisplayIcon", &auto_ico.to_string_lossy().to_string());
        let _ = k.set_value("UninstallString", &format!("\"{}\"", uninstaller.to_string_lossy()));
        let _ = k.set_value("QuietUninstallString", &format!("\"{}\" --silent", uninstaller.to_string_lossy()));
        let _ = k.set_value("NoModify", &1u32);
        let _ = k.set_value("NoRepair", &1u32);
    }

    // Entry 2: Spicetify (Launcher replacing Spotify)
    if let Ok((k, _)) = root.create_subkey("Spicetify") {
        let _ = k.set_value("DisplayName", &"Spicetify (via AutoSpicetify)");
        let _ = k.set_value("DisplayVersion", &APP_VERSION);
        let _ = k.set_value("Publisher", &PUBLISHER);
        let _ = k.set_value("URLInfoAbout", &"https://spicetify.app");
        let _ = k.set_value("InstallLocation", &install_str);
        let _ = k.set_value("DisplayIcon", &spice_ico.to_string_lossy().to_string());
        let _ = k.set_value("UninstallString", &format!("\"{}\"", uninstaller.to_string_lossy()));
        let _ = k.set_value("NoModify", &1u32);
        let _ = k.set_value("NoRepair", &1u32);
    }

    Ok(())
}

/// Remove all AutoSpicetify shortcuts, startup keys, and Windows Uninstall entries.
pub fn cleanup_shortcuts_and_registry(install_dir: &Path) {
    let _ = set_startup_enabled(install_dir, false);
    #[cfg(target_os = "windows")]
    {
        for dir in windows_shortcut_dirs() {
            let _ = fs::remove_file(dir.join("Spicetify.lnk"));
            let _ = fs::remove_file(dir.join("AutoSpicetify.lnk"));
        }
        for hkey in [
            winreg::enums::HKEY_LOCAL_MACHINE,
            winreg::enums::HKEY_CURRENT_USER,
        ] {
            let sub = if hkey == winreg::enums::HKEY_LOCAL_MACHINE {
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"
            } else {
                r"Software\Microsoft\Windows\CurrentVersion\Uninstall"
            };
            if let Ok(k) = winreg::RegKey::predef(hkey).open_subkey_with_flags(
                sub,
                winreg::enums::KEY_WRITE,
            ) {
                let _ = k.delete_subkey_all("AutoSpicetify");
                let _ = k.delete_subkey_all("Spicetify");
            }
        }
    }
}

/// Full launch flow executed whenever the user opens `Spicetify`.
pub fn launch_spicetify_flow(status_cb: &mut dyn FnMut(&str)) -> Result<(), String> {
    launch_spicetify_flow_opts(false, status_cb)
}

pub fn launch_spicetify_flow_opts(minimized: bool, status_cb: &mut dyn FnMut(&str)) -> Result<(), String> {
    let mut cfg: AutoSpicetifyConfig = load_config();
    let install_dir = PathBuf::from(&cfg.install_dir);

    if cfg.repair_shortcuts_on_launch {
        repair_shortcuts_if_needed(&install_dir);
    }

    let sp_status = detect_spotify_status();
    if !sp_status.is_running {
        let version_changed = sp_status.version.is_some()
            && sp_status.version != cfg.last_patched_spotify_version;

        let needs_patch = cfg.always_reapply_on_launch || version_changed || !cfg.smart_patch_only_on_update;
        if needs_patch && find_spicetify_bin().is_some() {
            status_cb("Restoring & applying Spicetify...");
            append_local_log(&cfg, "Running spicetify backup apply before launching Spotify");
            let _ = initialize_spicetify_config();
            match backup_and_apply() {
                Ok(_) => {
                    cfg.last_patched_spotify_version = sp_status.version.clone();
                    let _ = save_config(&cfg);
                }
                Err(err) => {
                    append_local_log(&cfg, &format!("backup_and_apply warning: {err}"));
                }
            }
        }
    }

    status_cb("Opening Spicetify...");
    launch_spotify_client_with_opts(minimized)
}

/// Terminate running AutoSpicetify, Spicetify, and Spotify processes so locked binaries can be updated or removed.
pub fn kill_conflicting_processes() {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("taskkill")
            .args([
                "/F",
                "/T",
                "/IM",
                "AutoSpicetify.exe",
                "/IM",
                "Spicetify.exe",
                "/IM",
                "Spotify.exe",
                "/IM",
                "spicetify.exe",
            ])
            .creation_flags(crate::security::CREATE_NO_WINDOW)
            .output();
    }
    #[cfg(target_os = "macos")]
    {
        for proc_name in ["AutoSpicetify", "Spicetify", "Spotify", "spicetify"] {
            let _ = std::process::Command::new("pkill")
                .args(["-9", "-x", proc_name])
                .output();
        }
    }
    std::thread::sleep(std::time::Duration::from_millis(250));
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AppUpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub update_available: bool,
    pub download_url: String,
    pub release_url: String,
}

/// Check GitHub (`Pinou007/AutoSpicetify`) for a newer or different release version.
pub fn check_github_update() -> Result<AppUpdateInfo, String> {
    let current = APP_VERSION.trim_start_matches('v').to_string();
    let default_release_url = "https://github.com/Pinou007/AutoSpicetify/releases/latest".to_string();
    let default_installer_url =
        "https://github.com/Pinou007/AutoSpicetify/releases/latest/download/AutoSpicetify-Installer.exe"
            .to_string();

    // 1. Try GitHub Releases API first
    if let Ok(raw) = crate::security::secure_get_text(
        "https://api.github.com/repos/Pinou007/AutoSpicetify/releases/latest",
    ) {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(tag) = json.get("tag_name").and_then(|v| v.as_str()) {
                let latest = tag.trim().trim_start_matches('v').to_string();
                let release_url = json
                    .get("html_url")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&default_release_url)
                    .to_string();
                let mut dl_url = default_installer_url.clone();
                if let Some(assets) = json.get("assets").and_then(|v| v.as_array()) {
                    for a in assets {
                        let name = a.get("name").and_then(|v| v.as_str()).unwrap_or("");
                        if name.eq_ignore_ascii_case("AutoSpicetify-Installer.exe") {
                            if let Some(u) = a.get("browser_download_url").and_then(|v| v.as_str()) {
                                dl_url = u.to_string();
                                break;
                            }
                        }
                    }
                }
                return Ok(AppUpdateInfo {
                    update_available: !latest.is_empty() && latest != current,
                    current_version: current,
                    latest_version: latest,
                    download_url: dl_url,
                    release_url,
                });
            }
        }
    }

    // 2. Fallback to raw version.json on main branch
    let raw = crate::security::secure_get_text(
        "https://raw.githubusercontent.com/Pinou007/AutoSpicetify/main/version.json",
    )?;
    let json: serde_json::Value =
        serde_json::from_str(&raw).map_err(|e| format!("Invalid version.json: {e}"))?;
    let latest = json
        .get("version")
        .and_then(|v| v.as_str())
        .unwrap_or(&current)
        .trim()
        .trim_start_matches('v')
        .to_string();
    let release_url = json
        .get("release_url")
        .and_then(|v| v.as_str())
        .unwrap_or(&default_release_url)
        .to_string();
    let dl_url = json
        .get("installer_url")
        .and_then(|v| v.as_str())
        .unwrap_or(&default_installer_url)
        .to_string();

    Ok(AppUpdateInfo {
        update_available: !latest.is_empty() && latest != current,
        current_version: current,
        latest_version: latest,
        download_url: dl_url,
        release_url,
    })
}

/// Download the updated installer from GitHub and launch it.
pub fn download_and_launch_update(download_url: &str) -> Result<(), String> {
    let dest = std::env::temp_dir().join("AutoSpicetify-Update-Installer.exe");
    crate::security::secure_download_to_file(download_url, &dest)?;

    #[cfg(target_os = "windows")]
    {
        // Use ShellExecute via powershell Start-Process so UAC prompt is cleanly raised.
        std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                "Start-Process -FilePath $env:ASP_UPD_EXE",
            ])
            .env("ASP_UPD_EXE", &dest)
            .creation_flags(crate::security::CREATE_NO_WINDOW)
            .spawn()
            .map_err(|e| format!("Failed launching update installer: {e}"))?;
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(&dest).spawn();
    }
    Ok(())
}
