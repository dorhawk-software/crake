"""check-simple's reading half (common/simple-code.md): each function's complexity, nesting, length and
parameters against their ceilings; a body wrapped in one `if` where an early return belongs; a parameter taken
whole and read for one member. Python 3, standard library only; the functions come from code_scan.py.

  simple-audit.py --files LIST --baseline FILE [--whole] [--write-baseline]
  limits from the environment: SIMPLE_CCN, SIMPLE_NESTING, SIMPLE_LINES, SIMPLE_PARAMS
"""
import os
import re
import sys

sys.dont_write_bytecode = True   # nothing left beside the kit's scripts in a project
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import code_scan  # noqa: E402

RULE = "Keep it simple: KISS first, SOLID so it never turns to spaghetti"
DOC = "common/simple-code.md"
MARK = re.compile(r'practices-allow simple:\s*(.*?)\s*(\*/|-->|$)')


def limits():
    get = lambda k, d: int(os.environ.get(k) or d)  # noqa: E731
    return {'ccn': get('SIMPLE_CCN', 10), 'nesting': get('SIMPLE_NESTING', 3),
            'lines': get('SIMPLE_LINES', 60), 'params': get('SIMPLE_PARAMS', 4)}


def marked(raw_lines, line):
    """The function's marker: on its header's line or one of the three above (its annotations, its doc)."""
    for ln in range(max(1, line - 3), line + 1):
        m = MARK.search(raw_lines[ln - 1]) if ln - 1 < len(raw_lines) else None
        if m:
            return m.group(1), ln
    return None, None


def audit_file(path, text, lim):
    lang = code_scan.LANG.get(os.path.splitext(path)[1])
    if not lang:
        return [], []
    raw = text.split('\n')
    found, marks = [], []
    for f in code_scan.functions(text, lang):
        reason, at = marked(raw, f.line)
        if reason is not None:
            if len(reason.split()) < 3:
                marks.append(f"{path}:{at} marks an exception without its reason (\"practices-allow simple: {reason}\"): say why in three words or more.")
            continue
        where = f"{path}:{f.line} {f.name}"
        if f.ccn > lim['ccn']:
            found.append(f"{where} has complexity {f.ccn}, over {lim['ccn']}: each if, loop, case, catch, && and || adds one. "
                         "Return early, give a branch its own well-named function, or drop a case the contract rules out.")
        if f.nesting > lim['nesting']:
            found.append(f"{where} nests {f.nesting} blocks deep, over {lim['nesting']}: return early (invert the condition) "
                         "or move the inner loop into a function of its own.")
        if f.lines > lim['lines']:
            found.append(f"{where} is {f.lines} lines of code, over {lim['lines']}: split it by what each part does.")
        if len(f.params) > lim['params']:
            found.append(f"{where} takes {len(f.params)} parameters, over {lim['params']}: pass the one value they describe, "
                         "or split the function.")
        for param, member in f.one_field:
            found.append(f"{where} takes `{param}` whole and reads only `{member}` from it: take that value instead "
                         "(interface segregation), and a null check the caller now owns goes away.")
        if f.wrapped == 'wraps':
            found.append(f"{where} wraps its body in one `if`: return early when the condition fails, and keep the work unindented.")
        elif f.wrapped == 'else-returns':
            found.append(f"{where} ends in `if … else return`: return first (invert the condition), then do the work unindented.")
    return found, marks


def main(argv):
    opts = {'--files': '', '--baseline': ''}
    flags = set()
    while argv:
        a = argv.pop(0)
        if a in opts:
            opts[a] = argv.pop(0) if argv else ''
        elif a in ('--whole', '--write-baseline'):
            flags.add(a)
        else:
            print(f"simple-audit.py: unknown argument {a}", file=sys.stderr)
            return 2
    files = [x for x in open(opts['--files'], encoding='utf-8').read().split('\n') if x] if opts['--files'] else []
    lim = limits()
    found, marks, broken, read = {}, [], [], 0
    for path in files:
        if not code_scan.LANG.get(os.path.splitext(path)[1]):
            continue
        try:
            text = open(path, encoding='utf-8').read()
        except (OSError, UnicodeDecodeError) as e:
            broken.append(f"{path}: {e}")
            continue
        read += 1
        f, m = audit_file(path, text, lim)
        if f:
            found[path] = f
        marks += m

    baseline = opts['--baseline']
    if '--write-baseline' in flags:
        with open(baseline, 'w', encoding='utf-8') as out:
            out.write("# Functions not simple yet, per file (common/simple-code.md): \"path count\".\n"
                      "# check-simple fails when a count rises, and when it falls until it is lowered here.\n"
                      "# Written by check-simple --write-baseline; at zero, delete the file.\n")
            for k in sorted(found):
                out.write(f"{k} {len(found[k])}\n")
        print(f"check-simple: wrote {baseline}, {sum(map(len, found.values()))} findings in {len(found)} files.")
        return 0

    allowed = {}
    if baseline and os.path.isfile(baseline):
        for line in open(baseline, encoding='utf-8'):
            parts = line.split()
            if len(parts) >= 2 and not parts[0].startswith('#') and parts[-1].isdigit():
                allowed[' '.join(parts[:-1])] = int(parts[-1])
    findings, ratchet = [], []
    for path in sorted(set(found) | set(allowed)):
        have, may = len(found.get(path, [])), allowed.get(path)
        if may is None:
            findings += found[path]
        elif have > may:
            ratchet.append(f"{path}: {have} findings, more than the {may} {baseline} allows: fix the new ones (below).")
            findings += found[path]
        elif have < may and (path in found or '--whole' in flags or path in files):
            ratchet.append(f"{path}: down to {have}: lower its number in {baseline} to {have}" + (", or remove its line." if have == 0 else "."))
    findings += marks
    if broken:
        print("check-simple could not read these, so it can't say they are simple (leave a file out with SIMPLE_EXCLUDE):")
        for b in broken:
            print(f"  - {b}")
    total = len(findings) + len(ratchet)
    if total:
        print(f"\n[simple] {total} finding{'s' if total > 1 else ''}. Rule: {RULE} ({DOC}).")
        print(f"  Ceilings per function: complexity {lim['ccn']}, nesting {lim['nesting']}, {lim['lines']} lines of code, {lim['params']} parameters; "
              "early returns; a parameter is what the function reads, not the object holding it.")
        print("  A deliberate exception: mark the function's line or one of the three above, practices-allow simple: <the reason>.")
        for line in ratchet + findings:
            print(f"  - {line}")
    print(f"\ncheck-simple: {read} code files: {total or 'no'} finding{'s' if total != 1 else ''}.")
    return 2 if broken else 1 if total else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
