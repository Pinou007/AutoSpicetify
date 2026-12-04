#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use autospicetify_core::{config, spotify, system};
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::WindowBuilder;
use wry::{WebContext, WebViewBuilder};

const SPLASH_HTML: &str = include_str!("../../../ui/splash.html");

#[derive(Debug)]
enum UserEvent {
    Status(String),
    Finished,
}

fn main() {
    let minimized = std::env::args().any(|a| a == "--minimized");
    let cfg = config::load_config();
    let sp = spotify::detect_spotify_status();

    // Fast-path: if Spotify is already running, focus/launch immediately without splash
    if sp.is_running {
        let _ = spotify::launch_spotify_client_with_opts(minimized);
        return;
    }

    // If smart mode is on and version matches, skip splash and launch instantly
    let version_changed = sp.version.is_some() && sp.version != cfg.last_patched_spotify_version;
    if !cfg.always_reapply_on_launch && cfg.smart_patch_only_on_update && !version_changed {
        let _ = system::launch_spicetify_flow_opts(minimized, &mut |_| {});
        return;
    }

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("Spicetify")
        .with_decorations(false)
        .with_resizable(false)
        .with_always_on_top(true)
        .with_inner_size(LogicalSize::new(340.0, 88.0))
        .build(&event_loop)
        .expect("Failed creating splash window");

    let wv_dir = std::env::temp_dir().join("AutoSpicetify_Splash_WV2");
    let mut web_ctx = WebContext::new(Some(wv_dir));

    let webview = WebViewBuilder::new_with_web_context(&mut web_ctx)
        .with_html(SPLASH_HTML)
        .build(&window)
        .expect("Failed building splash webview");

    std::thread::spawn(move || {
        let _ = system::launch_spicetify_flow_opts(minimized, &mut |msg| {
            let _ = proxy.send_event(UserEvent::Status(msg.to_string()));
        });
        let _ = proxy.send_event(UserEvent::Finished);
    });

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::UserEvent(UserEvent::Status(msg)) => {
                if let Ok(json) = serde_json::to_string(&msg) {
                    let _ = webview.evaluate_script(&format!("window.setStatus({json});"));
                }
            }
            Event::UserEvent(UserEvent::Finished) => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}
