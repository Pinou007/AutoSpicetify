#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use autospicetify_core::{config, spicetify, spotify, system};
use serde::Deserialize;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy};
use tao::window::WindowBuilder;
use wry::{WebContext, WebViewBuilder};

const STYLES_CSS: &str = include_str!("../../../ui/styles.css");
const I18N_JS: &str = include_str!("../../../ui/i18n.js");
const APP_HTML: &str = include_str!("../../../ui/app.html");
const AUTOSPICETIFY_RGBA64: &[u8] = include_bytes!("../../../assets/icons/autospicetify-64.rgba");

#[derive(Debug)]
enum UserEvent {
    IpcReply(Value),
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

fn build_html() -> String {
    APP_HTML
        .replace("/*__STYLES__*/", STYLES_CSS)
        .replace("/*__I18N__*/", I18N_JS)
}

fn open_external_url(url: &str) {
    let allowed = [
        "https://spicetify.app",
        "https://github.com/spicetify/cli",
        "https://www.spotify.com/legal/end-user-agreement/",
        "https://autospicetify.pinou007.fr",
        "https://github.com/Pinou007/AutoSpicetify",
    ];
    if !allowed.iter().any(|u| url.starts_with(u)) {
        return;
    }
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

fn handle_command(req: IpcReq) -> Result<Value, String> {
    match req.cmd.as_str() {
        "get_state" => {
            let cfg = config::load_config();
            let sp = spotify::detect_spotify_status();
            let st = spicetify::read_spicetify_status();
            let prefs = spotify::read_spotify_prefs();
            Ok(json!({ "config": cfg, "spotify": sp, "spicetify": st, "spotify_prefs": prefs }))
        }
        "set_language" => {
            let lang = req.payload.get("language").and_then(|v| v.as_str()).unwrap_or("en");
            let mut cfg = config::load_config();
            cfg.language = config::normalize_lang_tag(lang);
            config::save_config(&cfg)?;
            Ok(json!(true))
        }
        "launch_spicetify" => {
            let cfg = config::load_config();
            let launcher = PathBuf::from(&cfg.install_dir).join(if cfg!(windows) { "Spicetify.exe" } else { "Spicetify" });
            if launcher.exists() {
                let mut cmd = std::process::Command::new(launcher);
                #[cfg(windows)]
                {
                    use std::os::windows::process::CommandExt;
                    cmd.creation_flags(autospicetify_core::security::CREATE_NO_WINDOW);
                }
                cmd.spawn().map_err(|e| format!("Failed launching Spicetify: {e}"))?;
            } else {
                system::launch_spicetify_flow(&mut |_| {})?;
            }
            Ok(json!(true))
        }
        "backup_apply" => Ok(json!(spicetify::backup_and_apply()?)),
        "restore_vanilla" => Ok(json!(spicetify::restore_vanilla()?)),
        "create_backup" => Ok(json!(spicetify::create_backup_only()?)),
        "clear_backup" => Ok(json!(spicetify::clear_backup()?)),
        "save_automation" => {
            let mut cfg = config::load_config();
            if let Some(m) = req.payload.get("startup_mode").and_then(|x| x.as_str()) {
                let mode = match m {
                    "minimized" => config::StartupMode::Minimized,
                    "off" => config::StartupMode::Off,
                    _ => config::StartupMode::Normal,
                };
                cfg.launch_at_startup = mode != config::StartupMode::Off;
                cfg.startup_mode = mode.clone();
                system::set_startup_mode(&PathBuf::from(&cfg.install_dir), &mode)?;
            } else if let Some(v) = req.payload.get("launch_at_startup").and_then(|x| x.as_bool()) {
                cfg.launch_at_startup = v;
                cfg.startup_mode = if v { config::StartupMode::Normal } else { config::StartupMode::Off };
                system::set_startup_enabled(&PathBuf::from(&cfg.install_dir), v)?;
            }
            if let Some(t) = req.payload.get("ui_theme").and_then(|x| x.as_str()) {
                if matches!(t, "system" | "dark" | "light") {
                    cfg.ui_theme = t.to_string();
                }
            }
            if let Some(v) = req.payload.get("always_reapply_on_launch").and_then(|x| x.as_bool()) {
                cfg.always_reapply_on_launch = v;
                cfg.smart_patch_only_on_update = !v;
            }
            if let Some(v) = req.payload.get("auto_check_updates").and_then(|x| x.as_bool()) {
                cfg.auto_check_updates = v;
            }
            if let Some(v) = req.payload.get("repair_shortcuts_on_launch").and_then(|x| x.as_bool()) {
                cfg.repair_shortcuts_on_launch = v;
            }
            if let Some(v) = req.payload.get("replace_spotify_shortcut").and_then(|x| x.as_bool()) {
                cfg.replace_spotify_shortcut = v;
                system::set_replace_spotify_shortcut(&PathBuf::from(&cfg.install_dir), v);
            }
            config::save_config(&cfg)?;
            Ok(json!(true))
        }
        "set_spotify_pref" => {
            let key = req.payload.get("key").and_then(|v| v.as_str()).unwrap_or("");
            let value = req.payload.get("value").and_then(|v| v.as_str()).unwrap_or("");
            let is_str = req.payload.get("is_string").and_then(|v| v.as_bool()).unwrap_or(false);
            spotify::write_spotify_pref(key, value, is_str)?;
            Ok(json!(true))
        }
        "set_theme" => {
            let theme = req.payload.get("theme").and_then(|v| v.as_str()).unwrap_or("");
            let scheme = req.payload.get("scheme").and_then(|v| v.as_str()).unwrap_or("");
            Ok(json!(spicetify::set_theme(theme, scheme)?))
        }
        "uninstall_theme" => {
            let name = req.payload.get("name").and_then(|v| v.as_str()).unwrap_or("");
            Ok(json!(spicetify::uninstall_theme(name)?))
        }
        "toggle_extension" => {
            let name = req.payload.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let en = req.payload.get("enable").and_then(|v| v.as_bool()).unwrap_or(true);
            Ok(json!(spicetify::toggle_extension(name, en)?))
        }
        "uninstall_extension" => {
            let name = req.payload.get("name").and_then(|v| v.as_str()).unwrap_or("");
            Ok(json!(spicetify::uninstall_extension(name)?))
        }
        "toggle_custom_app" => {
            let name = req.payload.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let en = req.payload.get("enable").and_then(|v| v.as_bool()).unwrap_or(true);
            Ok(json!(spicetify::toggle_custom_app(name, en)?))
        }
        "uninstall_custom_app" => {
            let name = req.payload.get("name").and_then(|v| v.as_str()).unwrap_or("");
            Ok(json!(spicetify::uninstall_custom_app(name)?))
        }
        "set_flag" => {
            let key = req.payload.get("key").and_then(|v| v.as_str()).unwrap_or("");
            let en = req.payload.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true);
            Ok(json!(spicetify::set_config_flag(key, en)?))
        }
        "install_marketplace" => {
            spicetify::install_marketplace(&mut |_| {})?;
            spicetify::backup_and_apply()?;
            Ok(json!(true))
        }
        "upgrade_cli" => {
            spicetify::install_or_upgrade_spicetify_cli(&mut |_| {})?;
            Ok(json!(true))
        }
        "hot_update" => Ok(json!(spicetify::hot_update()?)),
        "repair_shortcuts" => {
            let cfg = config::load_config();
            system::install_shortcuts_and_programs(&PathBuf::from(&cfg.install_dir))?;
            Ok(json!(true))
        }
        "reinstall_spotify" => {
            spotify::uninstall_existing_spotify(&mut |_| {})?;
            spotify::install_official_desktop_spotify(&mut |_| {})?;
            spicetify::backup_and_apply()?;
            Ok(json!(true))
        }
        "uninstall_spicetify" => {
            let keep = req.payload.get("keep_data").and_then(|v| v.as_bool()).unwrap_or(false);
            spicetify::uninstall_spicetify(keep)?;
            Ok(json!(true))
        }
        "open_uninstaller" => {
            let cfg = config::load_config();
            let bin_name = if cfg!(windows) { "AutoSpicetify-Uninstaller.exe" } else { "AutoSpicetify-Uninstaller" };
            let mut target = PathBuf::from(&cfg.install_dir).join(bin_name);
            if !target.exists() {
                if let Ok(exe) = std::env::current_exe() {
                    if let Some(p) = exe.parent() {
                        let alt = p.join(bin_name);
                        if alt.exists() { target = alt; }
                    }
                }
            }
            if !target.exists() {
                return Err(format!("Uninstaller not found: {}", target.display()));
            }
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                std::process::Command::new("powershell.exe")
                    .args([
                        "-NoProfile",
                        "-NonInteractive",
                        "-WindowStyle",
                        "Hidden",
                        "-Command",
                        "Start-Process -FilePath $env:ASP_UNINST",
                    ])
                    .env("ASP_UNINST", &target)
                    .creation_flags(autospicetify_core::security::CREATE_NO_WINDOW)
                    .spawn()
                    .map_err(|e| format!("Failed launching uninstaller: {e}"))?;
            }
            #[cfg(not(target_os = "windows"))]
            {
                std::process::Command::new(&target)
                    .spawn()
                    .map_err(|e| format!("Failed launching uninstaller: {e}"))?;
            }
            Ok(json!(true))
        }
        "check_app_update" => {
            let info = system::check_github_update()?;
            Ok(json!(info))
        }
        "install_app_update" => {
            let url = req
                .payload
                .get("download_url")
                .and_then(|v| v.as_str())
                .ok_or("Missing download_url")?;
            system::download_and_launch_update(url)?;
            std::thread::spawn(|| {
                std::thread::sleep(std::time::Duration::from_millis(350));
                std::process::exit(0);
            });
            Ok(json!(true))
        }
        "export_backup_zip" => {
            if let Some(dest) = rfd::FileDialog::new()
                .add_filter("ZIP archive", &["zip"])
                .set_file_name("AutoSpicetify-Backup.zip")
                .save_file()
            {
                spicetify::export_backup_zip(&dest)?;
                Ok(json!(dest.to_string_lossy().to_string()))
            } else {
                Ok(Value::Null)
            }
        }
        "import_backup_zip" => {
            if let Some(src) = rfd::FileDialog::new()
                .add_filter("ZIP archive", &["zip"])
                .pick_file()
            {
                let res = spicetify::import_backup_zip(&src)?;
                Ok(json!(res))
            } else {
                Ok(Value::Null)
            }
        }
        "export_gdpr" => {
            let data = config::export_gdpr_data()?;
            if let Some(dest) = rfd::FileDialog::new()
                .add_filter("JSON file", &["json"])
                .set_file_name("AutoSpicetify-GDPR-Data.json")
                .save_file()
            {
                fs::write(&dest, data).map_err(|e| format!("Save failed: {e}"))?;
                Ok(json!(dest.to_string_lossy().to_string()))
            } else {
                Ok(Value::Null)
            }
        }
        "erase_gdpr" => {
            config::erase_gdpr_data_in(&config::config_dir())?;
            Ok(json!(true))
        }
        "open_url" => {
            if let Some(url) = req.payload.get("url").and_then(|v| v.as_str()) {
                open_external_url(url);
            }
            Ok(json!(true))
        }
        _ => Err(format!("Unknown command: {}", req.cmd)),
    }
}

fn dispatch_ipc(proxy: &EventLoopProxy<UserEvent>, raw: String) {
    let Ok(req) = serde_json::from_str::<IpcReq>(&raw) else { return; };
    match req.cmd.as_str() {
        "win_drag" => { let _ = proxy.send_event(UserEvent::WinDrag); return; }
        "win_minimize" => { let _ = proxy.send_event(UserEvent::WinMinimize); return; }
        "win_close" => { let _ = proxy.send_event(UserEvent::WinClose); return; }
        _ => {}
    }
    let proxy_c = proxy.clone();
    std::thread::spawn(move || {
        let id = req.id;
        let reply = match handle_command(req) {
            Ok(data) => json!({ "id": id, "ok": true, "data": data }),
            Err(err) => json!({ "id": id, "ok": false, "error": err }),
        };
        let _ = proxy_c.send_event(UserEvent::IpcReply(reply));
    });
}

fn main() {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let win_icon = tao::window::Icon::from_rgba(AUTOSPICETIFY_RGBA64.to_vec(), 64, 64).ok();
    let window = WindowBuilder::new()
        .with_title("AutoSpicetify")
        .with_window_icon(win_icon)
        .with_decorations(true)
        .with_inner_size(LogicalSize::new(860.0, 620.0))
        .with_min_inner_size(LogicalSize::new(680.0, 500.0))
        .build(&event_loop)
        .expect("Failed creating AutoSpicetify window");

    let wv_dir = config::config_dir().join("WebView2");
    let mut web_ctx = WebContext::new(Some(wv_dir));

    let webview = WebViewBuilder::new_with_web_context(&mut web_ctx)
        .with_html(build_html())
        .with_ipc_handler(move |msg| {
            dispatch_ipc(&proxy, msg.body().to_string());
        })
        .build(&window)
        .expect("Failed building AutoSpicetify WebView");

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
