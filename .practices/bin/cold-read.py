#!/usr/bin/env python3
"""cold-read's reading half (ui/visual-craft.md, "A screen says what it is about"): has every screen
under COLD_READ_SHOTS that has no current record read cold, and writes the record check-cold-read
reads.

    cold-read.py --shots DIR --records DIR --pictures DIR --model M --claude BIN [--jobs N] [--dry-run] [FILE...]

A screen is its text (NAME.txt, written by screen-text) or, with no text, its picture (NAME.png or
.jpg). Each is read by one call of the claude CLI with nothing of the project in it: --safe-mode (no
CLAUDE.md, skills, hooks or MCP servers), no tools, an empty folder, no saved session, the brief as
the whole system prompt and the screen as the whole message. A text the reader finds unclear, or one
with an image that has no label, is read again from its picture (PICTURES/NAME.png), when there is
one: a picture can say what its text doesn't. The record is then the picture's read, with the
text's doubt at the head of its Guesses.

FILE names screens or records to read (again, even when current); none: every screen with no
record or a changed one. --dry-run lists them and reads nothing. Exit 0 when every read wrote its
record, 1 when a read failed (the reader's answer wasn't in the brief's form, or the call failed),
2 when there is nothing to read from.

Why: on 8 Dec 2026 the owner asked for the cold reads to be cheap: "i feel like screenshotting
everything will take a million years and consume a billion of tokens". An agent per screen costs
about 20,000 tokens before it reads anything; this call costs about 750 for a text, 4,700 for a
picture (measured on 8 Dec 2026, sonnet).
"""
import base64
import datetime
import hashlib
import json
import os
import re
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
audit = __import__("cold-read-audit")  # noqa: E402

# The briefs, word for word as ui/visual-craft.md gives them (tests/run checks that they agree).
BRIEF_PICTURE = """You see one screenshot of an app's screen, and nothing else: no code, no other screens, no explanation.
Read it in its own language; don't translate it first.
In one line: what is this screen for, and what does it ask of you?
List every word that points ("it", "them", "one of them", "this", "here") and what it points at on this screen; write "nothing" when you can't find it.
Name anything you had to guess: a word, a number or a control whose meaning isn't on the screen.
Verdict: "clear" if you'd know what the screen is for and what to do, else "unclear: <what is missing>"."""
BRIEF_TEXT = """You see the text of one app screen, and nothing else: no code, no other screens, no explanation.
Each line is one thing on the screen, top to bottom: its kind (text, button, image, switch, field, tab) and its words.
Read it in its own language; don't translate it first.
In one line: what is this screen for, and what does it ask of you?
List every word that points ("it", "them", "one of them", "this", "here") and what it points at on this screen; write "nothing" when you can't find it.
Name anything you had to guess: a word, a number or a control whose meaning isn't on the screen.
Verdict: "clear" if you'd know what the screen is for and what to do, else "unclear: <what is missing>"."""
FORM = """Write your reply in English, as exactly these four lines and nothing else:
Answer: <your one line>
Pointers: <each word that points and what it points at, separated by "; ", or "none">
Guesses: <what you had to guess, separated by "; ", or "none">
Verdict: clear | unclear: <what is missing>"""
TEXTS = audit.TEXTS
TIMEOUT = 300  # a call measured at 2 to 4 s; the CLI's start and a slow network, well inside it
NO_LABEL = "image: (no label)"


def picture_for(subject, shots, pictures):
    stem = os.path.splitext(os.path.relpath(subject, shots))[0]
    for ending in audit.PICTURES:
        path = os.path.join(pictures, stem + ending)
        if os.path.exists(path):
            return path
    return None


def run_cli(argv, given):
    """One call of the claude CLI from an empty folder; its output, or raises with what went wrong."""
    with tempfile.TemporaryDirectory() as empty:
        return subprocess.run(argv, input=given, capture_output=True, text=True, cwd=empty, timeout=TIMEOUT)


def isolated(claude, model, brief):
    """The flags every read carries: nothing of the project, no tools, no saved session, the brief alone."""
    return [claude, "-p", "--safe-mode", "--tools", "", "--no-session-persistence", "--strict-mcp-config",
            "--model", model, "--system-prompt", brief + "\n\n" + FORM]


def result(event, run):
    if event.get("is_error") or run.returncode:
        raise RuntimeError(f"the claude CLI said: {str(event.get('result', ''))[:300]}")
    return event.get("result", "")


def call_text(claude, model, words):
    """A text read: the words on stdin, one JSON result back (its usage is what bench meters)."""
    run = run_cli(isolated(claude, model, BRIEF_TEXT) + ["--output-format", "json"], words)
    try:
        return result(json.loads(run.stdout), run)
    except ValueError:
        raise RuntimeError(f"the claude CLI gave no result (exit {run.returncode}): {(run.stderr or run.stdout).strip()[:300]}")


def call_picture(claude, model, content):
    """A picture read: an image goes in only as a stream-json message, and that input takes stream-json out."""
    message = json.dumps({"type": "user", "message": {"role": "user", "content": content}}) + "\n"
    # practices-allow cost: an image reaches the CLI only as stream-json input, which takes stream-json output; the result event carries the usage
    run = run_cli(isolated(claude, model, BRIEF_PICTURE) + ["--input-format", "stream-json", "--output-format", "stream-json", "--verbose"], message)
    for line in reversed(run.stdout.strip().split("\n")):
        try:
            event = json.loads(line)
        except ValueError:
            continue
        if event.get("type") == "result":
            return result(event, run)
    raise RuntimeError(f"the claude CLI gave no result (exit {run.returncode}): {(run.stderr or run.stdout).strip()[:300]}")


def reply(text):
    """{Answer, Pointers, Guesses, Verdict} from the reader's lines, or raises."""
    got = {}
    for line in text.split("\n"):
        m = re.match(r"^\s*\**\s*(Answer|Pointers|Guesses|Verdict)\s*\**\s*:\s*\**\s*(.*?)\s*$", line, re.I)
        if m:
            got[m.group(1).capitalize()] = m.group(2)
    wrong = [w for w in audit.lacks({"Hash": "0" * 16, "Date": "2000-01-01", "Reader": "-", **got})]
    if wrong:
        raise RuntimeError(f"the reader's reply isn't in the brief's form ({'; '.join(wrong)}): {text.strip()[:300]}")
    return got


def read_text(path, claude, model):
    with open(path, encoding="utf-8") as f:
        words = f.read()
    return reply(call_text(claude, model, words)), words


def read_picture(path, claude, model):
    kind = "image/png" if path.lower().endswith(".png") else "image/jpeg"
    with open(path, "rb") as f:
        data = base64.b64encode(f.read()).decode()
    return reply(call_picture(claude, model, [{"type": "image", "source": {"type": "base64", "media_type": kind, "data": data}},
                                              {"type": "text", "text": "The screenshot."}]))


def record(subject, shots, records, pictures, claude, model):
    """Reads one screen and writes its record; returns a line for the person."""
    out = os.path.join(records, os.path.splitext(os.path.relpath(subject, shots))[0] + ".md")
    if subject.endswith(TEXTS):
        got, words = read_text(subject, claude, model)
        reader = f"the claude CLI ({model}), given only the screen's text and the brief"
        doubt = got["Verdict"].lower().startswith("unclear") or NO_LABEL in words
        picture = picture_for(subject, shots, pictures) if doubt else None
        if picture:
            text_verdict = got["Verdict"]
            got = read_picture(picture, claude, model)
            reader = f"the claude CLI ({model}), given only the screen's text and the brief, then only its picture"
            if text_verdict.lower().startswith("unclear"):
                guesses = got.get("Guesses", "none")
                got["Guesses"] = f"from the text alone, {text_verdict}" + ("" if guesses.lower() == "none" else f"; {guesses}")
        elif doubt and NO_LABEL in words:
            reader += " (an image has no label, and there was no picture to read)"
    else:
        got = read_picture(subject, claude, model)
        reader = f"the claude CLI ({model}), given only the image and the brief"
    rel = os.path.relpath(subject, shots)
    os.makedirs(os.path.dirname(out) or ".", exist_ok=True)
    with open(out, "w", encoding="utf-8") as f:
        f.write(f"# Cold read: {rel}\n\n- Hash: {audit.digest(subject)}\n- Date: {datetime.date.today().isoformat()}\n"
                f"- Reader: {reader}\n- Answer: {got['Answer']}\n- Pointers: {got['Pointers']}\n"
                f"- Guesses: {got.get('Guesses') or 'none'}\n- Verdict: {got['Verdict']}\n")
    return f"{rel}: {got['Verdict']}", got["Verdict"].lower().startswith("unclear")


def due(subject, shots, records):
    out = os.path.join(records, os.path.splitext(os.path.relpath(subject, shots))[0] + ".md")
    if not os.path.exists(out):
        return True
    got = audit.read(out)
    return bool(audit.lacks(got)) or not audit.digest(subject).startswith(got["Hash"].lower()[:16])


def main(argv):
    opts = {"--jobs": "4"}
    dry = False
    while argv[:1] and argv[0].startswith("--"):
        if argv[0] == "--dry-run":
            dry, argv = True, argv[1:]
        else:
            opts[argv[0]], argv = argv[1], argv[2:]
    shots, records = opts.get("--shots", "").rstrip("/"), opts.get("--records", "").rstrip("/")
    pictures, model, claude = opts.get("--pictures") or shots, opts.get("--model", "sonnet"), opts.get("--claude", "claude")
    if not shots or not records:
        print("cold-read.py --shots DIR --records DIR [--pictures DIR] [--model M] [--claude BIN] [--jobs N] [--dry-run] [FILE...]", file=sys.stderr)
        return 2
    every = audit.screens(shots) if os.path.isdir(shots) else []
    if not every:
        print(f"cold-read: COLD_READ_SHOTS is {shots}, and it holds no screen (a .txt from screen-text, or a PNG or JPEG). "
              f"Fix: run what writes the screens there (the UI suite, then screen-text).")
        return 2
    if argv:
        named = {os.path.normpath(a) for a in argv}
        picked = [s for s in every if os.path.normpath(s) in named or os.path.normpath(
            os.path.join(records, os.path.splitext(os.path.relpath(s, shots))[0] + ".md")) in named]
    else:
        picked = [s for s in every if due(s, shots, records)]
    if dry or not picked:
        for s in picked:
            print(f"  {s}")
        print(f"cold-read: {len(picked)} of {len(every)} screens to read{'' if picked else ': every record is current'}.")
        return 0
    failed, unclear = [], 0

    def one(subject):
        try:
            return record(subject, shots, records, pictures, claude, model), None
        except (RuntimeError, OSError, subprocess.TimeoutExpired) as e:
            return None, f"{subject}: {e}"

    with ThreadPoolExecutor(max_workers=max(1, int(opts["--jobs"]))) as pool:
        for done, err in pool.map(one, picked):
            if err:
                failed.append(err)
                print(f"  FAILED {err}", file=sys.stderr)
                continue
            said, was_unclear = done
            unclear += was_unclear
            print(f"  {said}")
    print(f"cold-read: {len(picked) - len(failed)} of {len(picked)} read, {unclear} unclear, {len(failed)} failed. "
          f"An unclear screen is fixed on the screen, never in its record; check-cold-read lists them.")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
