"""check-unsafe's reading (common/typed-code.md, "An escape stays where it is listed"): every way code steps
past what its compiler checks, in each language the kit reads, allowed only in a folder UNSAFE_ALLOWED names,
on a line marked with its reason, or held by the ratchet.

  unsafe-audit.py --files LIST --allowed "DIR ..." --baseline FILE [--write-baseline]

- Rust: `unsafe`, tests and build scripts too (Rust's own rule: memory safety in one crate). The folders only:
  a marker doesn't excuse it.
- Swift: a force unwrap (`x!`, an implicitly unwrapped `Foo!`), `try!`, `as!`; unsafe memory (`Unsafe…Pointer`,
  `withUnsafe…`, `unsafeBitCast`, `unsafeDowncast`, `unowned(unsafe)`, `nonisolated(unsafe)`,
  `@unchecked Sendable`).
- Kotlin: `!!`.
- JavaScript and TypeScript: `as unknown as`, `@ts-ignore`, `@ts-nocheck`, `@ts-expect-error`. (`any` is
  check-types': an untyped value, in every language.)
Test code is left out but for Rust: a crash in a test is a failing test. Comments and strings are blanked first
(code_scan.strip), so `x!` in a string or `unsafe` in a comment is never read; the `@ts-` directives are read in
the comments, where they live.

A marker on the line or the one above, with three words or more:
  let url = URL(string: "https://getshrike.app")!  // practices-allow unsafe: a literal that always parses
The ratchet (UNSAFE_BASELINE) holds each file's count per kind, "path<tab>kind<tab>count": a count may only
fall, and its line goes when it reaches none (check-unsafe --write-baseline writes it from today's code).
"""
import os
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import code_scan  # noqa: E402

RULE = "An escape stays where it is listed"
DOC = "common/typed-code.md"
TEST = re.compile(r'(^|/)(\w*[tT]ests?|__tests__|benches|e2e)/|(Test|Tests|Spec)\.\w+$|\.(test|spec|stories)\.[mc]?[jt]sx?$')
MARK = re.compile(r'practices-allow unsafe:\s*(.*?)\s*(\*/|-->|$)')

# kind -> (the pattern on code with comments and strings blanked, how to fix it)
SWIFT = {
    'try!': (re.compile(r'\btry!'), "do/catch, or try? with what happens on failure"),
    'as!': (re.compile(r'\bas!'), "as? with a guard"),
    'force unwrap': (re.compile(r'(?<=[\w)\]>])(?<!\btry)(?<!\bas)!(?!=)'),
                     "guard let or if let, or ?? with a default; an implicitly unwrapped Foo!: an optional, or a value set in init"),
    'unsafe memory': (re.compile(r'\bUnsafe(?:Mutable)?(?:Raw)?(?:Buffer)?Pointer\b|\bwithUnsafe\w*|\bunsafe(?:BitCast|Downcast)\b'
                                 r'|\b(?:unowned|nonisolated)\(unsafe\)|@unchecked\s+Sendable\b'),
                      "behind a safe function in a folder UNSAFE_ALLOWED names"),
}
KOTLIN = {'!!': (re.compile(r'(?<=[\w)\]])!!'), "?.let, ?: with a default, or requireNotNull(x) { \"why\" }")}
JS = {
    'as unknown as': (re.compile(r'\bas\s+unknown\s+as\b'), "a type guard, or a parser where the value comes in"),
}
DIRECTIVE = re.compile(r'(?://|/\*)\s*@ts-(ignore|nocheck|expect-error)\b')
RUST = ('unsafe', re.compile(r'\bunsafe\b'), "behind a safe function in a folder UNSAFE_ALLOWED names")


def lang_of(path):
    return code_scan.LANG.get(os.path.splitext(path)[1])


def hits(path, src):
    """(line, kind, fix) for every escape in one file."""
    lang = lang_of(path)
    if lang is None or (lang != 'rust' and TEST.search(path)):
        return
    code = code_scan.strip(src, lang, interp=True) if lang in ('swift', 'rust', 'kotlin', 'js', 'ts') else src
    rules = {'swift': SWIFT, 'kotlin': KOTLIN, 'js': JS, 'ts': JS}.get(lang, {})
    if lang == 'rust':
        rules = {RUST[0]: RUST[1:]}
    lines = code.split('\n')
    for n, line in enumerate(lines, 1):
        taken = set()
        for kind, (pattern, fix) in rules.items():
            for m in pattern.finditer(line):
                if m.start() in taken:
                    continue
                taken.add(m.start())
                yield n, kind, fix
    if lang in ('js', 'ts'):
        for n, line in enumerate(src.split('\n'), 1):
            for m in DIRECTIVE.finditer(line):
                yield n, '@ts-' + m.group(1), "fix the type error it hides; a library's wrong types: mark it with the library and its issue"


def marked(src_lines, n):
    """The marker's reason on line n, or on the line above when that line is only the comment; or None."""
    m = MARK.search(src_lines[n - 1])
    if m:
        return m.group(1)
    if n >= 2 and re.match(r'\s*(//|/\*|\*|#)', src_lines[n - 2]):
        m = MARK.search(src_lines[n - 2])
        if m:
            return m.group(1)
    return None


def inside(path, allowed):
    return any(path == d or path.startswith(d.rstrip('/') + '/') for d in allowed)


def scan(files, allowed):
    """{(path, kind): [(line, fix), ...]} of what isn't allowed, and the markers without a reason."""
    found, bad_marks = {}, []
    for path in files:
        if inside(path, allowed):
            continue
        try:
            src = open(path, encoding='utf-8').read()
        except (OSError, UnicodeDecodeError) as e:
            raise RuntimeError(f"{path}: {e}") from e
        src_lines = src.split('\n')
        for n, kind, fix in hits(path, src):
            reason = None if kind == 'unsafe' else marked(src_lines, n)
            if reason is not None:
                if len(reason.split()) < 3:
                    bad_marks.append(f"{path}:{n} the marker for {kind} has no reason: say why it can't fail, in three words or more.")
                continue
            found.setdefault((path, kind), []).append((n, fix))
    return found, bad_marks


def held(path):
    out = {}
    if not os.path.isfile(path):
        return out
    for line in open(path, encoding='utf-8').read().split('\n'):
        if not line or line.startswith('#'):
            continue
        p, kind, count = line.split('\t')
        out[(p, kind)] = int(count)
    return out


def write(path, found):
    with open(path, 'w', encoding='utf-8') as out:
        out.write("# Escapes there were when the check came in (common/typed-code.md): \"path<tab>kind<tab>count\".\n"
                  "# A count may only fall; lower it when it does, and remove the line at none.\n"
                  "# Written by check-unsafe --write-baseline; when it is empty, delete the file.\n")
        for (p, kind), places in sorted(found.items()):
            out.write(f"{p}\t{kind}\t{len(places)}\n")
    print(f"check-unsafe: wrote {path}, {sum(len(v) for v in found.values())} escapes in {len(found)} lines.")
    return 0


def compare(found, known, baseline):
    """The findings, in file and line order."""
    lines = []
    for key in sorted(set(found) | set(known)):
        p, kind = key
        now, was = len(found.get(key, [])), known.get(key, 0)
        if now > was:
            more = f" (the ratchet holds {was} here, now {now})" if was else ""
            for n, fix in found[key]:
                lines.append((p, n, f"{p}:{n} {kind}{more}. Fix: {fix}."))
        elif now < was:
            lines.append((p, 0, f"{p}: {kind} {was} → {now}: lower its count in {baseline}" + (" (remove the line)." if not now else ".")))
    return [text for _, _, text in sorted(lines)]


def main(argv):
    opts, flags = {}, set()
    it = iter(argv)
    for a in it:
        if a == '--write-baseline':
            flags.add(a)
        else:
            opts[a] = next(it)
    files = [f for f in open(opts['--files'], encoding='utf-8').read().split('\n') if f]
    allowed = opts.get('--allowed', '').split()
    try:
        found, bad_marks = scan(files, allowed)
    except RuntimeError as e:
        print(f"check-unsafe could not read {e}, so it can't say the code stays in its checks.")
        return 2
    if '--write-baseline' in flags:
        return write(opts['--baseline'], found)
    lines = compare(found, held(opts['--baseline']), opts['--baseline']) + bad_marks
    if lines:
        where = f"outside {' '.join(allowed)}" if allowed else "where this project allows none (UNSAFE_ALLOWED)"
        print(f"[unsafe] {len(lines)} finding{'s' if len(lines) > 1 else ''}, {where}. Rule: {RULE} ({DOC}).")
        print("  Why: what the compiler can't check is where a crash or a memory bug comes from; kept in one listed place, a review of it is a review of that place.")
        print("  A deliberate one, not Rust's unsafe: practices-allow unsafe: <why it can't fail>, on its line or the one above.")
        for line in lines:
            print(f"  - {line}")
    print(f"\ncheck-unsafe: {len(files)} files: {len(lines) or 'no'} finding{'' if len(lines) == 1 else 's'}.")
    return 1 if lines else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
