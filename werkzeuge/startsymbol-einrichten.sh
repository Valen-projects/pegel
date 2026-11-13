#!/usr/bin/env bash
# Legt ein Startsymbol für Pegel im Anwendungsmenü an
# (~/.local/share/applications/pegel.desktop).
# Kann jederzeit erneut ausgeführt werden, z. B. wenn der Projektordner umzieht.
#
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail

PROJECT="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
TARGET_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
TARGET="$TARGET_DIR/pegel.desktop"

mkdir -p "$TARGET_DIR"
cat >"$TARGET" <<EOF
[Desktop Entry]
Type=Application
Name=Pegel
GenericName=Musikplayer
Comment=Kompakter Open-Source-Musikplayer
Exec="$PROJECT/pegel-starten.sh"
Icon=$PROJECT/src-tauri/icons/icon.png
Terminal=false
Categories=AudioVideo;Audio;Player;
StartupWMClass=pegel
EOF

chmod +x "$PROJECT/pegel-starten.sh"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$TARGET_DIR" || true

echo "Startsymbol angelegt: $TARGET"
