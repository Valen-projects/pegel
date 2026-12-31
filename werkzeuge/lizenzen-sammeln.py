#!/usr/bin/env python3
"""Sammelt die Lizenztexte aller Rust-Bausteine, die in Pegel stecken.

Ergebnis: DRITTANBIETER-LIZENZEN.txt (liegt jedem Paket bei).
Aufruf nach Änderungen an den Abhängigkeiten:  ./werkzeuge/lizenzen-sammeln.py

SPDX-License-Identifier: GPL-3.0-or-later
"""
import collections
import json
import pathlib
import re
import subprocess

ROOT = pathlib.Path(__file__).resolve().parent.parent
TARGETS = ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"]
NAMES = re.compile(r"^(licen[sc]e|copying|copyright|notice|unlicense)", re.I)


def packages(target):
    """Alle Bausteine, die ins fertige Programm kommen (ohne reine Bau- und Test-Werkzeuge)."""
    meta = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target], cwd=ROOT))
    by_id = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    own = set(meta["workspace_members"])
    seen, todo = set(), list(own)
    while todo:
        i = todo.pop()
        if i in seen:
            continue
        seen.add(i)
        for d in nodes[i]["deps"]:
            if any(k["kind"] is None for k in d["dep_kinds"]):
                todo.append(d["pkg"])
    return {i: by_id[i] for i in seen - own}


found = {}
for t in TARGETS:
    found.update(packages(t))
pkgs = sorted(found.values(), key=lambda p: (p["name"].lower(), p["version"]))

texts = collections.OrderedDict()
without = []
for p in pkgs:
    folder = pathlib.Path(p["manifest_path"]).parent
    files = sorted(f for f in folder.iterdir() if f.is_file() and NAMES.match(f.name))
    if not files:
        without.append(p)
    for f in files:
        text = f.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip()
        texts.setdefault(re.sub(r"\s+", " ", text), (text, []))[1].append(f"{p['name']} {p['version']}")

line = "=" * 78
out = [
    "PEGEL – LIZENZEN DER VERWENDETEN BAUSTEINE", line, "",
    "Pegel selbst steht unter der GPL-3.0-or-later. Es enthält die folgenden",
    "Bausteine anderer Autoren. Vielen Dank an alle!", "",
    "(Third-party components included in Pegel, with their licences.)", "",
    "Den Quelltext jedes Rust-Bausteins gibt es unter https://crates.io/crates/<Name>.", "",
    "Zusätzlich im Windows-Paket: FFmpeg (LGPL, Ausgabe von",
    "https://github.com/BtbN/FFmpeg-Builds, Quelltext https://ffmpeg.org), Lizenztext",
    "im Unterordner \"ffmpeg\". Zusätzlich im AppImage: unveränderte",
    "Systembibliotheken aus Ubuntu (u. a. WebKitGTK und GTK, LGPL), Lizenztexte im",
    "AppImage unter usr/share/doc, Quelltext https://packages.ubuntu.com.", "", "",
    "ÜBERSICHT", line, "",
]
out += [f"{p['name']} {p['version']} – {p['license'] or 'siehe Lizenztext'}"
        + (f" – {p['repository']}" if p["repository"] else "") for p in pkgs]
if without:
    out += ["", "", "OHNE EIGENE LIZENZDATEI", line, "",
            "Diese Bausteine nennen ihre Lizenz nur in den Paketangaben:", ""]
    out += [f"{p['name']} {p['version']} – {p['license']} – {', '.join(p['authors']) or 'Autoren siehe Quelle'}" for p in without]
out += ["", "", "LIZENZTEXTE", line]
for text, users in texts.values():
    out += ["", "", line, "Gilt für: " + ", ".join(sorted(set(users))), line, "", text]
(ROOT / "DRITTANBIETER-LIZENZEN.txt").write_text("\n".join(out) + "\n", encoding="utf-8")
print(f"{len(pkgs)} Bausteine, {len(texts)} verschiedene Texte, {len(without)} ohne Lizenzdatei")
for p in without:
    print("  ", p["name"], p["license"])
