#!/usr/bin/env bash
# Baut alle Pakete (Linux und Windows) auf GitHub, lädt sie in den Ordner
# "pakete/", unterschreibt das AppImage für die Update-Funktion und legt
# latest.json an. Gebaut wird der Stand, der auf GitHub liegt (main).
#
#   ./werkzeuge/pakete-holen.sh             neu bauen und holen
#   ./werkzeuge/pakete-holen.sh <Lauf-Nr.>  einen fertigen Lauf holen
#
# Braucht: gh (angemeldet), tauri-cli und den privaten Schlüssel unter
#   ~/.config/pegel/signatur/updater.key  (kommt NIE ins Repository)
#
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
KEY="$HOME/.config/pegel/signatur/updater.key"
OUT="$PWD/pakete"
VERSION="$(sed -n 's/^ *"version": *"\(.*\)",/\1/p' src-tauri/tauri.conf.json | head -1)"

RUN="${1:-}"
if [[ -z "$RUN" ]]; then
  RUN="$(gh workflow run pakete.yml | grep -o '[0-9]*$')"
  echo "Bau gestartet (Lauf $RUN), das dauert etwa 20 Minuten …"
fi
gh run watch "$RUN" --exit-status --interval 30 >/dev/null

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
gh run download "$RUN" -D "$TMP"
mkdir -p "$OUT"
find "$TMP" -type f -exec cp -f {} "$OUT"/ \;

APPIMAGE="Pegel_${VERSION}_amd64.AppImage"
chmod +x "$OUT/$APPIMAGE"
cargo tauri signer sign --private-key-path "$KEY" --password "" --app-version "$VERSION" "$OUT/$APPIMAGE" >/dev/null
cat >"$OUT/latest.json" <<JSON
{
  "version": "$VERSION",
  "notes": "",
  "pub_date": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "platforms": {
    "linux-x86_64": {
      "signature": "$(cat "$OUT/$APPIMAGE.sig")",
      "url": "https://github.com/Valen-projects/pegel/releases/download/v$VERSION/$APPIMAGE"
    }
  }
}
JSON
echo "Fertig. Die Pakete für Version $VERSION liegen in: $OUT"
ls -lh "$OUT"
