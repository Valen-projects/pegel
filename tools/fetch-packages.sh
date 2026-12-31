#!/usr/bin/env bash
# Builds all packages (Linux and Windows) on GitHub, downloads them to the
# folder "pakete/", signs the AppImage for the update function and writes
# latest.json. Always builds what is on GitHub (main).
#
#   ./tools/fetch-packages.sh           build and download
#   ./tools/fetch-packages.sh <run id>  download a finished run
#
# Needs: gh (signed in), tauri-cli and the private key at
#   ~/.config/pegel/signatur/updater.key  (NEVER goes into the repository)
#
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail
cd "$(dirname "$(readlink -f "$0")")/.."
KEY="$HOME/.config/pegel/signatur/updater.key"
OUT="$PWD/pakete"
VERSION="$(sed -n 's/^ *"version": *"\(.*\)",/\1/p' src-tauri/tauri.conf.json | head -1)"

RUN="${1:-}"
if [[ -z "$RUN" ]]; then
  RUN="$(gh workflow run packages.yml | grep -o '[0-9]*$')"
  echo "Build started (run $RUN), this takes about 20 minutes …"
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
echo "Done. The packages for version $VERSION are in: $OUT"
ls -lh "$OUT"
