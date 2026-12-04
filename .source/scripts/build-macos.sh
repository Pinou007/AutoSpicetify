#!/usr/bin/env bash
# Build AutoSpicetify macOS Universal / Arch .app bundles & release archive
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/../.." && pwd)"
SRC_DIR="$ROOT_DIR/.source"
ARCH="$(uname -m)"
OUT_DIR="$ROOT_DIR/release"
mkdir -p "$OUT_DIR" "$SRC_DIR/dist"

cargo test --manifest-path "$SRC_DIR/Cargo.toml" --workspace
cargo build --manifest-path "$SRC_DIR/Cargo.toml" --release -p spicetify-launcher -p autospicetify-app -p autospicetify-uninstaller

(cd "$SRC_DIR/target/release" && zip -9 "$SRC_DIR/dist/payload.zip" Spicetify AutoSpicetify AutoSpicetify-Uninstaller)
cargo build --manifest-path "$SRC_DIR/Cargo.toml" --release -p autospicetify-installer --features embed-payload

APP_DIR="$OUT_DIR/AutoSpicetify-Installer.app"
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"
cp "$SRC_DIR/target/release/AutoSpicetify-Installer" "$APP_DIR/Contents/MacOS/AutoSpicetify-Installer"
chmod +x "$APP_DIR/Contents/MacOS/AutoSpicetify-Installer"

cat > "$APP_DIR/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>AutoSpicetify Installer</string>
  <key>CFBundleIdentifier</key><string>fr.pino007.autospicetify.installer</string>
  <key>CFBundleVersion</key><string>1.0.0</string>
  <key>CFBundleExecutable</key><string>AutoSpicetify-Installer</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST

tar -C "$OUT_DIR" -czf "$OUT_DIR/AutoSpicetify-macos-$ARCH.tar.gz" "AutoSpicetify-Installer.app"
echo "macOS release created: $OUT_DIR/AutoSpicetify-macos-$ARCH.tar.gz"
