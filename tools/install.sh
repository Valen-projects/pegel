#!/usr/bin/env bash
# Installs Pegel for the current user (no administrator rights needed):
#
#   Program        ~/.local/bin/pegel
#   Icon           ~/.local/share/icons/hicolor/…/apps/pegel.(png|svg)
#   Menu entry     ~/.local/share/applications/pegel.desktop
#
# Usage:
#   ./tools/install.sh              build and install (or update)
#   ./tools/install.sh --uninstall  remove Pegel again
#
# Your settings (window positions, volume, last folder) are kept in both cases.
#
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail

PROJECT="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
BIN_DIR="$HOME/.local/bin"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}"
ICONS="$DATA/icons/hicolor"
APPS="$DATA/applications"
DESKTOP="$APPS/pegel.desktop"

refresh_menus() {
  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APPS" || true
  command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t "$ICONS" 2>/dev/null || true
}

if [[ "${1:-}" == "--uninstall" ]]; then
  rm -f "$BIN_DIR/pegel" "$DESKTOP"
  rm -f "$ICONS/32x32/apps/pegel.png" "$ICONS/128x128/apps/pegel.png" \
        "$ICONS/256x256/apps/pegel.png" "$ICONS/scalable/apps/pegel.svg"
  refresh_menus
  echo "Pegel has been removed. (Your settings are kept.)"
  exit 0
fi

echo "Building Pegel (release version) … this takes a few minutes the first time."
cd "$PROJECT"
cargo build --release -p pegel --features custom-protocol

echo "Installing …"
install -Dm755 target/release/pegel "$BIN_DIR/pegel"
install -Dm644 src-tauri/icons/32x32.png       "$ICONS/32x32/apps/pegel.png"
install -Dm644 src-tauri/icons/128x128.png     "$ICONS/128x128/apps/pegel.png"
install -Dm644 src-tauri/icons/128x128@2x.png  "$ICONS/256x256/apps/pegel.png"
install -Dm644 src-tauri/icons/pegel.svg       "$ICONS/scalable/apps/pegel.svg"

mkdir -p "$APPS"
cat >"$DESKTOP" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Pegel
GenericName=Music Player
GenericName[de]=Musikplayer
GenericName[es]=Reproductor de música
GenericName[fr]=Lecteur de musique
Comment=Compact open-source music player
Comment[de]=Kompakter Open-Source-Musikplayer
Comment[es]=Reproductor de música compacto de código abierto
Comment[fr]=Lecteur de musique compact et open source
Exec=$BIN_DIR/pegel
Icon=pegel
Terminal=false
Categories=AudioVideo;Audio;Player;
Keywords=Music;Musik;Música;Musique;Player;MP3;FLAC;
StartupWMClass=pegel
DESKTOP

refresh_menus
echo "Done: Pegel is installed ($BIN_DIR/pegel) and available in the application menu."
