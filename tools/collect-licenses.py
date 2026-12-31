#!/usr/bin/env python3
"""Collects the licence texts of all Rust crates contained in Pegel.

Result: THIRD-PARTY-LICENSES.txt (included in every package).
Run after changing dependencies:  ./tools/collect-licenses.py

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
    """All crates that end up in the finished program (without pure build and test tools)."""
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
    "PEGEL – THIRD-PARTY LICENCES", line, "",
    "Pegel itself is licensed under GPL-3.0-or-later. It contains the following",
    "components by other authors. Many thanks to all of them!", "",
    "The source code of every Rust crate is available at https://crates.io/crates/<name>.", "",
    "Additionally in the Windows package: FFmpeg (LGPL, build from",
    "https://github.com/BtbN/FFmpeg-Builds, source code https://ffmpeg.org), licence",
    "text in the subfolder \"ffmpeg\". Additionally in the AppImage: unmodified system",
    "libraries from Ubuntu (including WebKitGTK and GTK, LGPL), licence texts in the",
    "AppImage under usr/share/doc, source code https://packages.ubuntu.com.", "", "",
    "OVERVIEW", line, "",
]
out += [f"{p['name']} {p['version']} – {p['license'] or 'see licence text'}"
        + (f" – {p['repository']}" if p["repository"] else "") for p in pkgs]
if without:
    out += ["", "", "WITHOUT A LICENCE FILE", line, "",
            "These crates state their licence only in the package metadata:", ""]
    out += [f"{p['name']} {p['version']} – {p['license']} – {', '.join(p['authors']) or 'authors: see source'}" for p in without]
out += ["", "", "LICENCE TEXTS", line]
for text, users in texts.values():
    out += ["", "", line, "Applies to: " + ", ".join(sorted(set(users))), line, "", text]
(ROOT / "THIRD-PARTY-LICENSES.txt").write_text("\n".join(out) + "\n", encoding="utf-8")
print(f"{len(pkgs)} crates, {len(texts)} different texts, {len(without)} without a licence file")
for p in without:
    print("  ", p["name"], p["license"])
