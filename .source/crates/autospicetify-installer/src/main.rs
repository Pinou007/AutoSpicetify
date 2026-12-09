#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use autospicetify_core::{config, security, spicetify, spotify, system};
use serde::Deserialize;
use serde_json::{json, Value};
use std::fs::{self, File};
use std::io;
#[cfg(feature = "embed-payload")]
use std::io::Cursor;
use std::path::{Path, PathBuf};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::WindowBuilder;
use wry::{WebContext, WebViewBuilder};

const STYLES_CSS: &str = include_str!("../../../ui/styles.css");
const I18N_JS: &str = include_str!("../../../ui/i18n.js");
const INSTALLER_HTML: &str = include_str!("../../../ui/installer.html");
const SPICETIFY_ICO: &[u8] = include_bytes!("../../../assets/icons/spicetify.ico");
const AUTOSPICETIFY_ICO: &[u8] = include_bytes!("../../../assets/icons/autospicetify.ico");
const AUTOSPICETIFY_RGBA64: &[u8] = include_bytes!("../../../assets/icons/autospicetify-64.rgba");

#[cfg(feature = "embed-payload")]
const PAYLOAD_ZIP: &[u8] = include_bytes!("../../../dist/payload.zip");

#[derive(Debug)]
enum UserEvent {
    IpcReply(Value),
    Progress(Value),
    WinDrag,
    WinMinimize,
    WinClose,
}

#[derive(Debug, Deserialize)]
struct IpcReq {
    id: u64,
    cmd: String,
    #[serde(default)]
    payload: Value,
}

#[derive(Debug, Deserialize)]
struct InstallOpts {
    language: String,
    install_dir: String,
    startup_mode: String,
    install_marketplace: bool,
    accepted_terms: bool,
}

fn emit_progress(proxy: &EventLoopProxy<UserEvent>, percent: u8, message: &str, done: bool, error: Option<&str>) {
    config::append_install_log(message);
    let ev = json!({
        "event": "install_progress",
        "data": {
            "percent": percent,
            "message": message,
            "done": done,
            "error": error
        }
    });
    let _ = proxy.send_event(UserEvent::Progress(ev));
}

fn write_resilient_file(path: &Path, bytes: Option<&[u8]>, mut reader: Option<&mut dyn io::Read>) -> Result<(), String> {
    let write_to = |target: &Path, bytes_opt: Option<&[u8]>, rdr_opt: &mut Option<&mut dyn io::Read>| -> io::Result<()> {
        let mut f = File::create(target)?;
        if let Some(b) = bytes_opt {
            use std::io::Write;
            f.write_all(b)?;
        } else if let Some(r) = rdr_opt.as_deref_mut() {
            io::copy(r, &mut f)?;
        }
        Ok(())
    };

    if bytes.is_some() {
        if let Err(first_err) = write_to(path, bytes, &mut None) {
            if matches!(first_err.raw_os_error(), Some(32) | Some(5)) || first_err.kind() == io::ErrorKind::PermissionDenied {
                system::kill_conflicting_processes();
                if write_to(path, bytes, &mut None).is_ok() {
                    return Ok(());
                }
                let old_path = path.with_extension("old");
                let _ = fs::remove_file(&old_path);
                let _ = fs::rename(path, &old_path);
                return write_to(path, bytes, &mut None).map_err(|e| format!("Write payload error ({}): {e}", path.display()));
            }
            return Err(format!("Write payload error ({}): {first_err}", path.display()));
        }
        return Ok(());
    }

    // Streaming reader (cannot rewind, so clear lock BEFORE opening file)
    if path.exists() {
        if File::options().write(true).open(path).is_err() {
            system::kill_conflicting_processes();
            if File::options().write(true).open(path).is_err() {
                let old_path = path.with_extension("old");
                let _ = fs::remove_file(&old_path);
                let _ = fs::rename(path, &old_path);
            }
        }
    }
    write_to(path, None, &mut reader).map_err(|e| format!("Write payload error ({}): {e}", path.display()))
}

fn deploy_binaries(install_dir: &Path) -> Result<(), String> {
    system::kill_conflicting_processes();
    fs::create_dir_all(install_dir).map_err(|e| format!("Failed creating install directory: {e}"))?;
    write_resilient_file(&install_dir.join("spicetify.ico"), Some(SPICETIFY_ICO), None)?;
    write_resilient_file(&install_dir.join("autospicetify.ico"), Some(AUTOSPICETIFY_ICO), None)?;

    #[cfg(feature = "embed-payload")]
    {
        let cursor = Cursor::new(PAYLOAD_ZIP);
        let mut archive = zip::ZipArchive::new(cursor).map_err(|e| format!("Payload zip error: {e}"))?;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).map_err(|e| format!("Payload entry error: {e}"))?;
            let raw = entry.enclosed_name().ok_or("Unsafe payload entry")?;
            let rel = security::safe_archive_subpath(&raw).ok_or("Unsafe payload path")?;
            let out_path = install_dir.join(rel);
            if !entry.is_dir() {
                if let Some(p) = out_path.parent() {
                    fs::create_dir_all(p).map_err(|e| format!("Mkdir error: {e}"))?;
                }
                write_resilient_file(&out_path, None, Some(&mut entry))?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if let Ok(m) = fs::metadata(&out_path) {
                        let mut perms = m.permissions();
                        perms.set_mode(0o755);
                        let _ = fs::set_permissions(&out_path, perms);
                    }
                }
            }
        }
    }

    #[cfg(not(feature = "embed-payload"))]
    {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(bin_dir) = exe.parent() {
                for name in ["Spicetify.exe", "AutoSpicetify.exe", "AutoSpicetify-Uninstaller.exe", "Spicetify", "AutoSpicetify", "AutoSpicetify-Uninstaller"] {
                    let src = bin_dir.join(name);
                    if src.exists() {
                        let _ = fs::copy(&src, install_dir.join(name));
                    }
                }
            }
        }
    }

    Ok(())
}

fn run_installation(proxy: &EventLoopProxy<UserEvent>, opts: InstallOpts) -> Result<PathBuf, String> {
    if !opts.accepted_terms {
        return Err("Terms must be accepted before installation".to_string());
    }
    let install_dir = if opts.install_dir.trim().is_empty() {
        config::default_install_dir()
    } else {
        PathBuf::from(opts.install_dir.trim())
    };

    emit_progress(proxy, 10, "Preparing installation...", false, None);
    system::kill_conflicting_processes();
    std::thread::sleep(std::time::Duration::from_millis(150));
    let sp_status = spotify::detect_spotify_status();
    if sp_status.store_installed {
        emit_progress(proxy, 20, "Removing Microsoft Store Spotify...", false, None);
        if let Err(e) = spotify::uninstall_existing_spotify(&mut |msg| {
            config::append_install_log(msg);
        }) {
            config::append_install_log(&format!("Store removal warning (ignored): {e}"));
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
        emit_progress(proxy, 35, "Installing Spotify Desktop...", false, None);
        if let Err(e) = spotify::install_official_desktop_spotify(&mut |msg| {
            config::append_install_log(msg);
        }) {
            config::append_install_log(&format!("Spotify install warning: {e}"));
        }
    } else if !sp_status.desktop_installed {
        emit_progress(proxy, 30, "Installing Spotify Desktop...", false, None);
        if let Err(e) = spotify::install_official_desktop_spotify(&mut |msg| {
            config::append_install_log(msg);
        }) {
            config::append_install_log(&format!("Spotify install warning: {e}"));
        }
    } else {
        config::append_install_log("Existing Desktop Spotify detected; skipping reinstall.");
    }

    std::thread::sleep(std::time::Duration::from_millis(150));
    emit_progress(proxy, 55, "Installing Spicetify...", false, None);
    if let Err(e) = spicetify::install_or_upgrade_spicetify_cli(&mut |msg| {
        config::append_install_log(msg);
    }) {
        config::append_install_log(&format!("Spicetify CLI warning: {e}"));
    }
    let _ = spicetify::initialize_spicetify_config();

    if opts.install_marketplace {
        std::thread::sleep(std::time::Duration::from_millis(150));
        emit_progress(proxy, 70, "Installing Marketplace...", false, None);
        if let Err(e) = spicetify::install_marketplace(&mut |msg| {
            config::append_install_log(msg);
        }) {
            config::append_install_log(&format!("Marketplace warning (ignored): {e}"));
        }
    }

    std::thread::sleep(std::time::Duration::from_millis(150));
    emit_progress(proxy, 82, "Applying Spicetify...", false, None);
    if let Err(e) = spicetify::backup_and_apply() {
        config::append_install_log(&format!("Spicetify apply warning (ignored): {e}"));
    }

    std::thread::sleep(std::time::Duration::from_millis(150));
    emit_progress(proxy, 92, "Finishing setup...", false, None);
    deploy_binaries(&install_dir)?;

    let startup_mode = match opts.startup_mode.as_str() {
        "minimized" => config::StartupMode::Minimized,
        "off" => config::StartupMode::Off,
        _ => config::StartupMode::Normal,
    };

    let latest_sp = spotify::detect_spotify_status();
    let cfg = config::AutoSpicetifyConfig {
        schema_version: 1,
        language: config::normalize_lang_tag(&opts.language),
        ui_theme: "system".to_string(),
        install_dir: install_dir.to_string_lossy().to_string(),
        launch_at_startup: startup_mode != config::StartupMode::Off,
        startup_mode: startup_mode.clone(),
        always_reapply_on_launch: true,
        smart_patch_only_on_update: false,
        repair_shortcuts_on_launch: true,
        replace_spotify_shortcut: false,
        install_marketplace: opts.install_marketplace,
        gdpr_consent_accepted: true,
        gdpr_consent_timestamp_utc: Some(config::utc_timestamp_now()),
        local_diagnostics_enabled: true,
        last_patched_spotify_version: latest_sp.version,
        auto_check_updates: true,
    };
    let _ = config::save_config(&cfg);

    let _ = system::set_startup_mode(&install_dir, &startup_mode);
    let _ = system::install_shortcuts_and_programs(&install_dir);

    // Auto-launch Spicetify at end of installation + open Thank You page
    let spice_bin = install_dir.join(if cfg!(windows) { "Spicetify.exe" } else { "Spicetify" });
    if spice_bin.exists() {
        let _ = std::process::Command::new(&spice_bin).spawn();
    }
    open_external_url("https://autospicetify.pinou007.fr/thanks.html");
    emit_progress(proxy, 100, "Ready!", true, None);
    Ok(install_dir)
}

fn open_external_url(url: &str) {
    let allowed = [
        "https://spicetify.app",
        "https://github.com/spicetify/cli",
        "https://www.spotify.com/legal/end-user-agreement/",
        "https://autospicetify.pinou007.fr",
    ];
    if !allowed.iter().any(|u| url.starts_with(u)) {
        return;
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(security::CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
}

fn main() {
    let html = INSTALLER_HTML
        .replace("/*__STYLES__*/", STYLES_CSS)
        .replace("/*__I18N__*/", I18N_JS);

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let win_icon = tao::window::Icon::from_rgba(AUTOSPICETIFY_RGBA64.to_vec(), 64, 64).ok();
    let window = WindowBuilder::new()
        .with_title("AutoSpicetify")
        .with_window_icon(win_icon)
        .with_decorations(true)
        .with_resizable(false)
        .with_maximizable(false)
        .with_minimizable(false)
        .with_inner_size(LogicalSize::new(700.0, 560.0))
        .build(&event_loop)
        .expect("Failed creating installer window");

    let wv_dir = std::env::temp_dir().join("AutoSpicetify_Setup_WV2");
    let mut web_ctx = WebContext::new(Some(wv_dir));

    let webview = WebViewBuilder::new_with_web_context(&mut web_ctx)
        .with_html(html)
        .with_ipc_handler(move |msg| {
            let Ok(req) = serde_json::from_str::<IpcReq>(msg.body()) else { return; };
            match req.cmd.as_str() {
                "win_drag" => { let _ = proxy.send_event(UserEvent::WinDrag); }
                "win_minimize" => { let _ = proxy.send_event(UserEvent::WinMinimize); }
                "win_close" => { let _ = proxy.send_event(UserEvent::WinClose); }
                "open_url" => {
                    if let Some(u) = req.payload.get("url").and_then(|v| v.as_str()) {
                        open_external_url(u);
                    }
                }
                "init_info" => {
                    let _ = proxy.send_event(UserEvent::IpcReply(json!({
                        "id": req.id,
                        "ok": true,
                        "data": {
                            "language": config::detect_system_language(),
                            "default_install_dir": config::default_install_dir().to_string_lossy().to_string()
                        }
                    })));
                }
                "pick_folder" => {
                    let cur = req.payload.get("current").and_then(|v| v.as_str()).unwrap_or("");
                    let mut dlg = rfd::FileDialog::new();
                    if !cur.is_empty() && Path::new(cur).exists() {
                        dlg = dlg.set_directory(cur);
                    }
                    let chosen = dlg.pick_folder().map(|p| p.join("AutoSpicetify").to_string_lossy().to_string());
                    let _ = proxy.send_event(UserEvent::IpcReply(json!({
                        "id": req.id,
                        "ok": true,
                        "data": chosen
                    })));
                }
                "start_install" => {
                    let id = req.id;
                    let proxy_c = proxy.clone();
                    match serde_json::from_value::<InstallOpts>(req.payload) {
                        Ok(opts) => {
                            std::thread::spawn(move || {
                                match run_installation(&proxy_c, opts) {
                                    Ok(_) => {
                                        let _ = proxy_c.send_event(UserEvent::IpcReply(json!({
                                            "id": id, "ok": true, "data": true
                                        })));
                                    }
                                    Err(err) => {
                                        emit_progress(&proxy_c, 0, &err, false, Some(&err));
                                        let _ = proxy_c.send_event(UserEvent::IpcReply(json!({
                                            "id": id, "ok": false, "error": err
                                        })));
                                    }
                                }
                            });
                        }
                        Err(e) => {
                            let _ = proxy.send_event(UserEvent::IpcReply(json!({
                                "id": id, "ok": false, "error": format!("Invalid options: {e}")
                            })));
                        }
                    }
                }
                "launch_installed_spicetify" => {
                    let cfg = config::load_config();
                    let bin = PathBuf::from(&cfg.install_dir).join(if cfg!(windows) { "Spicetify.exe" } else { "Spicetify" });
                    if bin.exists() {
                        let _ = std::process::Command::new(bin).spawn();
                    }
                    let _ = proxy.send_event(UserEvent::WinClose);
                }
                "launch_installed_manager" => {
                    let cfg = config::load_config();
                    let bin = PathBuf::from(&cfg.install_dir).join(if cfg!(windows) { "AutoSpicetify.exe" } else { "AutoSpicetify" });
                    if bin.exists() {
                        let _ = std::process::Command::new(bin).spawn();
                    }
                    let _ = proxy.send_event(UserEvent::WinClose);
                }
                _ => {}
            }
        })
        .build(&window)
        .expect("Failed building installer WebView");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UserEvent::IpcReply(val)) | Event::UserEvent(UserEvent::Progress(val)) => {
                if let Ok(s) = serde_json::to_string(&val) {
                    let _ = webview.evaluate_script(&format!("window.__aspDispatch({s});"));
                }
            }
            Event::UserEvent(UserEvent::WinDrag) => {
                let _ = window.drag_window();
            }
            Event::UserEvent(UserEvent::WinMinimize) => {
                window.set_minimized(true);
            }
            Event::UserEvent(UserEvent::WinClose) => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}
