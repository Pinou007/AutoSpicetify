# AutoSpicetify — System Architecture

## Overview
AutoSpicetify is organized as a multi-crate Rust workspace using OS-native WebViews (`tao` + `wry`: WebView2 on Windows, WKWebView on macOS) for lightweight footprint (~30 MB RAM idle, zero background daemon bloat).

```mermaid
flowchart TD
    User["User clicks 'Spicetify' shortcut"] --> Launcher["Spicetify.exe (Launcher)"]
    Launcher --> CheckRunning{"Spotify running?"}
    CheckRunning -- Yes --> FocusSpotify["Launch/Focus Spotify.exe"]
    CheckRunning -- No --> NeedPatch{"Always re-apply OR version changed?"}
    NeedPatch -- Yes --> Splash["Floating Mini Pill Splash"]
    Splash --> BackupApply["spicetify backup apply (CREATE_NO_WINDOW)"]
    BackupApply --> RepairLnk["Repair Spicetify.lnk if needed"]
    NeedPatch -- No --> RepairLnk
    RepairLnk --> FocusSpotify

    Settings["User opens 'AutoSpicetify'"] --> AppGUI["AutoSpicetify.exe (Control Center)"]
    AppGUI --> Core["autospicetify-core"]
    Core --> Config["config.json (Local GDPR Store)"]
    Core --> SpicetifyCLI["spicetify CLI / Marketplace"]
    Core --> SpotifyMgr["Official Desktop Spotify Manager"]
```

## Components
| Crate / Path | Output Binary | Privileges | Role |
| :--- | :--- | :--- | :--- |
| `crates/autospicetify-core` | Library | — | Config, security, Spotify/Spicetify automation, shortcuts, registry |
| `crates/spicetify-launcher` | `Spicetify.exe` | Standard (`asInvoker`) | Replaces Spotify shortcut; auto-restores & launches Spotify |
| `crates/autospicetify-app` | `AutoSpicetify.exe` | Standard (`asInvoker`) | Visual configuration center for Spicetify & GDPR controls |
| `crates/autospicetify-uninstaller` | `AutoSpicetify-Uninstaller.exe` | Admin (`requireAdministrator`) | Restores vanilla Spotify, cleans registry, shortcuts, and local data |
| `crates/autospicetify-installer` | `AutoSpicetify-Installer.exe` | Admin (`requireAdministrator`) | Self-contained Spotify-styled GUI installer embedding `payload.zip` |
