# AutoSpicetify — GDPR (RGPD) Compliance Statement

## 1. Data Minimization & Privacy by Design
- **Zero Telemetry / Zero Analytics**: AutoSpicetify sends **no** usage metrics, crash reports, IP logs, or identifiers to Pinou007 or any third party.
- **Zero Cookies on Website**: `https://autospicetify.pinou007.fr` uses no cookies, no `localStorage` tracking, and no third-party analytics scripts.
- **Strict Local Storage**: User preferences (language, install path, startup toggle, last patched Spotify version) reside exclusively on the user's own device at:
  - Windows: `%APPDATA%\AutoSpicetify\config.json`
  - macOS: `~/Library/Application Support/AutoSpicetify/config.json`

## 2. Explicit Consent
- During installation (`Step 2`), users must explicitly review and check both the Terms/Disclaimer box and the GDPR Local Storage consent box before any configuration file is written or download begins.

## 3. Data Subject Rights (Built Into UI)
- **Right of Access & Portability (Art. 15 & 20 GDPR)**: The **Legal & GDPR** tab in `AutoSpicetify` provides a one-click **Export My Local Data (JSON)** button.
- **Right to Erasure (Art. 17 GDPR)**: Both the **Legal & GDPR** tab (`Erase All Local Data`) and `AutoSpicetify-Uninstaller` delete all local settings and logs cleanly.
