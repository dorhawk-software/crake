#!/usr/bin/env python3
"""check-cutoff's judging half: text cut short with "…" in the screens a UI
test photographed, in one language (ui/behaviour.md, "Every shipped
language is audited for cut-off text").

    cutoff-audit.py [--allow FILE] [--lines FILE] PICTURES LANGUAGE CATALOG...
    cutoff-audit.py --languages CATALOG...

PICTURES is a folder: what `xcrun xcresulttool export attachments` wrote
(its manifest.json names each picture by its screen), or PNGs named by
their screen. Each picture is read with ocr-lines.swift, beside this file;
--lines FILE gives its output ("file<TAB>text" lines) instead, for tests.

A line that ENDS in "…" or "..." is a finding, unless one of the app's own
strings in LANGUAGE ends that way too: whole ("Do data…"), with its start
covered ("DATA…"), or with a value in its format ("Until %@…"). A capital
or a space more doesn't matter: buttons often print in capitals. An
ellipsis mid-line isn't a cut: text recognition read Czech's opening
quote „ as "…". A bare "…" is an icon, not text.

--allow FILE: texts iOS cuts itself, which the app can't fix (a
notification's app name), one per line as "Screen | text… | why", the
reason three words or more.

--languages prints the languages each catalog has beyond its source
language, one per line (check-ui-tests asks it).

Exit 0 clean, 1 findings, 2 when it can't do its work (no pictures, a
language no catalog has, a catalog, a picture or an --allow line it can't
read).
"""
import argparse
import json
import os
import re
import subprocess
import sys
from dataclasses import dataclass

sys.dont_write_bytecode = True
ELLIPSES = ("…", "...")
# A format specifier: %@, %lld, %1$@, %.1f.
SPEC = re.compile(r"%(?:\d+\$)?[-+ #0]*\d*(?:\.\d+)?(?:hh|h|ll|l|q|z|t|j)?[@a-zA-Z]")
OCR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "ocr-lines.swift")
FIX = ("Fix: let it wrap or fit: a shorter translation, a smaller size of the same style, or the buttons stacked "
       "(side by side in ViewThatFits, an equal-width Layout, never an HStack). Then look at the screen's picture. "
       "A text that ends in an ellipsis on purpose ends so in the String Catalog too.")


class Refused(Exception):
    """The audit can't do its work; it never says clean."""


@dataclass(frozen=True)
class Shot:
    screen: str
    file: str


@dataclass(frozen=True)
class Line:
    file: str
    text: str


@dataclass(frozen=True)
class Allowed:
    screen: str
    text: str


@dataclass(frozen=True)
class Catalog:
    source: str
    languages: frozenset
    entries: dict


def unclosed(text: str) -> str:
    """The text without its closing ellipsis."""
    text = text.rstrip()
    for mark in ELLIPSES:
        if text.endswith(mark):
            return text[: -len(mark)]
    return text


def bare(text: str) -> str:
    """The text without its closing ellipsis, in capitals, its spaces single."""
    return " ".join(unclosed(text).upper().split())


def load(path: str) -> Catalog:
    try:
        with open(path, encoding="utf-8") as f:
            data = json.load(f)
        source, entries = data["sourceLanguage"], data["strings"]
        found = {lang for entry in entries.values() for lang in entry.get("localizations", {})}
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as e:
        raise Refused(f"{path} can't be read as a String Catalog: {e}") from e
    return Catalog(source, frozenset(found | {source}), entries)


def values(node) -> list:
    """Every stringUnit value under a localization, its plural and device variations too."""
    if not isinstance(node, dict):
        return []
    found = [node["stringUnit"].get("value", "")] if isinstance(node.get("stringUnit"), dict) else []
    for key, child in node.items():
        if key != "stringUnit":
            found += values(child)
    return found


def meant(catalogs: list, language: str) -> list:
    """The app's own strings in LANGUAGE that end in an ellipsis."""
    if not any(language in c.languages for c in catalogs):
        known = sorted({lang for c in catalogs for lang in c.languages})
        raise Refused(f'no catalog has "{language}" (they have: {", ".join(known)}). Pass a language the app ships.')
    found = []
    for c in catalogs:
        for key, entry in c.entries.items():
            if entry.get("extractionState") == "stale":  # no code uses it, so no screen shows it
                continue
            texts = values(entry.get("localizations", {}).get(language, {}))
            if language == c.source:
                texts.append(key)
            found += [t for t in texts if t.rstrip().endswith(ELLIPSES)]
    return found


def excused(stem: str, own: str) -> bool:
    """The line's text before its ellipsis is the app's own string, or the end of it."""
    parts = [bare(p) for p in SPEC.split(unclosed(own))]
    if not any(ch.isalpha() for ch in "".join(parts)):
        return False
    if re.fullmatch(r"\s*.+\s*".join(re.escape(p) for p in parts), stem):
        return True
    return parts[-1].endswith(stem)


def allowed(path) -> list:
    if not path:
        return []
    found = []
    with open(path, encoding="utf-8") as f:
        for n, row in enumerate(f, 1):
            row = row.strip()
            if not row or row.startswith("#"):
                continue
            fields = [x.strip() for x in row.split("|")]
            if len(fields) != 3 or len(fields[2].split()) < 3:
                raise Refused(f'{path}:{n}: "{row}" needs its screen, its text and its reason, three words or more '
                              '("Screen | text… | why").')
            found.append(Allowed(fields[0], bare(fields[1])))
    return found


def shots(folder: str) -> list:
    manifest = os.path.join(folder, "manifest.json")
    if not os.path.isfile(manifest):
        return [Shot(name[:-4], name) for name in sorted(os.listdir(folder)) if name.lower().endswith(".png")]
    try:
        with open(manifest, encoding="utf-8") as f:
            named = [(a["suggestedHumanReadableName"], a["exportedFileName"])
                     for test in json.load(f) for a in test["attachments"]]
    except (OSError, ValueError, KeyError, TypeError) as e:
        raise Refused(f"{manifest} can't be read: {e}") from e
    # XCTest's own pictures (a failure's, an audit finding's element) aren't screens.
    return [Shot(name.rsplit("_", 2)[0], file) for name, file in named
            if name.lower().endswith(".png") and not name.startswith(("App Screenshot", "Element Screenshot"))]


def read(folder: str, pictures: list, language: str, given) -> list:
    if given:
        with open(given, encoding="utf-8") as f:
            text = f.read()
    else:
        run = subprocess.run(["swift", OCR, language, *[os.path.join(folder, s.file) for s in pictures]],
                             capture_output=True, text=True)
        if run.returncode != 0:
            raise Refused(f"text recognition failed: {run.stderr.strip() or run.returncode}")
        text = run.stdout
    return [Line(*row.split("\t", 1)) for row in text.splitlines() if "\t" in row]


def cut(line: Line, screens: dict, own: list, exempt: list) -> bool:
    stem = bare(line.text)
    if line.file not in screens or not stem or not line.text.rstrip().endswith(ELLIPSES):
        return False
    if Allowed(screens[line.file], stem) in exempt:
        return False
    return not any(excused(stem, o) for o in own)


def audit(o: argparse.Namespace) -> int:
    folder, language = o.args[0], o.args[1]
    own = meant([load(p) for p in o.args[2:]], language)
    exempt = allowed(o.allow)
    pictures = shots(folder)
    if not pictures:
        raise Refused(f"no screen pictures in {folder}: did the tests run, and keep XCTAttachment(screenshot:)?")
    screens = {s.file: s.screen for s in pictures}
    findings = [f'[{screens[x.file]}, {language}] cut off: "{x.text.strip()}"'
                for x in read(folder, pictures, language, o.lines) if cut(x, screens, own, exempt)]
    n = len(pictures)
    if not findings:
        print(f"check-cutoff: {n} screen{'' if n == 1 else 's'} in {language}: no text cut off.")
        return 0
    print(f"[cutoff] {len(findings)} finding(s) on {n} screens in {language}. Rule: Every shipped language is audited "
          "for cut-off text (.practices/docs/ui/behaviour.md).")
    for f in findings:
        print(f"  - {f}. {FIX}")
    print('  Text iOS cuts itself, which the app can\'t change (a notification\'s app name), goes in an --allow file: '
          '"Screen | text… | why".')
    return 1


def main() -> int:
    p = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    p.add_argument("--languages", action="store_true")
    p.add_argument("--lines")
    p.add_argument("--allow")
    p.add_argument("args", nargs="+")
    o = p.parse_args()
    try:
        if o.languages:
            for c in map(load, o.args):
                for lang in sorted(c.languages - {c.source}):
                    print(lang)
            return 0
        if len(o.args) < 3:
            raise Refused("usage: cutoff-audit.py [--allow FILE] [--lines FILE] PICTURES LANGUAGE CATALOG...")
        return audit(o)
    except (Refused, OSError) as e:
        print(f"check-cutoff: {e}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
