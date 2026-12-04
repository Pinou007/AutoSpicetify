#!/usr/bin/env sh
# AutoSpicetify macOS Curl Installer
# Open-source fan-made companion (not affiliated with Spotify AB or official Spicetify).
set -eu

REPO="Pinou007/AutoSpicetify"
ARCH="$(uname -m)"
if [ "$ARCH" = "arm64" ]; then
  ASSET="AutoSpicetify-macos-arm64.tar.gz"
else
  ASSET="AutoSpicetify-macos-x86_64.tar.gz"
fi

TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Downloading AutoSpicetify Installer ($ASSET)..."
URL="https://github.com/$REPO/releases/latest/download/$ASSET"
curl -fsSL "$URL" -o "$TMP_DIR/$ASSET"

echo "Extracting AutoSpicetify Installer..."
tar -xzf "$TMP_DIR/$ASSET" -C "$TMP_DIR"

if [ -d "$TMP_DIR/AutoSpicetify-Installer.app" ]; then
  open "$TMP_DIR/AutoSpicetify-Installer.app"
elif [ -x "$TMP_DIR/AutoSpicetify-Installer" ]; then
  "$TMP_DIR/AutoSpicetify-Installer"
else
  echo "Installer extracted to $TMP_DIR"
  exit 1
fi
