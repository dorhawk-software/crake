"""check-scratch's reading half (common/scratch.md): what a script writes and leaves. Python 3, standard library only.

  scratch-audit.py LIST     LIST: the scripts' paths, one a line
"""
import re
import sys

sys.dont_write_bytecode = True
RULE = "What a check writes goes to the scratch place, and is removed"
DOC = "common/scratch.md"
MARK = re.compile(r'practices-allow scratch:\s*(.*?)\s*(\*/|-->|$)')
MADE = re.compile(r'\bmktemp\s+(?:-\w*d|--directory)|\bmkdtemp(?:Sync)?\s*\(')
REMOVED = re.compile(r'\brm\s+-\w*r|\brmSync\s*\(|\brm\s*\(|\brmtree\b|\bTemporaryDirectory\b|scratch["\']?\s+--done')
TEMP = re.compile(r'TMPDIR|\btmpdir\s*\(|\bgettempdir\s*\(|["\'\s=]/tmp\b|\bmktemp\b')
BIG = re.compile(r'-resultBundlePath|--user-data-dir|\.xcresult|-derivedDataPath')
HEADLESS = re.compile(r'--headless\b')
STARTED = re.compile(r'["\'\s(]--headless(?:=\w+)?["\'\s,)]')
FLAG = '--disable-component-update'


def code_lines(text):
    for n, line in enumerate(text.split('\n'), 1):
        if not re.match(r'\s*(?:#|//|\*|/\*)', line):
            yield n, line


def audit(path, text):
    raw = text.split('\n')
    out = []
    removes = bool(REMOVED.search(text))
    lines = list(code_lines(text))
    for n, line in lines:
        if MADE.search(line) and not removes:
            out.append((n, "a temp folder is made and never removed: take it from .practices/bin/scratch NAME, and end a run that passed with "
                           "scratch --done (or remove it in a trap)."))
        elif BIG.search(line) and TEMP.search(line):
            out.append((n, "a big output goes to the temp folder, on the internal disk: put it in a folder from .practices/bin/scratch NAME."))
    for n, line in lines:
        near = '\n'.join(raw[max(0, n - 4):n + 4])
        if STARTED.search(line) and FLAG not in near and not re.search(r'\bQUIET\b', near) and not re.search(r'grep|match\(|RegExp|re\.', line):
            out.append((n, "a headless Chrome with a fresh profile downloads about 42 MB of models and clones the app at each start: pass the "
                           "flags of .practices/bin/chrome-quiet.mjs (QUIET), or copy them (%s …)." % FLAG))
    kept = []
    for n, what in out:
        reason = None
        for ln in (n, n - 1):
            m = MARK.search(raw[ln - 1]) if 0 < ln <= len(raw) else None
            if m:
                reason = m.group(1)
                break
        if reason is None:
            kept.append((n, what))
        elif len(reason.split()) < 3:
            kept.append((ln, 'marks an exception without its reason ("practices-allow scratch: %s"): say why in three words or more.' % reason))
    return kept


def main(argv):
    found, broken, read = [], [], 0
    for path in open(argv[0], encoding='utf-8').read().split('\n'):
        if not path:
            continue
        try:
            text = open(path, encoding='utf-8').read()
        except FileNotFoundError:
            continue
        except (OSError, UnicodeDecodeError) as e:
            broken.append(f"{path}: {e}")
            continue
        read += 1
        found += [(path, n, what) for n, what in audit(path, text)]
    if broken:
        print("check-scratch could not read these, so it can't say what they write:")
        for b in broken:
            print(f"  - {b}")
    if found:
        print(f"\n[scratch] {len(found)} finding{'s' if len(found) > 1 else ''}. Rule: {RULE} ({DOC}).")
        for path, n, what in found:
            print(f"  - {path}:{n} {what}")
    print(f"\ncheck-scratch: {read} scripts: {len(found) or 'no'} finding{'s' if len(found) != 1 else ''}.")
    return 2 if broken else 1 if found else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
