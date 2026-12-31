#!/usr/bin/env python3
"""Prüft die Übersetzungen von Pegel (Oberfläche und Rust-Kern).

Gemeldet werden: fehlende und überflüssige Einträge, Platzhalter wie {name},
die in einer Übersetzung fehlen, und Zeichen, die im HTML stören würden.

    ./werkzeuge/uebersetzungen-pruefen.py

SPDX-License-Identifier: GPL-3.0-or-later
"""
import ast
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LANGUAGES = ["en", "es", "fr"]
STRING = r"'((?:[^'\\]|\\.)*)'"
problems = []


def placeholders(text):
    return sorted(set(re.findall(r"\{(\w+)\}", text)))


def check(where, key, value, plural_ok=True):
    forms = value if isinstance(value, list) else [value]
    if isinstance(value, list) and (len(value) != 2 or not plural_ok or "{n}" not in key):
        problems.append(f"{where}: [Einzahl, Mehrzahl] passt nicht: {key}")
    for form in forms:
        if not form.strip():
            problems.append(f"{where}: leer: {key}")
        if placeholders(form) != placeholders(key):
            problems.append(f"{where}: Platzhalter passen nicht: {key} -> {form}")
        if re.search(r'["<>]', form):
            problems.append(f'{where}: Zeichen " < > nicht erlaubt: {form}')


def load(language):
    text = (ROOT / f"ui/js/lang/{language}.js").read_text()
    pairs = re.findall(r'^  ("(?:[^"\\]|\\.)*"): (.+),$', text, re.M)
    if len(pairs) != len(re.findall(r'^  "', text, re.M)):
        problems.append(f"{language}.js: Zeile nicht lesbar")
    table = {}
    for key, value in pairs:
        key = json.loads(key)
        if key in table:
            problems.append(f"{language}.js: doppelt: {key}")
        table[key] = json.loads(value)
    return table


# --- Oberfläche ---------------------------------------------------------------
used = {}
for file in sorted((ROOT / "ui/js").rglob("*.js")):
    if "lang" in file.relative_to(ROOT / "ui/js").parts or file.name == "i18n.js":
        continue
    source = file.read_text()
    for match in re.finditer(r"(?<![\w.])(?:Pegel\.)?(?:t|tr)\(" + STRING, source):
        used.setdefault(ast.literal_eval(f"'{match[1]}'"), file.name)

for language in LANGUAGES:
    table = load(language)
    for key in used.keys() - table.keys():
        problems.append(f"{language}.js: fehlt ({used[key]}): {key}")
    for key in table.keys() - used.keys():
        problems.append(f"{language}.js: wird nicht benutzt: {key}")
    for key, value in table.items():
        check(f"{language}.js", key, value)
for key, value in load("de").items():
    if key not in used:
        problems.append(f"de.js: wird nicht benutzt: {key}")
    check("de.js", key, value)

# --- Rust-Kern (Lücken und Platzhalter prüft der Test in i18n.rs) --------------
i18n = (ROOT / "crates/pegel-core/src/i18n.rs").read_text()
rows = set(re.findall(r'^    \["((?:[^"\\]|\\.)*)"', i18n, re.M))
in_rust = set()
for folder in ("crates/pegel-core/src", "src-tauri/src"):
    for file in sorted((ROOT / folder).rglob("*.rs")):
        if file.name == "i18n.rs":
            continue
        for match in re.finditer(r'(?<!\w)(?:tr!|t)\(\s*"((?:[^"\\]|\\.)*)"', file.read_text()):
            in_rust.add(match[1])
            if match[1] not in rows:
                problems.append(f"i18n.rs: fehlt ({file.name}): {match[1]}")
theme = (ROOT / "ui/css/themes/default.css").read_text().split(":root", 1)[1]
comments = {c.strip() for c in re.findall(r"/\*(.*?)\*/", theme, re.S)}
for comment in comments - rows:
    problems.append(f"i18n.rs: fehlt (default.css): {comment}")
for row in rows - in_rust - comments:
    problems.append(f"i18n.rs: wird nicht benutzt: {row}")

if problems:
    print("\n".join(sorted(problems)))
    sys.exit(f"{len(problems)} Problem(e) in den Übersetzungen")
print(f"Übersetzungen vollständig: {len(used)} Texte der Oberfläche, {len(rows)} des Kerns, {len(LANGUAGES) + 1} Sprachen")
