#!/usr/bin/env bash
# Builds the Linux packages on this computer.
#
# NOTE: They only run on systems that are at least as new as this one.
# For distribution use ./tools/fetch-packages.sh (builds on GitHub).
#
#   AppImage   a single file (with update function)
#   .deb       for Debian, Ubuntu, Mint …
#   .rpm       for Fedora, openSUSE …
#
# Result: folder "pakete/" in the project (not in Git).
#
# Signature for updates: if the private key exists at
#   ~/.config/pegel/signatur/updater.key
# the AppImage is signed with it (.sig file next to it). Without the key the
# packages are still built, just without a signature.
#
# Needed once: cargo install tauri-cli --version "^2" --locked
#
# SPDX-License-Identifier: GPL-3.0-or-later
set -euo pipefail

PROJECT="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
KEY="$HOME/.config/pegel/signatur/updater.key"
OUT="$PROJECT/pakete"
cd "$PROJECT"

if ! cargo tauri --version >/dev/null 2>&1; then
  echo "The build tool is missing. Install it once with:"
  echo "  cargo install tauri-cli --version \"^2\" --locked"
  exit 1
fi

EXTRA=()
if [[ -f "$KEY" ]]; then
  export TAURI_SIGNING_PRIVATE_KEY="$(cat "$KEY")"
  export TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""
  echo "Signing with $KEY"
else
  echo "No key found ($KEY) – building without a signature."
  EXTRA=(--config '{"bundle":{"createUpdaterArtifacts":false}}')
fi

# On Arch/CachyOS the bundled "strip" fails on newer binaries.
export NO_STRIP=true

echo "Building packages … this takes a few minutes."
cargo tauri build --bundles appimage,deb,rpm "${EXTRA[@]}"

VERSION="$(sed -n 's/^ *"version": *"\(.*\)",/\1/p' src-tauri/tauri.conf.json | head -1)"
mkdir -p "$OUT"
B=target/release/bundle
cp -f "$B"/appimage/*.AppImage "$OUT"/
cp -f "$B"/appimage/*.AppImage.sig "$OUT"/ 2>/dev/null || true
cp -f "$B"/deb/*.deb "$B"/rpm/*.rpm "$OUT"/

# For updates: latest.json (uploaded together with a release)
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
echo "Done. The packages are in: $OUT"
ls -lh "$OUT"
