# Execution Report 08 — Spicetify Global `--bypass-admin` Fix, 4-Checkbox Terms & Website Overhaul

## Summary
Resolved the `spicetify ["config", "custom_apps", "marketplace"]` admin error, updated the Installer with 4 separate Terms & Disclaimer checkboxes and `Minimized` startup default, added spinning update-arrow animations to the logo and favicon, and rebuilt the website with unified sticky navbar/footer, mobile burger menu, dedicated `download.html`, categorized `docs.html`, `terms.html`, and updated `thanks.html` & `goodbye.html`.

## Root Cause & Fixes
1. **`spicetify config ...` Admin Privilege Error**:
   - *Cause*: `run_spicetify()` only appended `--bypass-admin` for `apply`, `backup`, `restore`, and `update`, omitting `config` (which `install_marketplace()` and `install_complement_extension()` call).
   - *Fix*: Verified `spicetify config ... --bypass-admin` exits 0; updated `run_spicetify()` in `.source/crates/autospicetify-core/src/spicetify.rs` to pass `--bypass-admin` for all subcommands when elevated (excluding `--version`), followed by `ensure_user_permissions_for_spotify()`.
2. **Installer & Logo Updates**:
   - Added 4 required Terms checkboxes (`Spotify`, `Spicetify`, `AutoSpicetify`, `Disclaimer`) with expanded local-only / no-liability AutoSpicetify terms.
   - Defaulted startup mode to `minimized`.
   - Added CSS spinning update arrows (`.spin-arrows`) and SVG favicon (`assets/autospicetify.svg`).
3. **Website Consistency & Responsiveness**:
   - Unified sticky navbar (with mobile hamburger drawer) and sober footer (transparent theme/language buttons, permanent disclaimer, external-link warning modal for `spicetify.app`) injected via `site.js`.
   - Created dedicated `download.html` (Windows/macOS/Linux SVG icons -> x86/x64/ARM64 + Installer/Portable) and `terms.html`, upgraded `docs.html` with category sidebar, removed GitHub links from `thanks.html`, and separated feedback from reinstall on `goodbye.html`.

## Validation Status
- `python .extra\test_i18n.py`: Passed (`Verified 36 languages x 93 keys`).
- `cargo test -p autospicetify-core -p spicetify-launcher -p autospicetify-app`: Passed (`7/7` tests).
- `cmd /c build.bat`: Passed cleanly; `AutoSpicetify-Installer.exe`, `AutoSpicetify-Portable-win64.zip`, `SHA256SUMS.txt` generated.
- Screenshots verified: `ui_website.png`, `ui_mobile.png`, `ui_download.png`, `ui_docs.png`, `ui_thanks.png`, `ui_goodbye.png`.

---
ExtraPrompte v 1.0.0
AI Model: Gemini 4 Hydrogen
Developed by: Pinou007
