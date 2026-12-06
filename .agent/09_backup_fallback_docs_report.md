# Execution Report 09 — Existing-Backup Fallback, Window Minimize Removal, Spicetify Preview & Expanded Docs

## Summary
Fixed the `spicetify ["backup", "apply"]` error when a backup already exists, removed the minimize button from the Installer window, integrated the official Spicetify preview image (`assets/spicetify-preview.webp`) into `index.html`, and expanded `docs.html` with 7 structured documentation sections.

## Root Cause & Fixes
1. **`spicetify ["backup", "apply"]` Existing Backup Error**:
   - *Cause*: When Spicetify already has a valid backup for the current Spotify version, `spicetify backup apply` aborts asking to run `spicetify restore backup`.
   - *Fix*: Updated `backup_and_apply()` in `.source/crates/autospicetify-core/src/spicetify.rs` to automatically fall back to `spicetify restore backup apply` (and `spicetify apply` if needed).
2. **Installer Minimize Button Removed**:
   - Added `.with_minimizable(false)` in `.source/crates/autospicetify-installer/src/main.rs` so only the Close button remains.
3. **Website Hero & Documentation**:
   - Downloaded `https://spicetify.app/_astro/1.Bh8P4Y11_Zh8Mfy.webp` to `assets/spicetify-preview.webp` and embedded it inside the angled hero showcase in `index.html`.
   - Expanded `docs.html` with 7 categories: How It Works, Installation Guide, Included Features, Troubleshooting & Logs, Command-Line (curl), Official Spicetify, and App & Tech Stack.

## Validation Status
- `python .extra\test_i18n.py`: Passed (`Verified 36 languages x 93 keys`).
- `cargo test -p autospicetify-core -p spicetify-launcher -p autospicetify-app`: Passed (`7/7` tests).
- `cmd /c build.bat`: Passed (`AutoSpicetify-Installer.exe`, `AutoSpicetify-Portable-win64.zip`, `SHA256SUMS.txt`).
- Screenshots verified: `.agent/screenshots/ui_website.png`, `.agent/screenshots/ui_docs.png`.

---
ExtraPrompte v 1.0.0
AI Model: Gemini 4 Hydrogen
Developed by: Pinou007
