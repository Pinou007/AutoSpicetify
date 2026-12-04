#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use autospicetify_core::{config, security, spicetify, spotify, system};
use serde::Deserialize;
use serde_json::{json, Value};
use std::fs;
#[cfg(feature = "embed-payload")]
use std::fs::File;
#[cfg(feature = "embed-payload")]
use std::io::{self, Cursor};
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
    launch_at_startup: bool,
    always_reapply_on_launch: bool,
    install_marketplace: bool,
    replace_shortcuts: bool,
    clean_reinstall_spotify: bool,
    gdpr_consent_accepted: bool,
}

fn emit_progress(proxy: &EventLoopProxy<UserEvent>, stage: u8, percent: u8, message: &str, done: bool, error: Option<&str>) {
    let ev = json!({
        "event": "install_progress",
        "data": {
            "stage": stage,
            "percent": percent,
            "message": message,
            "done": done,
            "error": error
        }
    });
    let _ = proxy.send_event(UserEvent::Progress(ev));
}

fn deploy_binaries(install_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(install_dir).map_err(|e| format!("Failed creating install directory: {e}"))?;
    fs::write(install_dir.join("spicetify.ico"), SPICETIFY_ICO)
        .map_err(|e| format!("Failed writing spicetify.ico: {e}"))?;
    fs::write(install_dir.join("autospicetify.ico"), AUTOSPICETIFY_ICO)
        .map_err(|e| format!("Failed writing autospicetify.ico: {e}"))?;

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
                let mut out = File::create(&out_path).map_err(|e| format!("Write payload error: {e}"))?;
                io::copy(&mut entry, &mut out).map_err(|e| format!("Extract payload error: {e}"))?;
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
    if !opts.gdpr_consent_accepted {
        return Err("GDPR consent must be accepted before installation".to_string());
    }
    let install_dir = if opts.install_dir.trim().is_empty() {
        config::default_install_dir()
    } else {
        PathBuf::from(opts.install_dir.trim())
    };

    // Stage 1: Inspect & uninstall Store / existing Spotify if requested
    emit_progress(proxy, 1, 10, "Checking existing Spotify installations...", false, None);
    let sp_status = spotify::detect_spotify_status();
    let must_reinstall_spotify = opts.clean_reinstall_spotify || sp_status.store_installed || !sp_status.desktop_installed;
    if must_reinstall_spotify && (sp_status.store_installed || sp_status.desktop_installed) {
        spotify::uninstall_existing_spotify(&mut |msg| {
            emit_progress(proxy, 1, 20, msg, false, None);
        })?;
    }

    // Stage 2: Install official Desktop Spotify (non-Store)
    if must_reinstall_spotify || !sp_status.desktop_installed {
        emit_progress(proxy, 2, 30, "Downloading official non-Store Spotify Desktop...", false, None);
        spotify::install_official_desktop_spotify(&mut |msg| {
            emit_progress(proxy, 2, 42, msg, false, None);
        })?;
    } else {
        emit_progress(proxy, 2, 45, "Official Desktop Spotify verified.", false, None);
    }

    // Stage 3: Install verified Spicetify CLI & Marketplace
    emit_progress(proxy, 3, 55, "Installing Spicetify CLI (SHA-256 verified)...", false, None);
    spicetify::install_or_upgrade_spicetify_cli(&mut |msg| {
        emit_progress(proxy, 3, 62, msg, false, None);
    })?;
    spicetify::initialize_spicetify_config()?;

    if opts.install_marketplace {
        emit_progress(proxy, 3, 70, "Installing Spicetify Marketplace...", false, None);
        spicetify::install_marketplace(&mut |msg| {
            emit_progress(proxy, 3, 74, msg, false, None);
        })?;
    }

    // Stage 4: Backup & apply Spicetify patches
    emit_progress(proxy, 4, 82, "Running spicetify backup apply...", false, None);
    spicetify::backup_and_apply()?;

    // Stage 5: Deploy AutoSpicetify, Spicetify launcher, shortcuts & Windows Programs
    emit_progress(proxy, 5, 90, "Deploying AutoSpicetify & Spicetify launcher...", false, None);
    deploy_binaries(&install_dir)?;

    let latest_sp = spotify::detect_spotify_status();
    let cfg = config::AutoSpicetifyConfig {
        schema_version: 1,
        language: config::normalize_lang_tag(&opts.language),
        install_dir: install_dir.to_string_lossy().to_string(),
        launch_at_startup: opts.launch_at_startup,
        always_reapply_on_launch: opts.always_reapply_on_launch,
        smart_patch_only_on_update: !opts.always_reapply_on_launch,
        repair_shortcuts_on_launch: opts.replace_shortcuts,
        install_marketplace: opts.install_marketplace,
        gdpr_consent_accepted: true,
        gdpr_consent_timestamp_utc: Some(config::utc_timestamp_now()),
        local_diagnostics_enabled: true,
        last_patched_spotify_version: latest_sp.version,
    };
    config::save_config(&cfg)?;

    system::set_startup_enabled(&install_dir, opts.launch_at_startup)?;
    if opts.replace_shortcuts {
        emit_progress(proxy, 5, 96, "Replacing Spotify shortcuts & registering Windows Programs...", false, None);
        system::install_shortcuts_and_programs(&install_dir)?;
    }

    emit_progress(proxy, 5, 100, "Installation completed successfully!", true, None);
    Ok(install_dir)
}

fn open_external_url(url: &str) {
    let allowed = [
        "https://spicetify.app",
        "https://github.com/spicetify/cli",
        "https://www.spotify.com/legal/end-user-agreement/",
        "https://autospicetify.pino007.fr",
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

    let window = WindowBuilder::new()
        .with_title("AutoSpicetify Installer")
        .with_decorations(false)
        .with_resizable(false)
        .with_inner_size(LogicalSize::new(720.0, 560.0))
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
                                        emit_progress(&proxy_c, 0, 0, &err, false, Some(&err));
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
