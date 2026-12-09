<div align="center">
  <img src=".source/assets/icons/autospicetify.png" width="96" alt="AutoSpicetify" />
  <h1>AutoSpicetify</h1>
  <p>Simple Spotify-styled installer and auto-restore launcher for Spicetify on Windows and macOS.</p>
  <p>
    <a href="https://autospicetify.pinou007.fr">Website</a> &bull;
    <a href="https://spicetify.app">Official Spicetify</a> &bull;
    <a href="https://github.com/spicetify/cli">Spicetify CLI</a> &bull;
    <a href="https://github.com/Pinou007/AutoSpicetify/releases">Releases</a>
  </p>
</div>

---

## Features
- **Clean Installer**: Native Spotify-styled setup for Windows and macOS with language selection, install path picker, startup toggle, and Marketplace option.
- **Smart Spotify Detection**: Automatically replaces incompatible Microsoft Store Spotify with official Desktop Spotify, or patches your existing Desktop Spotify directly.
- **Auto-Restore on Launch**: Replaces the Spotify shortcut with **Spicetify** so your themes and extensions stay working after every Spotify update.
- **Simple Settings App**: Manage startup, themes, extensions, custom apps, and backups without using a terminal.
- **36 Languages**: Full European and major global language support.

---

## Install

Download **`AutoSpicetify-Installer.exe`** from [Releases](https://github.com/Pinou007/AutoSpicetify/releases/latest) or run via `curl`:

**Windows:**
```bat
curl.exe -fsSL https://autospicetify.pinou007.fr/install.ps1 -o "%TEMP%\as.ps1" && powershell -NoProfile -ExecutionPolicy Bypass -File "%TEMP%\as.ps1"
```

**macOS:**
```sh
curl -fsSL https://autospicetify.pinou007.fr/install.sh | sh
```

---

## Build from Source
```bat
build.bat
```

---

## Disclaimer
AutoSpicetify is **not** affiliated with Spotify AB or the official Spicetify team. It is an independent fan-made open-source project (MIT License), partly developed with AI via **Gemini 4 Hydrogen**.
