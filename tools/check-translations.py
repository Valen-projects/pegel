#!/usr/bin/env python3
"""Checks the translations of Pegel (user interface and Rust core).

Reports missing and unused entries, placeholders such as {name} that are
missing in a translation, and characters that would break the HTML.

    ./tools/check-translations.py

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
        problems.append(f"{where}: [singular, plural] does not fit: {key}")
    for form in forms:
        if not form.strip():
            problems.append(f"{where}: empty: {key}")
        if placeholders(form) != placeholders(key):
            problems.append(f"{where}: placeholders do not match: {key} -> {form}")
        if re.search(r'["<>]', form):
            problems.append(f'{where}: characters " < > not allowed: {form}')


def load(language):
    text = (ROOT / f"ui/js/lang/{language}.js").read_text()
    pairs = re.findall(r'^  ("(?:[^"\\]|\\.)*"): (.+),$', text, re.M)
    if len(pairs) != len(re.findall(r'^  "', text, re.M)):
        problems.append(f"{language}.js: unreadable line")
    table = {}
    for key, value in pairs:
        key = json.loads(key)
        if key in table:
            problems.append(f"{language}.js: duplicate: {key}")
        table[key] = json.loads(value)
    return table


# --- User interface ---------------------------------------------------------------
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
        problems.append(f"{language}.js: missing ({used[key]}): {key}")
    for key in table.keys() - used.keys():
        problems.append(f"{language}.js: unused: {key}")
    for key, value in table.items():
        check(f"{language}.js", key, value)
for key, value in load("de").items():
    if key not in used:
        problems.append(f"de.js: unused: {key}")
    check("de.js", key, value)

# --- Rust core (gaps and placeholders are checked by the test in i18n.rs) --------------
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
                problems.append(f"i18n.rs: missing ({file.name}): {match[1]}")
theme = (ROOT / "ui/css/themes/default.css").read_text().split(":root", 1)[1]
# The comments in default.css are in English (second column of the table).
german = {en: de for de, en in re.findall(r'^    \["((?:[^"\\]|\\.)*)", "((?:[^"\\]|\\.)*)"', i18n, re.M)}
comments = set()
for comment in {c.strip() for c in re.findall(r"/\*(.*?)\*/", theme, re.S)}:
    if comment in german:
        comments.add(german[comment])
    else:
        problems.append(f"i18n.rs: missing (default.css): {comment}")
for row in rows - in_rust - comments:
    problems.append(f"i18n.rs: unused: {row}")

if problems:
    print("\n".join(sorted(problems)))
    sys.exit(f"{len(problems)} problem(s) in the translations")
print(f"Translations complete: {len(used)} interface texts, {len(rows)} core texts, {len(LANGUAGES) + 1} languages")
