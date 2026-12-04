<div align="center">
  <img src=".source/assets/icons/autospicetify.png" width="108" alt="AutoSpicetify Logo" />
  <h1>AutoSpicetify</h1>
  <p><strong>A sleek, Spotify-styled installer &amp; automatic restoration guardian for Spicetify on Windows and macOS.</strong></p>
  <p>
    <a href="https://autospicetify.pino007.fr">Website</a> &bull;
    <a href="https://spicetify.app">Official Spicetify</a> &bull;
    <a href="https://github.com/spicetify/cli">Spicetify CLI</a> &bull;
    <a href="https://github.com/Pinou007/AutoSpicetify/releases">Releases</a>
  </p>
</div>

---

## Why AutoSpicetify?
Whenever **Spotify** updates itself, **Spicetify** patches are wiped out until you manually open a terminal and run `spicetify backup apply`.  
**AutoSpicetify** solves that permanently with a native, zero-terminal experience:

- **Real Aesthetic GUI Installer**: Spotify-inspired dark UI (`AutoSpicetify-Installer.exe` / `.app`) with UAC admin elevation, custom install folder picker, startup toggle, legal & GDPR consent screens, and zero terminal windows.
- **Automatic Non-Store Spotify Setup**: Automatically detects and uninstalls incompatible Microsoft Store (`UWP`) or stale Spotify builds, installs the official Desktop version of Spotify, and deploys verified Spicetify CLI + Marketplace (with SHA-256 checksum validation).
- **Auto-Restore on Every Launch**: Replaces your `Spotify` shortcut on Desktop and Start Menu with **`Spicetify`** (with the Spicetify icon). Every time you open **Spicetify**, it runs `spicetify backup apply` automatically and launches Spotify patched!
- **AutoSpicetify Control Center**: Appears alongside **Spicetify** in Windows Programs / Start Menu. Turns complex `spicetify` CLI commands into simple one-click toggles and buttons:
  - Toggle auto-launch on startup & auto-restore behavior
  - One-click **Backup**, **Restore Vanilla**, **Export/Import Config ZIP**
  - Switch **Themes & Color Schemes**, install/update **Spicetify Marketplace**
  - Enable, disable, or **uninstall Extensions & Custom Apps**
  - Upgrade Spicetify CLI, repair shortcuts, or clean-reinstall Desktop Spotify
- **36 Languages + RTL Support**: Translated across European languages, English, and top spoken global languages (including Arabic RTL).
- **GDPR / RGPD Compliant by Design**: Zero telemetry, zero analytics, zero cookies, local-only settings, plus built-in JSON export and one-click local data erasure.

---

## Quick Install

### Option 1 — Download Installer
Download **`AutoSpicetify-Installer.exe`** (Windows) or the macOS bundle from the [GitHub Releases](https://github.com/Pinou007/AutoSpicetify/releases/latest) page or visit **[autospicetify.pino007.fr](https://autospicetify.pino007.fr)**.

### Option 2 — `curl` One-Line Install
**Windows (Command Prompt / PowerShell):**
```bat
curl.exe -fsSL https://autospicetify.pino007.fr/install.ps1 -o "%TEMP%\as.ps1" && powershell -NoProfile -ExecutionPolicy Bypass -File "%TEMP%\as.ps1"
```

**macOS (Terminal):**
```sh
curl -fsSL https://autospicetify.pino007.fr/install.sh | sh
```

---

## Official Spicetify Links
AutoSpicetify wraps and automates the official Spicetify ecosystem:
- Official Website: **[https://spicetify.app](https://spicetify.app)**
- Spicetify CLI Source (LGPL-2.1): **[https://github.com/spicetify/cli](https://github.com/spicetify/cli)**
- Spicetify Marketplace (MIT): **[https://github.com/spicetify/marketplace](https://github.com/spicetify/marketplace)**

---

## Building from Source (Windows)
Requirements: Rust (`cargo`), Python 3.10+ (`pillow`), Node.js (for i18n verification).
```bat
build.bat
```
Outputs `AutoSpicetify-Installer.exe`, `AutoSpicetify-Portable-win64.zip`, and `SHA256SUMS.txt` inside `.\release\`.

---

## Disclaimer & Attribution
- **Not Affiliated**: AutoSpicetify is **NOT** affiliated with, endorsed by, or connected to **Spotify AB** or the **official Spicetify team**. It is an independent fan-made open-source utility created solely to simplify configuration and resolve post-update restoration issues.
- **Open Source & AI Disclosure**: Released under the [MIT License](LICENSE). This project is open source and was partly developed with AI assistance via **Gemini 4 Hydrogen**.
- **Privacy (GDPR / RGPD)**: AutoSpicetify collects **zero personal data**, embeds **zero tracking**, and operates strictly locally on your machine. See [GDPR Compliance](.documentation/GDPR_COMPLIANCE.md).
