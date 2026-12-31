#!/usr/bin/env bash
# Starts the development version of Pegel.
#
# Rebuilds the program first if the code has changed
# (a few minutes the very first time, only seconds afterwards).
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

# Build (Cargo knows by itself whether there is anything to do).
cargo build -p pegel >"$LOG" 2>&1 &
build_pid=$!

# Show a short notice if it takes longer than 3 seconds.
( sleep 3; kill -0 "$build_pid" 2>/dev/null && notify "Preparing Pegel … this can take a few minutes the first time." ) &

if ! wait "$build_pid"; then
  notify "Pegel could not be built. Details: $LOG"
  echo "Build failed – see $LOG" >&2
  exit 1
fi

exec ./target/debug/pegel "$@"
