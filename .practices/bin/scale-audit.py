"""check-scale's reading half: every spacing, padding and radius is a step of the project's one scale
(ui/design-before-build.md), and a rounded shape around a padding is concentric (ui/visual-craft.md). Python 3,
standard library only; comments and strings are blanked by code_scan.py, offsets kept.

  scale-audit.py --files LIST --all LIST --scale FILE --baseline FILE [--write-baseline | --held]
  --files: the files it audits; --all: the Swift files whose named values (static let cardPadding: CGFloat = 14)
  it resolves, every one, even when it audits a few; --scale: the file whose front matter declares the scale.

It reads Swift (SwiftUI) and CSS (.css, .scss). A number written where a spacing or a radius goes is a finding
when the scale lacks it; a name (Spacing.md, var(--space-md)) passes, and the name's own declaration is read.
"""
import bisect
import collections
import os
import re
import sys

sys.dont_write_bytecode = True   # nothing left beside the kit's scripts in a project
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import code_scan  # noqa: E402
import ratchet  # noqa: E402

RULES = ("Every spacing and radius is a step of the one scale (ui/design-before-build.md); "
         "a rounded shape around a padding is concentric (ui/visual-craft.md)")
WHY = ("one scale is how anyone judges one padding against another; an app whose DESIGN.md agreed radii of 4, 6 "
       "and 18 drew about 30, and a card's 28 pt corner over 14 pt of padding made its padding read uneven "
       "(a designer's review, 2 Dec 2026).")
SHOWN = int(os.environ.get('SCALE_SHOWN') or 40)   # a hook's message isn't a list of 600 lines
TOL = 1.0                                          # pt: concentric within a point
PILL = 999                                         # a radius this big is a pill, not a step
MARK = {k: re.compile(r'practices-allow ' + k + r':\s*(.*?)\s*(\*/|-->|$)') for k in ('scale', 'concentric')}
KINDS = {'spacing': ('spacing', 'space', 'spaces'), 'radius': ('rounded', 'radius', 'radii')}
NUM = r'(-?\d+(?:\.\d+)?)'
LITERAL = re.compile(r'\s*' + NUM + r'(?=\s*(?:[,)\]}\n;]|$))')
VALUE = re.compile(r'^' + NUM + r'\s*(pt|px|dp)?$')
# A finding: its file, its rule (scale or concentric), and its line's text.
Finding = collections.namedtuple('Finding', 'file rule text')

# Swift: where a spacing or a radius is written.
PADDING = re.compile(r'\.(padding|contentMargins|safeAreaPadding)\s*\(')
SPACING = re.compile(r'(?<![\w.])(spacing|horizontalSpacing|verticalSpacing)\s*:')
MIN_LENGTH = re.compile(r'(?<![\w.])Spacer\s*\(\s*minLength\s*:')
INSETS = re.compile(r'(?<![\w.])(top|leading|bottom|trailing)\s*:')
EDGE_INSETS = re.compile(r'(?<![\w.])EdgeInsets\s*\(')
RADIUS = re.compile(r'(?<![\w.])(cornerRadius|radius|topLeadingRadius|topTrailingRadius|bottomLeadingRadius|bottomTrailingRadius)\s*:')
CORNER_CALL = re.compile(r'\.cornerRadius\s*\(')
TYPED = re.compile(r'(?<![\w.])(\w+)\s*:\s*(?:CGFloat|Double|Float|Int)\s*=')
UNTYPED = re.compile(r'(?<![\w.])(?:let|var)\s+(\w+)\s*=')
DECLARED = re.compile(r'(?<![\w.])(?:let|var)\s+(\w+)\s*(?::\s*(?:CGFloat|Double|Float|Int)\s*)?=')
NOT_CORNERS = ('shadow', 'blur')
SHAPE_MODS = ('background', 'overlay', 'clipShape', 'mask')
ROUNDED = re.compile(r'^\s*(?:RoundedRectangle|\.rect)\s*\(\s*cornerRadius\s*:\s*([^,)]+)')
FIXED_FRAME = re.compile(r'(?<![\w])(width|height|minWidth|minHeight|idealWidth|idealHeight)\s*:|max(?:Width|Height)\s*:(?!\s*\.infinity)')
SIDES = ('top', 'bottom', 'leading', 'trailing')
EDGES = {'all': SIDES, 'horizontal': ('leading', 'trailing'), 'vertical': ('top', 'bottom'),
         'top': ('top',), 'bottom': ('bottom',), 'leading': ('leading',), 'trailing': ('trailing',)}

# CSS: the properties that hold a spacing or a radius, and custom properties named for one.
CSS_PROP = re.compile(r'(?<![\w-])((?:padding|margin|inset)(?:-[a-z-]+)?|gap|row-gap|column-gap|border(?:-[a-z]+)*-radius)\s*:\s*([^;{}]+)')
CSS_VAR = re.compile(r'(?<![\w-])--([\w-]+)\s*:\s*([^;{}]+)')
PX = re.compile(r'(?<![\w.-])' + NUM + r'px\b')


def fmt(v):
    return str(int(v)) if v == int(v) else str(v)


def kind_of(name):
    """What a declared name holds, by its words: a radius, a spacing, or neither."""
    low = name.lower().replace('-', '').replace('_', '')
    if any(w in low for w in ('blur', 'shadow', 'linespacing', 'letterspacing')):
        return None
    if 'radius' in low or 'corner' in low or 'rounded' in low:
        return 'radius'
    if any(w in low for w in ('padding', 'spacing', 'space', 'inset', 'gap', 'margin', 'gutter')):
        return 'spacing'
    return None


def read_scale(path):
    """{kind: [(name, value)]} from the file's front matter, and what couldn't be read."""
    scale, errors = {'spacing': [], 'radius': []}, []
    try:
        text = open(path, encoding='utf-8').read() if path else ''
    except (OSError, UnicodeDecodeError):
        text = ''
    m = re.match(r'---\n(.*?)\n---', text, re.S)
    kind, key = None, ''
    for line in (m.group(1).split('\n') if m else []):
        top = re.match(r'^([\w-]+)\s*:', line)
        if top:
            key = top.group(1)
            kind = next((k for k, keys in KINDS.items() if key in keys), None)
            continue
        step = re.match(r'^\s+([\w.-]+)\s*:\s*(.+?)\s*$', line)
        if kind and step:
            raw = step.group(2).strip('"\'')
            v = VALUE.match(raw)
            if v:
                scale[kind].append((step.group(1), float(v.group(1))))
            else:
                errors.append(f"{path}: {key}.{step.group(1)} is \"{raw}\", not one number in pt, px or dp.")
    return scale, errors


def literal_at(code, i):
    m = LITERAL.match(code, i)
    return float(m.group(1)) if m else None


def enclosing_call(code, i):
    """The name of the call whose parentheses hold offset i."""
    depth = 0
    for k in range(i - 1, -1, -1):
        c = code[k]
        if c in ')]}':
            depth += 1
        elif c in '([{':
            if depth == 0:
                m = re.search(r'(\w+)\s*$', code[:k]) if c == '(' else None
                return m.group(1) if m else ''
            depth -= 1
    return ''


def tokens(paths):
    """Every Swift name declared with one number, by its last name: name -> value, only when one value."""
    seen = {}
    for path in paths:
        if not path.endswith('.swift'):
            continue
        try:
            code = code_scan.strip(open(path, encoding='utf-8').read(), 'swift')
        except (OSError, UnicodeDecodeError):
            continue
        for m in DECLARED.finditer(code):
            v = literal_at(code, m.end())
            if v is not None:
                seen.setdefault(m.group(1), set()).add(v)
    return {k: next(iter(v)) for k, v in seen.items() if len(v) == 1}


def resolve(expr, names):
    expr = expr.strip()
    m = re.fullmatch(NUM, expr)
    if m:
        return float(m.group(1))
    m = re.fullmatch(r'(?:\w+\.)*(\w+)', expr)
    return names.get(m.group(1)) if m else None


# --- Literal values (both rules' "scale" part)

def swift_values(code):
    """(offset, kind, what, value) for each number written where a spacing or a radius goes."""
    out = []
    for m in PADDING.finditer(code):
        close = code_scan.match_close(code, m.end() - 1, '(', ')')
        args = code_scan.split_top(code[m.end():close])
        v = resolve(args[-1], {}) if args and not args[-1].startswith('EdgeInsets') else None
        if v is not None:
            out.append((m.start(), 'spacing', m.group(1), v))
    for m in EDGE_INSETS.finditer(code):
        close = code_scan.match_close(code, m.end() - 1, '(', ')')
        for a in INSETS.finditer(code, m.end(), close):
            v = literal_at(code, a.end())
            if v is not None:
                out.append((a.start(), 'spacing', 'EdgeInsets ' + a.group(1), v))
    for rx, what in ((SPACING, None), (MIN_LENGTH, 'Spacer minLength')):
        for m in rx.finditer(code):
            v = literal_at(code, m.end())
            if v is not None:
                out.append((m.start(), 'spacing', what or m.group(1), v))
    for m in RADIUS.finditer(code):
        v = literal_at(code, m.end())
        if v is not None and not (m.group(1) == 'radius' and enclosing_call(code, m.start()) in NOT_CORNERS):
            out.append((m.start(), 'radius', m.group(1), v))
    for m in CORNER_CALL.finditer(code):
        v = literal_at(code, m.end())
        if v is not None:
            out.append((m.start(), 'radius', 'cornerRadius', v))
    for rx in (TYPED, UNTYPED):
        for m in rx.finditer(code):
            v, kind = literal_at(code, m.end()), kind_of(m.group(1))
            if v is not None and kind:
                out.append((m.start(), kind, m.group(1), v))
    return out


def css_values(code):
    out = []
    for m in CSS_PROP.finditer(code):
        kind = 'radius' if m.group(1).endswith('radius') else 'spacing'
        out += [(m.start(), kind, m.group(1), float(px.group(1))) for px in PX.finditer(m.group(2))]
    for m in CSS_VAR.finditer(code):
        kind = kind_of(m.group(1))
        if kind:
            out += [(m.start(), kind, '--' + m.group(1), float(px.group(1))) for px in PX.finditer(m.group(2))]
    return out


def nearest(steps, v):
    below = [s for s in steps if s[1] < v]
    above = [s for s in steps if s[1] > v]
    near = ([max(below, key=lambda s: s[1])] if below else []) + ([min(above, key=lambda s: s[1])] if above else [])
    return ' or '.join(f"{fmt(val)} ({name})" for name, val in near)


def off_scale(kind, what, v, scale):
    v = abs(v)
    if v == 0 or (kind == 'radius' and v >= PILL):
        return None
    steps = scale[kind]
    if any(abs(v - s) < 0.01 for _, s in steps):
        return None
    if not steps:
        return f"{what} {fmt(v)}: the scale declares no {kind} steps, so nothing can be judged. Fix: declare them in the front matter's {KINDS[kind][0]}: map."
    return (f"{what} {fmt(v)} isn't a {kind} step of the scale. Fix: use {nearest(steps, v)}, by its token's name. "
            f"Not there? Ask the owner, then add the step to the scale first, and its token to the code.")


# --- Concentric corners (Swift)

def back_one(code, j):
    """The modifier that ends just before offset j: (name, args, closure, dot offset), or None at the chain's start."""
    k = j - 1
    while k >= 0 and code[k].isspace():
        k -= 1
    args = closure = None
    if k >= 0 and code[k] == '}':
        o = open_of(code, k, '{', '}')
        closure, k = code[o + 1:k], o - 1
        while k >= 0 and code[k].isspace():
            k -= 1
    if k >= 0 and code[k] == ')':
        o = open_of(code, k, '(', ')')
        args, k = code[o + 1:k], o - 1
    if args is None and closure is None:
        return None
    m = re.search(r'(\w+)\s*$', code[:k + 1])
    if not m:
        return None
    d = m.start() - 1
    while d >= 0 and code[d].isspace():
        d -= 1
    if d < 0 or code[d] != '.':
        return None
    return m.group(1), args or '', closure or '', d


def open_of(code, close, open_c, close_c):
    depth = 0
    for k in range(close, -1, -1):
        if code[k] == close_c:
            depth += 1
        elif code[k] == open_c:
            depth -= 1
            if depth == 0:
                return k
    return 0


def corner_of(name, args, closure, names):
    """A modifier's rounded corner: its radius, 'unknown' for a shape it can't size, None when it isn't one."""
    parts = code_scan.split_top(args)
    if name == 'cornerRadius':
        return resolve(parts[0], names) if parts else 'unknown'
    if name in SHAPE_MODS:
        if any(p.startswith('alignment') for p in parts):
            return None
        content = [p.split(':', 1)[1] for p in parts if p.startswith('in:')] or ([closure] if closure else parts[:1])
        for c in content:
            m = ROUNDED.match(c)
            if m:
                v = resolve(m.group(1), names)
                return v if v is not None else 'unknown'
            if re.match(r'^\s*(Circle|Capsule|Ellipse|UnevenRoundedRectangle|\.circle|\.capsule)\b', c):
                return 'unknown'
        return None
    if name in NOT_CORNERS:
        return None
    for p in parts:
        m = re.match(r'^(?:cornerRadius|radius)\s*:\s*(.+)$', p, re.S)
        if m:
            v = resolve(m.group(1), names)
            return v if v is not None else 'unknown'
    return None


def add_padding(sides, args, names):
    """Adds a .padding's lengths to the sides; False when one can't be read (the system's default, a variable)."""
    parts = code_scan.split_top(args)
    if not parts:
        return False
    v = resolve(parts[-1], names)
    if v is None:
        return False
    edges = re.findall(r'\.(\w+)', parts[0]) if len(parts) == 2 else ['all']
    for e in edges:
        for side in EDGES.get(e, ()):
            sides[side] += v
    return all(e in EDGES for e in edges)


def inside(code, dot, names):
    """What the shape modifier at dot wraps: the paddings per side and the inner corner (None: none seen), or None."""
    sides, inner, j = dict.fromkeys(SIDES, 0.0), None, dot
    while True:
        mod = back_one(code, j)
        if mod is None:
            break
        name, args, closure, j = mod
        if name == 'padding':
            if not add_padding(sides, args, names):
                return None
            continue
        if name == 'frame' and FIXED_FRAME.search(args):
            break
        corner = corner_of(name, args, closure, names)
        if corner == 'unknown':
            return None
        if corner is not None:
            inner = corner
            break
    return sides, inner


def describe(s):
    if s['top'] == s['bottom'] and s['leading'] == s['trailing']:
        return f"{fmt(s['leading'])} at the sides and {fmt(s['top'])} at the top and bottom"
    return ', '.join(f"{k} {fmt(s[k])}" for k in SIDES)


def concentric_finding(r, sides, inner, steps):
    had = [v for v in sides.values() if v > 0]
    if not had:
        return None
    vert = sides['top'] or sides['bottom']
    horiz = sides['leading'] or sides['trailing']
    if vert and horiz and max(sides.values()) - min(sides.values()) > TOL:
        return (f"padding {describe(sides)} under a {fmt(r)} corner: the corner sits nearer the content on one side, so the "
                f"padding reads uneven. Fix: one padding on all sides; if the design records why not, mark it practices-allow concentric: <why>.")
    p = min(had)
    if inner is not None:
        if abs(r - (inner + p)) <= TOL:
            return None
        return (f"corner {fmt(r)} around an inner corner of {fmt(inner)} and padding {fmt(p)} isn't concentric. "
                f"Fix: outer = inner + padding, {fmt(inner)} + {fmt(p)} = {fmt(inner + p)}.")
    left = r - p
    if left <= TOL or any(abs(left - s) <= TOL for _, s in steps):
        return None
    sums = ', '.join(f"{fmt(s)} + {fmt(p)} = {fmt(s + p)}" for _, s in steps[:3])
    return (f"corner {fmt(r)} over padding {fmt(p)} isn't concentric: it leaves {fmt(left)} for the corner of what's inside, "
            f"and the scale has no {fmt(left)} radius. Fix: outer = inner + padding ({sums}), or at most {fmt(p)} around text.")


def concentric(code, names, steps):
    out = []
    for m in re.finditer(r'\.(\w+)\s*[({]', code):
        brace = m.end() - 1
        end = code_scan.match_close(code, brace, *('(', ')') if code[brace] == '(' else ('{', '}'))
        args = code[brace + 1:end] if code[brace] == '(' else ''
        closure = ''
        k = end + 1
        while k < len(code) and code[k] in ' \t':
            k += 1
        if k < len(code) and code[k] == '{' and code[brace] == '(':
            closure = code[k + 1:code_scan.match_close(code, k, '{', '}')]
        elif code[brace] == '{':
            closure = code[brace + 1:end]
        r = corner_of(m.group(1), args, closure, names)
        if r is None or r == 'unknown':
            continue
        found = inside(code, m.start(), names)
        msg = concentric_finding(r, *found, steps) if found else None
        if msg:
            out.append((m.start(), msg))
    return out


# --- The files

def marked(kind, raw, ln):
    """The reason marked on the line or a comment line above it; '' for a mark with no reason; None for none."""
    for at in (ln, ln - 1):
        if 1 <= at <= len(raw):
            m = MARK[kind].search(raw[at - 1])
            if m and (at == ln or raw[at - 1].lstrip().startswith(('//', '/*', '*'))):
                return m.group(1)
    return None


def audit_file(path, text, scale, names):
    ext = os.path.splitext(path)[1]
    if ext == '.swift':
        code = code_scan.strip(text, 'swift')
        values = swift_values(code)
        corners = concentric(code, names, scale['radius'])
    else:
        code = re.sub(r'/\*.*?\*/', lambda m: re.sub(r'[^\n]', ' ', m.group(0)), text, flags=re.S)
        values, corners = css_values(code), []
    starts = [0] + [i + 1 for i, c in enumerate(code) if c == '\n']
    line = lambda off: bisect.bisect_right(starts, off)  # noqa: E731
    raw = text.split('\n')
    found, marks = [], []
    items = [(off, 'scale', off_scale(kind, what, v, scale)) for off, kind, what, v in values]
    items += [(off, 'concentric', msg) for off, msg in corners]
    for off, kind, msg in sorted(items, key=lambda i: i[0]):
        if not msg:
            continue
        ln = line(off)
        reason = marked(kind, raw, ln)
        if reason is None:
            found.append(Finding(path, kind, f"{path}:{ln} {msg}"))
        elif len(reason.split()) < 3:
            marks.append(f"{path}:{ln} marks an exception without its reason (\"practices-allow {kind}: {reason}\"): say why in three words or more.")
    return found, marks


def read_list(p):
    return [x for x in open(p, encoding='utf-8').read().split('\n') if x] if p else []


def report(scale, shown, notes, marks, read, held, opts):
    total = len(shown) + len(notes) + len(marks)
    if total:
        steps = '; '.join(f"{k} " + ', '.join(fmt(v) for _, v in scale[k]) for k in scale if scale[k])
        print(f"\n[scale] {total} finding{'s' if total > 1 else ''}. Rules: {RULES}.")
        print(f"  The scale ({opts['--scale']}): {steps or 'none declared'}.")
        print(f"  Why: {WHY}")
        print("  A deliberate exception: mark its line or the one above, practices-allow scale: <the reason> (or concentric:).")
        lines = notes + marks + [f"[{f.rule}] {f.text}" for f in shown]
        for line in lines[:SHOWN]:
            print(f"  - {line}")
        if len(lines) > SHOWN:
            print(f"  … and {len(lines) - SHOWN} more (SCALE_SHOWN). A project adopting the rule holds today's with check-scale --write-baseline.")
    print(f"\ncheck-scale: {read} files: {total or 'no'} finding{'s' if total != 1 else ''}.")
    ratchet.held_line(held, 'check-scale', 'file', opts['--baseline'], False)
    return 1 if total else 0


def report_held(held, read, opts):
    """--held: each held finding with its rule's fix; it passes, since nothing new is in it."""
    for rule in sorted({f.rule for f in held}):
        mine = [f for f in held if f.rule == rule]
        print(f"\n[{rule}] {len(mine)} held. Rules: {RULES}.")
        print(f"  Fix: {'use a step of the scale, by its name' if rule == 'scale' else 'outer = inner + padding'}; then lower the count in {opts['--baseline']}.")
        for f in mine:
            print(f"  - {f.text}")
    print(f"\ncheck-scale: {read} files.")
    ratchet.held_line(held, 'check-scale', 'file', opts['--baseline'], True)
    return 0


def main(argv):
    opts, flags = {'--files': '', '--all': '', '--scale': '', '--baseline': ''}, set()
    while argv:
        a = argv.pop(0)
        if a in opts:
            opts[a] = argv.pop(0) if argv else ''
        elif a in ('--write-baseline', '--held'):
            flags.add(a)
        else:
            print(f"scale-audit.py: unknown argument {a}", file=sys.stderr)
            return 2
    scale, errors = read_scale(opts['--scale'])
    if errors:
        print("check-scale can't read the scale, so it can't judge a value:\n" + '\n'.join(f"  - {e}" for e in errors))
        return 2
    files = read_list(opts['--files'])
    names = tokens(read_list(opts['--all']) or files)
    found, marks, broken, read = [], [], [], 0
    for path in files:
        try:
            text = open(path, encoding='utf-8').read()
        except (OSError, UnicodeDecodeError) as e:
            broken.append(f"{path}: {e}")
            continue
        read += 1
        f, m = audit_file(path, text, scale, names)
        found += f
        marks += m
    if broken:
        print("check-scale could not read these, so it can't say they keep the scale:\n" + '\n'.join(f"  - {b}" for b in broken))
        return 2
    if found and not (scale['spacing'] or scale['radius']):
        print(f"check-scale: {len(found)} spacings and radii are written as numbers, and no scale is declared "
              f"({opts['--scale'] or 'no DESIGN.md'}). Fix: declare the steps in DESIGN.md's front matter, spacing: and rounded: "
              "maps of name: \"14pt\" (SCALE_FILE names another file), or turn the check off with SCALE_OFF='<the reason>'.")
        return 2
    if '--write-baseline' in flags:
        ratchet.write_baseline(opts['--baseline'], found, 'check-scale',
                               'Spacings and radii off the scale, and corners not concentric (ui/design-before-build.md)', 'file')
        return 0
    try:
        allowed = ratchet.read_baseline(opts['--baseline'])
    except ratchet.OldBaseline as e:
        print(f"\n[ratchet] 1 finding. Rule: A ratchet for a rule you can't meet yet (.practices/docs/common/gates.md).\n"
              f"  - {opts['--baseline']} counts per file (\"{e}\"), and check-scale now counts per file and rule: a count per file "
              "held a new finding of one rule behind a fixed one of another. Fix: run .practices/bin/check-scale --write-baseline, "
              "and read what it holds with check-scale --held.")
        return 1
    shown, held, notes = ratchet.ratchet(found, allowed, set(files), opts['--baseline'])
    if '--held' in flags:
        return report_held(held, read, opts)
    return report(scale, shown, notes, marks, read, held, opts)


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
