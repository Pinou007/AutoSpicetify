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

#[derive(Debug)]
enum UserEvent {
    IpcReply(Value),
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

fn perform_uninstall(restore_vanilla: bool, erase_gdpr: bool) {
    let cfg = config::load_config();
    let install_dir = PathBuf::from(&cfg.install_dir);
    let _ = spotify::stop_spotify();

    if restore_vanilla {
        let _ = spicetify::restore_vanilla();
    }

    system::cleanup_shortcuts_and_registry(&install_dir);

    if erase_gdpr {
        let _ = config::erase_gdpr_data_in(&config::config_dir());
    }

    schedule_install_dir_removal(&install_dir);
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
        perform_uninstall(true, true);
        return;
    }

    let html = UNINSTALLER_HTML
        .replace("/*__STYLES__*/", STYLES_CSS)
        .replace("/*__I18N__*/", I18N_JS);

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("Uninstall AutoSpicetify")
        .with_decorations(false)
        .with_resizable(false)
        .with_inner_size(LogicalSize::new(500.0, 340.0))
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
                "run_uninstall" => {
                    let restore = req.payload.get("restore_vanilla").and_then(|v| v.as_bool()).unwrap_or(true);
                    let gdpr = req.payload.get("erase_gdpr").and_then(|v| v.as_bool()).unwrap_or(true);
                    let proxy_c = proxy.clone();
                    let id = req.id;
                    std::thread::spawn(move || {
                        perform_uninstall(restore, gdpr);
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
            Event::UserEvent(UserEvent::IpcReply(val)) => {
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
