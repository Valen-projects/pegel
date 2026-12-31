#!/usr/bin/env bash
# Creates an application menu entry for the development version of Pegel
# (~/.local/share/applications/pegel.desktop).
# Can be run again at any time, e.g. after moving the project folder.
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
GenericName=Music Player
Comment=Compact open-source music player
Exec="$PROJECT/run-dev.sh"
Icon=$PROJECT/src-tauri/icons/icon.png
Terminal=false
Categories=AudioVideo;Audio;Player;
StartupWMClass=pegel
EOF

chmod +x "$PROJECT/run-dev.sh"
command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$TARGET_DIR" || true

echo "Launcher created: $TARGET"
