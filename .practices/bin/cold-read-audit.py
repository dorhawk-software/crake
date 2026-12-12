#!/usr/bin/env python3
"""check-cold-read's reading half (ui/visual-craft.md, "A screen says what it is about"): every
screen of the app has the record of a cold read, a reader who saw only that screen's text (or its
picture), and the record still matches the screen and says it was clear.

    cold-read-audit.py --shots DIR --records DIR [FILE...]

DIR of shots: the screens, at any depth, a folder per language (en/, cs/, es-MX/): each screen's
text (.txt, from screen-text) or, with no text, its screenshot (PNG or JPEG).
DIR of records: one Markdown file per screen, at the same path with .md for its ending
(shots/cs/goals.txt is records/cs/goals.md). A record holds these lines:

    - Hash: <the first 16 hex digits of the screen's SHA-256 (its text's, or its picture's)>
    - Date: <YYYY-MM-DD>
    - Reader: <who read it: a fresh call of the claude CLI (its model) or a person, with only the screen>
    - Answer: <the reader's one line: what the screen is for, and what it asks of them>
    - Pointers: <each word that points, and what it points at; "none">
    - Guesses: <optional: what the reader had to guess>
    - Verdict: clear | unclear: <what was missing>

FILE names screens or records to check (the hooks pass what changed); none: all of them.
A finding: a screen with no record, a record missing a line, a record whose hash isn't the
screen's (it changed), a verdict of unclear, a record whose screen is gone.

Exit 0 clean, 1 findings, 2 nothing to read (the folder is missing or holds no screen).
Why: on 8 Dec 2026 a tester read an iPhone app's onboarding and found two screens whose meaning
wasn't on the screen. The rule asked for review, and no review caught either.
"""
import hashlib
import os
import re
import sys

sys.dont_write_bytecode = True

PICTURES = (".png", ".jpg", ".jpeg")
TEXTS = (".txt",)  # a screen's text, written by screen-text: read in its picture's place
FIELDS = ("Hash", "Date", "Reader", "Answer", "Pointers", "Verdict")
LINE = re.compile(r"^\s*[-*]?\s*\**\s*(" + "|".join(FIELDS) + r")\s*\**\s*:\s*\**\s*(.*?)\s*$", re.I)
LOCALE = re.compile(r"^[a-z]{2,3}(?:[-_][A-Za-z]{2,4})?$")
BRIEF = ".practices/docs/ui/visual-craft.md (\"A screen says what it is about\", the brief)"


def digest(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()[:16]


def screens(shots):
    """Each screen once: its text when it has one (the reader reads the text first), else its picture."""
    found = {}
    for path in walk(shots, TEXTS + PICTURES):
        stem = os.path.splitext(path)[0]
        if stem not in found or path.endswith(TEXTS):
            found[stem] = path
    return sorted(found.values())


def walk(top, endings):
    out = []
    for root, _, names in os.walk(top):
        out += [os.path.join(root, n) for n in names if n.lower().endswith(endings)]
    return sorted(out)


def read(record):
    """{field: value} from a record; Pointers may be a list of indented lines below its own."""
    got, last = {}, None
    for line in open(record, encoding="utf-8").read().split("\n"):
        m = LINE.match(line)
        if m:
            last = m.group(1).capitalize()
            got[last] = m.group(2).strip()
        elif last == "Pointers" and re.match(r"^\s{2,}[-*]\s+\S", line):
            got[last] = (got[last] + "; " + line.strip()[2:].strip()).strip("; ")
        elif line.strip():
            last = None
    return got


def lacks(got):
    """What a record is missing or holds in the wrong form, each said as a fix."""
    out = [f"no {f} line" for f in FIELDS if not got.get(f)]
    if got.get("Hash") and not re.fullmatch(r"[0-9a-f]{16,64}", got["Hash"].lower()):
        out.append(f"Hash \"{got['Hash']}\" isn't the picture's 16 hex digits")
    if got.get("Date") and not re.fullmatch(r"\d{4}-\d{2}-\d{2}", got["Date"]):
        out.append(f"Date \"{got['Date']}\" isn't YYYY-MM-DD")
    if got.get("Answer") and len(got["Answer"].split()) < 4:
        out.append(f"Answer \"{got['Answer']}\" isn't the reader's sentence (four words or more)")
    verdict = got.get("Verdict", "")
    if verdict and not re.fullmatch(r"clear\.?|unclear\s*:\s*\S.*", verdict, re.I):
        out.append(f"Verdict \"{verdict}\" is neither \"clear\" nor \"unclear: <what was missing>\"")
    return out


def check(shot, record, shots):
    """Findings for one screen and its record."""
    now = digest(shot)
    fresh = (f"run `.practices/bin/cold-read` {shot} (a fresh reader, given only the {'screen' + chr(39) + 's text' if shot.endswith(TEXTS) else 'image'} "
             f"and the brief in {BRIEF}, writes {record}), or have a person who hasn't seen the app read it and write the record")
    if not os.path.exists(record):
        return [f"{shot}: no cold read. Fix: {fresh}, its hash {now}."]
    got = read(record)
    wrong = lacks(got)
    if wrong:
        return [f"{record}: {'; '.join(wrong)}. Fix: write the record as the brief's template shows; "
                f"a line the reader never gave (the answer, the pointers, the verdict) takes a new read: {fresh}, its hash {now}."]
    if not now.startswith(got["Hash"].lower()[:16]):
        return [f"{shot}: changed since its cold read by {got['Reader']} on {got['Date']} (read as {got['Hash'][:16]}, now {now}). "
                f"Fix: {fresh} again: a new answer, pointers, verdict and hash {now}."]
    if got["Verdict"].lower().startswith("unclear"):
        why = got["Verdict"].split(":", 1)[1].strip()
        return [f"{record}: the reader found {shot} unclear: {why}. Fix: change the screen so its own words say what it is "
                f"about (the rule's Apply), capture it again, and have a new fresh reader read it. The verdict is the reader's: "
                f"never edited to clear."]
    return []


def main(argv):
    shots = records = None
    while argv[:1] in (["--shots"], ["--records"]):
        if argv[0] == "--shots":
            shots = argv[1].rstrip("/")
        else:
            records = argv[1].rstrip("/")
        argv = argv[2:]
    if not shots or not records:
        print("cold-read-audit.py: --shots DIR --records DIR [FILE...]", file=sys.stderr)
        return 2
    pictures = screens(shots) if os.path.isdir(shots) else []
    if not pictures:
        print(f"check-cold-read: COLD_READ_SHOTS is {shots}, and {'it holds no screen' if os.path.isdir(shots) else 'no such folder'} "
              f"(a screen's text from screen-text, or a PNG or JPEG), so no cold read can be checked. Fix: run what writes the screens "
              f"there (the UI suite, then screen-text; or the store captures), and keep them in git so every clone and CI read the same screens.")
        return 2
    record_of = {p: os.path.join(records, os.path.splitext(os.path.relpath(p, shots))[0] + ".md") for p in pictures}
    shot_of = {r: p for p, r in record_of.items()}
    known = walk(records, (".md",)) if os.path.isdir(records) else []
    picked, gone = set(pictures), [r for r in known if r not in shot_of]
    if argv:
        named = {os.path.normpath(a) for a in argv}
        picked = {p for p in pictures if os.path.normpath(p) in named or os.path.normpath(record_of[p]) in named}
        gone = [r for r in gone if os.path.normpath(r) in named]
    findings = [f for p in sorted(picked) for f in check(p, record_of[p], shots)]
    findings += [f"{r}: reads a screen that isn't in {shots} any more. Fix: delete the record, or capture that screen again "
                 f"into {os.path.join(shots, os.path.relpath(os.path.splitext(r)[0], records))}.txt (or .png)." for r in gone]
    if findings:
        n = len(findings)
        print(f"\n[cold-read] {n} finding{'s' if n > 1 else ''}. Rule: A screen says what it is about (.practices/docs/ui/visual-craft.md).")
        print("  Every screen has the record of a reader who saw only that screen, its verdict clear, its hash the screen's.")
        for f in findings:
            print(f"  - {f}")
    langs = {}
    for p in picked:
        lang = next((part for part in os.path.relpath(p, shots).split(os.sep)[:-1] if LOCALE.match(part)), None)
        langs[lang or "no language folder"] = langs.get(lang or "no language folder", 0) + 1
    per = ", ".join(f"{k} {v}" for k, v in sorted(langs.items()))
    print(f"\ncheck-cold-read: {len(picked)} screen{'s' if len(picked) != 1 else ''} ({per}): {len(findings) or 'no'} finding{'s' if len(findings) != 1 else ''}.")
    return 1 if findings else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
