#!/usr/bin/env bash
# Baut die Linux-Pakete auf diesem Rechner.
#
# ACHTUNG: Sie laufen nur auf Systemen, die mindestens so neu sind wie dieses.
# Zum Weitergeben ./werkzeuge/pakete-holen.sh nehmen (baut auf GitHub).
#
#   AppImage   eine Datei (mit Update-Funktion)
#   .deb       für Debian, Ubuntu, Mint …
#   .rpm       für Fedora, openSUSE …
#
# Ergebnis: Ordner "pakete/" im Projekt (nicht im Git).
#
# Unterschrift für Updates: Liegt der private Schlüssel unter
#   ~/.config/pegel/signatur/updater.key
# wird das AppImage damit unterschrieben (Datei .sig daneben). Ohne Schlüssel
# wird trotzdem gebaut, nur eben ohne Unterschrift.
#
# Voraussetzung (einmalig): cargo install tauri-cli --version "^2" --locked
#
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail

PROJECT="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
KEY="$HOME/.config/pegel/signatur/updater.key"
OUT="$PROJECT/pakete"
cd "$PROJECT"

if ! cargo tauri --version >/dev/null 2>&1; then
  echo "Es fehlt das Bau-Werkzeug. Einmalig installieren mit:"
  echo "  cargo install tauri-cli --version \"^2\" --locked"
  exit 1
fi

EXTRA=()
if [[ -f "$KEY" ]]; then
  export TAURI_SIGNING_PRIVATE_KEY="$(cat "$KEY")"
  export TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""
  echo "Unterschreibe mit $KEY"
else
  echo "Kein Schlüssel gefunden ($KEY) – baue ohne Unterschrift."
  EXTRA=(--config '{"bundle":{"createUpdaterArtifacts":false}}')
fi

# Auf Arch/CachyOS scheitert das mitgelieferte "strip" an neueren Programmdateien.
export NO_STRIP=true

echo "Baue Pakete … das dauert einige Minuten."
cargo tauri build --bundles appimage,deb,rpm "${EXTRA[@]}"

VERSION="$(sed -n 's/^ *"version": *"\(.*\)",/\1/p' src-tauri/tauri.conf.json | head -1)"
mkdir -p "$OUT"
B=target/release/bundle
cp -f "$B"/appimage/*.AppImage "$OUT"/
cp -f "$B"/appimage/*.AppImage.sig "$OUT"/ 2>/dev/null || true
cp -f "$B"/deb/*.deb "$B"/rpm/*.rpm "$OUT"/

# Für Updates: latest.json (wird bei einer Veröffentlichung mit hochgeladen)
APPIMAGE="$(cd "$OUT" && ls -t ./*"$VERSION"*.AppImage | head -1 | sed 's#^\./##')"
if [[ -f "$OUT/$APPIMAGE.sig" ]]; then
  SIG="$(cat "$OUT/$APPIMAGE.sig")"
  cat >"$OUT/latest.json" <<JSON
{
  "version": "$VERSION",
  "notes": "",
  "pub_date": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "platforms": {
    "linux-x86_64": {
      "signature": "$SIG",
      "url": "https://github.com/Valen-projects/pegel/releases/download/v$VERSION/$APPIMAGE"
    }
  }
}
JSON
fi

echo
echo "Fertig. Die Pakete liegen in: $OUT"
ls -lh "$OUT"
