#!/usr/bin/env bash
# Startet Pegel.
#
# Baut das Programm vorher automatisch neu, falls sich am Code etwas geändert hat
# (beim allerersten Mal dauert das einige Minuten, danach nur Sekunden).
#
# SPDX-License-Identifier: GPL-3.0-or-later
set -uo pipefail

cd "$(dirname "$(readlink -f "$0")")" || exit 1

LOG_DIR="${XDG_STATE_HOME:-$HOME/.local/state}/pegel"
LOG="$LOG_DIR/build.log"
ICON="$PWD/src-tauri/icons/icon.png"
mkdir -p "$LOG_DIR"

notify() {
  command -v notify-send >/dev/null 2>&1 && notify-send -a Pegel -i "$ICON" "Pegel" "$1"
}

# Bauen (Cargo erkennt selbst, ob überhaupt etwas zu tun ist).
cargo build -p pegel >"$LOG" 2>&1 &
build_pid=$!

# Dauert es länger als 3 Sekunden, kurz Bescheid geben.
( sleep 3; kill -0 "$build_pid" 2>/dev/null && notify "Pegel wird vorbereitet … beim ersten Mal kann das ein paar Minuten dauern." ) &

if ! wait "$build_pid"; then
  notify "Pegel konnte nicht gebaut werden. Details stehen in: $LOG"
  echo "Bauen fehlgeschlagen – siehe $LOG" >&2
  exit 1
fi

exec ./target/debug/pegel "$@"
