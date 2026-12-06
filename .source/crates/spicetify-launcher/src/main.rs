#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use autospicetify_core::{spotify, system};

fn main() {
    let minimized = std::env::args().any(|a| a == "--minimized");
    let sp = spotify::detect_spotify_status();
    if sp.is_running {
        let _ = spotify::launch_spotify_client_with_opts(minimized);
        return;
    }
    let _ = system::launch_spicetify_flow_opts(minimized, &mut |_| {});
}
