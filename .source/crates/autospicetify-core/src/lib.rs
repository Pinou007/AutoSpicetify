//! Core library for AutoSpicetify — GDPR-compliant, secure Spotify + Spicetify manager.

pub mod config;
pub mod security;
pub mod spicetify;
pub mod spotify;
pub mod system;

pub const APP_NAME: &str = "AutoSpicetify";
pub const LAUNCHER_NAME: &str = "Spicetify";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const PUBLISHER: &str = "Pinou007 (Open Source Fan Extension)";
pub const REPO_URL: &str = "https://github.com/Pinou007/AutoSpicetify";
pub const WEBSITE_URL: &str = "https://autospicetify.pinou007.fr";
pub const SPICETIFY_OFFICIAL_URL: &str = "https://spicetify.app";
pub const SPICETIFY_GITHUB_URL: &str = "https://github.com/spicetify/cli";
pub const SPOTIFY_TERMS_URL: &str = "https://www.spotify.com/legal/end-user-agreement/";
