#!/usr/bin/env bash
# Installiert Pegel für den aktuellen Benutzer (ohne Administrator-Rechte):
#
#   Programm       ~/.local/bin/pegel
#   Symbol         ~/.local/share/icons/hicolor/…/apps/pegel.(png|svg)
#   Startsymbol    ~/.local/share/applications/pegel.desktop
#
# Aufruf:
#   ./werkzeuge/installieren.sh             bauen und installieren (oder aktualisieren)
#   ./werkzeuge/installieren.sh --entfernen Pegel wieder entfernen
#
# Deine Einstellungen (Fensterpositionen, Lautstärke, letzter Ordner) bleiben
# in beiden Fällen erhalten.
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

if [[ "${1:-}" == "--entfernen" ]]; then
  rm -f "$BIN_DIR/pegel" "$DESKTOP"
  rm -f "$ICONS/32x32/apps/pegel.png" "$ICONS/128x128/apps/pegel.png" \
        "$ICONS/256x256/apps/pegel.png" "$ICONS/scalable/apps/pegel.svg"
  refresh_menus
  echo "Pegel wurde entfernt. (Deine Einstellungen bleiben erhalten.)"
  exit 0
fi

echo "Baue Pegel (fertige Version) … beim ersten Mal dauert das einige Minuten."
cd "$PROJECT"
cargo build --release -p pegel --features custom-protocol

echo "Installiere …"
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
echo "Fertig: Pegel ist installiert ($BIN_DIR/pegel) und im Anwendungsmenü zu finden."
