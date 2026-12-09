#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use autospicetify_core::{config, spicetify, spotify, system};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::{WebContext, WebViewBuilder};

const STYLES_CSS: &str = include_str!("../../../ui/styles.css");
const I18N_JS: &str = include_str!("../../../ui/i18n.js");
const UNINSTALLER_HTML: &str = include_str!("../../../ui/uninstaller.html");
const AUTOSPICETIFY_RGBA64: &[u8] = include_bytes!("../../../assets/icons/autospicetify-64.rgba");

#[derive(Debug)]
enum UserEvent {
    IpcReply(Value),
    Progress(Value),
    WinDrag,
    WinClose,
}

#[derive(Debug, Deserialize)]
struct IpcReq {
    id: u64,
    cmd: String,
    #[serde(default)]
    payload: Value,
}

fn open_goodbye_page() {
    let url = "https://autospicetify.pinou007.fr/goodbye.html";
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", url])
            .creation_flags(autospicetify_core::security::CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
}

fn emit_u_progress(proxy: &tao::event_loop::EventLoopProxy<UserEvent>, pct: u8, msg: &str) {
    let _ = proxy.send_event(UserEvent::Progress(json!({
        "event": "u_progress",
        "data": { "percent": pct, "message": msg }
    })));
}

fn perform_repair(proxy: Option<&tao::event_loop::EventLoopProxy<UserEvent>>) {
    let cfg = config::load_config();
    let install_dir = PathBuf::from(&cfg.install_dir);
    let _ = spotify::stop_spotify();
    if let Some(p) = proxy { emit_u_progress(p, 20, "Removing old Spicetify & temporary files..."); }
    let _ = spicetify::restore_vanilla();
    let bin_dir = spicetify::spicetify_bin_dir();
    if bin_dir.exists() { let _ = std::fs::remove_dir_all(&bin_dir); }
    let _ = config::erase_gdpr_data_in(&config::config_dir().join("logs"));
    std::thread::sleep(std::time::Duration::from_millis(800));

    if let Some(p) = proxy { emit_u_progress(p, 55, "Reinstalling Spicetify & Marketplace..."); }
    let _ = spicetify::install_or_upgrade_spicetify_cli(&mut |_| {});
    let _ = spicetify::initialize_spicetify_config();
    let _ = spicetify::install_marketplace(&mut |_| {});

    if let Some(p) = proxy { emit_u_progress(p, 85, "Applying Spicetify & launching..."); }
    let _ = spicetify::backup_and_apply();
    let _ = system::install_shortcuts_and_programs(&install_dir);
    let _ = spotify::launch_spotify_client();
    if let Some(p) = proxy { emit_u_progress(p, 100, "Repair complete!"); }
}

fn perform_uninstall(
    proxy: Option<&tao::event_loop::EventLoopProxy<UserEvent>>,
    uninstall_autospicetify: bool,
    uninstall_spicetify: bool,
    keep_spicetify_data: bool,
    uninstall_spotify: bool,
) {
    let cfg = config::load_config();
    let install_dir = PathBuf::from(&cfg.install_dir);
    if let Some(p) = proxy { emit_u_progress(p, 12, "Stopping Spotify & AutoSpicetify..."); }
    system::kill_conflicting_processes();
    std::thread::sleep(std::time::Duration::from_millis(250));

    if uninstall_spicetify {
        if let Some(p) = proxy { emit_u_progress(p, 38, "Removing Spicetify..."); }
        let _ = spicetify::uninstall_spicetify(keep_spicetify_data);
        std::thread::sleep(std::time::Duration::from_millis(250));
    }

    if uninstall_spotify {
        if let Some(p) = proxy { emit_u_progress(p, 65, "Removing Spotify..."); }
        let _ = spotify::uninstall_existing_spotify(&mut |_| {});
        std::thread::sleep(std::time::Duration::from_millis(250));
    }

    if uninstall_autospicetify {
        if let Some(p) = proxy { emit_u_progress(p, 88, "Cleaning shortcuts, registry & local files..."); }
        system::cleanup_shortcuts_and_registry(&install_dir);
        let _ = config::erase_gdpr_data_in(&config::config_dir());
        schedule_install_dir_removal(&install_dir);
        std::thread::sleep(std::time::Duration::from_millis(250));
        if let Some(p) = proxy { emit_u_progress(p, 100, "Uninstall complete."); }
        open_goodbye_page();
    } else {
        if let Some(p) = proxy { emit_u_progress(p, 100, "Selected components removed."); }
    }
}

fn schedule_install_dir_removal(install_dir: &PathBuf) {
    if !install_dir.exists() {
        return;
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                "Start-Sleep -Seconds 2; if (Test-Path -LiteralPath $env:ASP_DEL) { Remove-Item -LiteralPath $env:ASP_DEL -Recurse -Force -ErrorAction SilentlyContinue }",
            ])
            .env("ASP_DEL", install_dir)
            .creation_flags(autospicetify_core::security::CREATE_NO_WINDOW)
            .spawn();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = std::fs::remove_dir_all(install_dir);
    }
}

fn main() {
    if std::env::args().any(|a| a == "--silent") {
        perform_uninstall(None, true, true, true, false);
        return;
    }

    let html = UNINSTALLER_HTML
        .replace("/*__STYLES__*/", STYLES_CSS)
        .replace("/*__I18N__*/", I18N_JS);

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let win_icon = tao::window::Icon::from_rgba(AUTOSPICETIFY_RGBA64.to_vec(), 64, 64).ok();
    let window = WindowBuilder::new()
        .with_title("Uninstall AutoSpicetify")
        .with_window_icon(win_icon)
        .with_decorations(true)
        .with_resizable(false)
        .with_inner_size(LogicalSize::new(520.0, 360.0))
        .build(&event_loop)
        .expect("Failed creating uninstaller window");

    let wv_dir = std::env::temp_dir().join("AutoSpicetify_Uninstall_WV2");
    let mut web_ctx = WebContext::new(Some(wv_dir));

    let webview = WebViewBuilder::new_with_web_context(&mut web_ctx)
        .with_html(html)
        .with_ipc_handler(move |msg| {
            let Ok(req) = serde_json::from_str::<IpcReq>(msg.body()) else { return; };
            match req.cmd.as_str() {
                "win_drag" => { let _ = proxy.send_event(UserEvent::WinDrag); }
                "win_close" => { let _ = proxy.send_event(UserEvent::WinClose); }
                "init_info" => {
                    let cfg = config::load_config();
                    let _ = proxy.send_event(UserEvent::IpcReply(json!({
                        "id": req.id,
                        "ok": true,
                        "data": { "language": cfg.language }
                    })));
                }
                "run_repair" => {
                    let proxy_c = proxy.clone();
                    let id = req.id;
                    std::thread::spawn(move || {
                        perform_repair(Some(&proxy_c));
                        let _ = proxy_c.send_event(UserEvent::IpcReply(json!({
                            "id": id, "ok": true, "data": true
                        })));
                    });
                }
                "restart_pc" => {
                    #[cfg(target_os = "windows")]
                    {
                        use std::os::windows::process::CommandExt;
                        let _ = std::process::Command::new("shutdown.exe")
                            .args(["/r", "/t", "5"])
                            .creation_flags(autospicetify_core::security::CREATE_NO_WINDOW)
                            .spawn();
                    }
                    let _ = proxy.send_event(UserEvent::WinClose);
                }
                "run_uninstall" => {
                    let un_auto = req.payload.get("uninstall_autospicetify").and_then(|v| v.as_bool()).unwrap_or(true);
                    let un_spice = req.payload.get("uninstall_spicetify").and_then(|v| v.as_bool()).unwrap_or(true);
                    let keep_data = req.payload.get("keep_spicetify_data").and_then(|v| v.as_bool()).unwrap_or(false);
                    let un_spot = req.payload.get("uninstall_spotify").and_then(|v| v.as_bool()).unwrap_or(false);
                    let proxy_c = proxy.clone();
                    let id = req.id;
                    std::thread::spawn(move || {
                        perform_uninstall(Some(&proxy_c), un_auto, un_spice, keep_data, un_spot);
                        let _ = proxy_c.send_event(UserEvent::IpcReply(json!({
                            "id": id,
                            "ok": true,
                            "data": true
                        })));
                    });
                }
                _ => {}
            }
        })
        .build(&window)
        .expect("Failed building uninstaller webview");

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
