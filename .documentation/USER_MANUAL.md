# AutoSpicetify — User & Developer Manual

## For Users
1. **Install**: Run `AutoSpicetify-Installer.exe` (Windows) or `install.sh` (macOS). Accept the Terms, Disclaimer, and GDPR notice, select your install folder, and choose your options (such as launch at startup).
2. **Everyday Use**: Always open **Spicetify** (from your Desktop or Start Menu). It replaces the plain Spotify shortcut, automatically runs `spicetify backup apply` when needed so Spotify updates never break your setup, and opens Spotify patched.
3. **Customize**: Open **AutoSpicetify** from the Start Menu or Windows Programs to toggle startup launch, switch themes, uninstall extensions/custom apps, create ZIP backups, or restore vanilla Spotify.

## For Developers
- **Build Windows Release**: Run `build.bat` from the repository root.
- **Run Unit Tests**: `cargo test --manifest-path .source/Cargo.toml --workspace`
- **Verify Translations**: `python .extra/test_i18n.py`
