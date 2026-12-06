#!/usr/bin/env python3
"""check-design's reading half (python3, no packages; ui/design-before-build.md). First, before any
baseline: is the project's DESIGN.md there, and does its front matter declare the design ("A project with a
UI has a DESIGN.md"). Then two rules a ratchet may hold ("DESIGN.md is in Google's format, and holds every
colour the code draws"), each finding with its fix:

- format: DESIGN.md against Google's DESIGN.md format (design_md.py): front matter with name:, the format's keys
  only, colours that are colours, dimensions that are dimensions, references that resolve, a primary colour, the
  sections in the format's order, none twice; and the kit's two additions, a Do and a Don't line naming each colour token,
  and a Known gaps section.
- drift: every colour constant the code declares (Swift, resolved as check-views contrast resolves it; CSS custom
  properties and SCSS variables) is a colour token of DESIGN.md, in both themes; and, once the code declares a
  colour it can read, every colour token is drawn somewhere in the code (a constant, a literal, .white or .black).

  design-audit.py --ui FILE --design PATH [--tracked yes|no] [--files LIST --baseline FILE --ratchet MODE]

--ui names a file listing the project's UI files, one per line; --design is the DESIGN.md to read ("" when none
was found); --tracked no when a commit is being made and git doesn't hold the file; --files lists the code whose
colours are read; --ratchet is write-baseline, held or empty.

The front matter's presence is read as the format writes it: `key: value` lines, nested by indentation, each
key's entries at the indentation of its first; a flow map or list counts as one value, an empty one ({}, [], ~,
null, "") as none. It must hold name: and the maps colors:, typography:, spacing: and rounded:, each with at least
one token.

Marked on the line or the comment line above, with a reason of three words or more:
    // practices-allow drift: the flag's own colours, drawn as content
    # practices-allow format: the board's yellow has no Don't yet, the owner decides
Exit 0 clean, 1 findings, 2 it couldn't read what it must.
"""
import importlib.util
import os
import re
import sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import code_scan  # noqa: E402
import design_md  # noqa: E402
import ratchet  # noqa: E402
from view_read import Finding  # noqa: E402
from view_design import member  # noqa: E402

_spec = importlib.util.spec_from_file_location("contrast_audit", os.path.join(HERE, "contrast-audit.py"))
contrast = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(contrast)

MARK = re.compile(r"practices-allow\s+(format|drift)\s*:\s*(.*?)\s*(?:-->|\*/)?\s*$")
COLOURISH = re.compile(r"(?<![\w.])(?:Color|UIColor|NSColor)\s*[({.]")
SWIFT_LITERAL = re.compile(r"(?<![\w.])(?:Color|UIColor)\s*\((?:[^()]|\([^()]*\))*\)")
SWIFT_SYSTEM = re.compile(r"(?:(?<![\w])(?:Color|UIColor)\.(white|black)\b)|(?:(?:foregroundStyle|foregroundColor|background|fill|stroke|strokeBorder|tint)\s*\(\s*\.(white|black)\b)")
CSS_DECL = re.compile(r"(?<![\w-])(--[\w-]+|\$[\w-]+)\s*:\s*([^;{}]+)")
CSS_COLOUR = re.compile(r"#[0-9A-Fa-f]{3,8}\b|rgba?\([^)]*\)")
RULE = ("A project with a UI has a DESIGN.md "
        "(.practices/docs/ui/design-before-build.md)")
WHY = ("Why: on 5 Dec 2026 an iOS app darkened its big button's orange for contrast, and its DESIGN.md had "
       "never listed that orange: the design source and the code had drifted, and no check could see it. "
       "The owner: \"once people upgrade to latest practices, absence of design.md is a fail and the "
       "project must define it\".")
MAPS = ("colors", "typography", "spacing", "rounded")
EXAMPLE = ".practices/docs/templates/DESIGN.md.example"
SHOWN = 3
EMPTY = {"", "{}", "[]", "~", "null", '""', "''"}

RULES = {
    "format": ("DESIGN.md is in Google's format, and holds every colour the code draws", "ui/design-before-build.md",
               "write it as the format asks (the message says which part); the kit's template is .practices/docs/templates/DESIGN.md.example.",
               "a design file no tool can read is one only its author reads; Google's format is the one agents and tools read."),
    "drift": ("DESIGN.md is in Google's format, and holds every colour the code draws", "ui/design-before-build.md",
              "give the colour a token in DESIGN.md's colors: (a name for its role, a Do and a Don't), or draw with a token's colour; a token nothing draws goes.",
              "on 5 Dec 2026 an iOS app darkened its main button's upper half for contrast, and its DESIGN.md had never listed the button's orange: design and code had drifted, and no check saw it."),
}


def marked(rule, raw, ln):
    """The reason of a practices-allow mark for this rule on the line or the comment line above, or None."""
    for k, need_comment in ((ln - 1, False), (ln - 2, True)):
        if 0 <= k < len(raw):
            line = raw[k]
            if need_comment and not re.match(r"\s*(//|#|<!--|/\*)", line):
                continue
            m = MARK.search(line)
            if m and m.group(1) == rule:
                return m.group(2)
    return None


def line_of(code, at):
    return code.count("\n", 0, at) + 1


class Code:
    """The colours the project's code declares, and every colour it draws."""

    def __init__(self):
        self.palette = contrast.Palette()
        self.decls, self.drawn, self.unread, self.texts = [], set(), 0, {}
        self.read = 0  # colours resolved: constants and literals; the tokens are held to these only

    def read_swift(self, path, text):
        code = code_scan.strip(text, "swift")
        self.texts[path] = text.split("\n")
        self.palette.read(code)
        spans = contrast.scopes(code)
        for m in contrast.DECL.finditer(code):
            expr = contrast.statement(code, m.end())
            if not COLOURISH.search(expr) or not member(code, m.start()):
                continue
            scope = contrast.owner(spans, m.start())
            name = f"{scope}.{m.group(1)}" if scope else m.group(1)
            parts = contrast.split_top(expr.strip()[1:-1], ",") if expr.strip().startswith("[") else [expr]
            for i, part in enumerate(p for p in parts if p.strip()):
                if re.fullmatch(r"\s*[A-Za-z_][\w.]*\s*", part):
                    continue  # another name for a colour, not a colour of its own
                self.decls.append((path, line_of(code, m.start()), name + (f"[{i}]" if len(parts) > 1 else ""), part, scope))
        for m in SWIFT_LITERAL.finditer(code):
            c = self.palette.resolve(m.group(0))
            if c:
                self.drawn |= set(c)
                self.read += 1
        for m in SWIFT_SYSTEM.finditer(code):
            self.drawn.add((255, 255, 255) if "white" in m.group(0) else (0, 0, 0))

    def read_css(self, path, text):
        code = re.sub(r"/\*.*?\*/", lambda m: re.sub(r"[^\n]", " ", m.group(0)), text, flags=re.S)
        self.texts[path] = text.split("\n")
        for m in CSS_COLOUR.finditer(code):
            c = design_md.rgb(m.group(0))
            if c:
                self.drawn.add(c)
                self.read += 1
        for m in CSS_DECL.finditer(code):
            found = [x.group(0) for x in CSS_COLOUR.finditer(m.group(2))]
            values = [design_md.rgb(x) for x in found]
            if not values or not all(values) or not all(opaque(x) for x in found):
                continue  # a shadow's rgba(0,0,0,.2), a colour the kit doesn't read: not a palette colour
            two = "light-dark(" in m.group(2)
            if len(values) == (2 if two else 1):
                self.decls.append((path, line_of(code, m.start()), m.group(1), (values[0], values[-1]), None))

    def colours(self):
        """(path, line, name, (light, dark)) for each declaration that resolves; the others counted as unread."""
        for path, ln, name, expr, scope in self.decls:
            if isinstance(expr, tuple):
                self.read += 1
                yield path, ln, name, (expr[0], expr[-1])
                continue
            c = self.palette.resolve(expr, scope)
            if c is None:
                self.unread += 1
                continue
            self.drawn |= set(c)
            self.read += 1
            yield path, ln, name, c


def opaque(value):
    """Whether a CSS colour is fully opaque: #RRGGBBAA, #RGBA and rgba()'s alpha under 1 aren't."""
    v = value.strip()
    if re.fullmatch(r"#[0-9A-Fa-f]{8}", v):
        return v[-2:].lower() == "ff"
    if re.fullmatch(r"#[0-9A-Fa-f]{4}", v):
        return v[-1].lower() == "f"
    parts = [x for x in re.split(r"[\s,/]+", v[v.find("(") + 1:-1]) if x] if v.endswith(")") else []
    if len(parts) < 4:
        return True
    alpha = parts[3]
    return float(alpha.rstrip("%")) >= (100 if alpha.endswith("%") else 1)


def drift(design, code):
    """(path, line, message) for each colour constant no token holds, and each token nothing draws."""
    tokens = {c: p for p, (c, _) in design.colors().items() if c}
    out = []
    for path, ln, name, (light, dark) in code.colours():
        off = [(theme, c) for theme, c in (("light", light), ("dark", dark)) if c not in tokens]
        if not off:
            continue
        if light == dark or len(off) == 2 and off[0][1] == off[1][1]:
            what = f"{name} is {design_md.hex_of(off[0][1])}, a colour no token in DESIGN.md holds"
        else:
            what = f"{name} is " + " and ".join(f"{design_md.hex_of(c)} in the {t} theme" for t, c in off) + ", which no token in DESIGN.md holds"
        out.append((path, ln, what + "."))
    # Whether a token is drawn: only against colours that were read, and only when none was left unread
    # (an asset-catalog colour may be the one that draws it).
    if code.read and not code.unread:
        for p, (c, ln) in design.colors().items():
            if c and c not in code.drawn:
                out.append((design.path, ln, f"{p} ({design_md.hex_of(c)}) is drawn nowhere in the code: use it, or take it out."))
    return out


def front_matter(text):
    """The lines between the first two --- lines, or None when there is none."""
    lines = text.splitlines()
    if not lines or lines[0].strip() != "---":
        return None
    for i, line in enumerate(lines[1:], start=1):
        if line.strip() == "---":
            return lines[1:i]
    return None


def inline(value):
    """1 for a value on the key's own line, 0 for none or an empty one."""
    value = value.split(" #", 1)[0].strip()
    if value.startswith("#"):
        value = ""
    return 0 if value in EMPTY else 1


def top_keys(lines):
    """Each top-level key, with how many entries nested under it (or 1 for an inline value)."""
    keys = {}
    current = None
    width = None  # the indentation of the current key's first entry
    for line in lines:
        line = line.replace("\t", "    ")
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if line[0] not in " -":
            key, sep, value = line.partition(":")
            if not sep:
                raise ValueError(f"`{line.strip()}` is not `key: value`")
            current, width = key.strip(), None
            keys[current] = inline(value)
            continue
        if current is None:
            raise ValueError(f"`{line.strip()}` is indented under no key")
        indent = len(line) - len(line.lstrip())
        if width is None:
            width = indent
        if indent == width:
            keys[current] += 1
    return keys


def presence(ui, design):
    """The findings no baseline holds: no DESIGN.md, or a front matter that doesn't declare the design."""
    count = len(ui)
    files = f"{count} file{'s' if count != 1 else ''}"
    shown = ", ".join(ui[:SHOWN]) + (f" and {count - SHOWN} more" if count > SHOWN else "")
    if not design or not os.path.isfile(design):
        return [f"no DESIGN.md (DESIGN.md, design/DESIGN.md or docs/DESIGN.md, or DESIGN_FILE), and the project "
                f"has a UI: {files}, {shown}. Fix: write DESIGN.md from the product's real design, with its "
                f"owner: its colours, type, spacing and radii as they are in the code; the format is in {EXAMPLE}. "
                "It can't be turned off in a project with a UI."]
    try:
        with open(design, encoding="utf-8-sig") as f:
            lines = front_matter(f.read())
    except UnicodeDecodeError:
        return [f"{design} isn't UTF-8 text. Fix: save it as UTF-8."]
    if lines is None:
        return [f"{design} has no front matter (a --- line first, the tokens, a --- line). Fix: start it with the "
                f"design's tokens as {EXAMPLE} does."]
    try:
        keys = top_keys(lines)
    except ValueError as e:
        return [f"{design}'s front matter doesn't read: {e}. Fix: write it as {EXAMPLE} does."]
    out = []
    if not keys.get("name"):
        out.append(f"{design}'s front matter has no name:. Fix: name: <the product>, its first line.")
    for key in MAPS:
        if not keys.get(key):
            out.append(f"{design}'s front matter declares no {key}:. Fix: a {key}: map with the tokens the code "
                       f"uses, each `name: value`, as {EXAMPLE} shows.")
    return out


def untracked(design):
    return [f"{design} isn't in git, so the commit holds no design source (an ignored or never-added file). "
            f"Fix: git add {design}, and take it out of .gitignore if it is there."]


def present(opts, ui):
    """Print the findings no baseline holds and return 1, or return 0 when DESIGN.md declares the design."""
    found = presence(ui, opts["--design"])
    if not found and opts.get("--tracked") == "no":
        found = untracked(opts["--design"])
    if not found:
        return 0
    print(f"[design] {len(found)} finding{'s' if len(found) > 1 else ''}. Rule: {RULE}.")
    print(f"  {WHY}")
    for f in found:
        print(f"  - {f}")
    if opts.get("--ratchet") == "write-baseline":
        print("  No baseline holds these: DESIGN.md is written, never held.")
    print(f"\ncheck-design: {len(ui)} UI file{'s' if len(ui) != 1 else ''}: {len(found)} finding{'s' if len(found) > 1 else ''}.")
    return 1


def read_code(files):
    """The code's colours, and the files it couldn't read."""
    code, broken = Code(), []
    for path in files:
        try:
            text = open(path, encoding="utf-8").read()
        except (OSError, UnicodeDecodeError) as e:
            broken.append(f"{path}: {e}")
            continue
        (code.read_swift if path.endswith(".swift") else code.read_css)(path, text)
    return code, broken


def held_to_design(opts, files):
    """The format and drift findings, through the ratchet."""
    code, broken = read_code(files)
    if broken:
        print("check-design could not read these, so it can't say their colours are tokens:\n" + "\n".join(f"  - {b}" for b in broken))
        return 2
    design = design_md.Design(opts["--design"])
    if design.unreadable:
        print(f"check-design: {design.path} {design.unreadable}; its tokens are unchecked.")
        return 2
    raw = {design.path: getattr(design, "raw", [])}
    raw.update(code.texts)
    found, marks = [], []
    items = [(design.path, ln, "format", msg) for ln, msg in design_md.format_findings(design)]
    items += [(path, ln, "drift", msg) for path, ln, msg in drift(design, code)]
    for path, ln, rule, msg in items:
        reason = marked(rule, raw.get(path, []), ln)
        if reason is None:
            found.append(Finding(path, ln, rule, msg))
        elif len(reason.split()) < 3:
            marks.append(Finding(path, ln, rule, f"marks an exception without its reason (\"practices-allow {rule}: {reason}\"): say why in three words or more."))
    found += marks
    mode, baseline = opts.get("--ratchet", ""), opts.get("--baseline", "")
    if mode == "write-baseline":
        ratchet.write_baseline(baseline, found, "check-design", "DESIGN.md's format, and colours the code and DESIGN.md don't share (ui/design-before-build.md)", "file")
        return 0
    try:
        allowed = ratchet.read_baseline(baseline)
    except ratchet.OldBaseline as e:
        print(f"check-design can't read {baseline} (\"{e}\"): a line is \"path<TAB>rule<TAB>count\". Fix: run .practices/bin/check-design --write-baseline.")
        return 2
    shown, held, notes = ratchet.ratchet(found, allowed, set(files) | {design.path}, baseline)
    report(shown if mode != "held" else held, notes if mode != "held" else [])
    n = 0 if mode == "held" else len(shown) + len(notes)
    counts = ", ".join(f"{g} {len(design.tokens(g))}" for g in design_md.GROUPS if design.tokens(g))
    print(f"\ncheck-design: {design.path} ({counts or 'no tokens'}) and {len(files)} file{'s' if len(files) != 1 else ''}: {n or 'no'} finding{'s' if n != 1 else ''}.")
    ratchet.held_line(held, "check-design", "file", baseline, mode == "held")
    # Silence isn't a pass: what it read, and what it couldn't.
    print(f"check-design: {len(code.decls)} colour constant{'s' if len(code.decls) != 1 else ''} in the code, {code.unread} left unread (an asset, a system colour, a colour with .opacity).")
    if code.unread or not code.read:
        print("check-design: whether each token is drawn isn't checked: "
              + ("the code's colours it left unread may draw them." if code.unread else "it read no colour in the code."))
    return 1 if n else 0


def report(listed, notes):
    ratchet.print_notes(notes)
    for rule, (name, doc, fix, why) in RULES.items():
        mine = sorted((f for f in listed if f.rule == rule), key=lambda f: (f.file, f.line))
        if not mine:
            continue
        print(f"[{rule}] {len(mine)} finding{'s' if len(mine) > 1 else ''}. Rule: {name} (.practices/docs/{doc}).")
        print(f"  Fix: {fix}")
        print(f"  Deliberate? Mark it on the line or the comment line above: practices-allow {rule}: <the reason>.")
        print(f"  Why: {why}")
        for f in mine:
            print(f"  - {f.file}:{f.line} {f.msg}")


def main(argv):
    opts = dict(zip(argv[1::2], argv[2::2]))
    if "--ui" not in opts or "--design" not in opts:
        print("usage: design-audit.py --ui FILE --design PATH [--tracked yes|no] [--files LIST --baseline FILE --ratchet MODE]", file=sys.stderr)
        return 2
    with open(opts["--ui"], encoding="utf-8") as f:
        ui = [x.strip() for x in f if x.strip()]
    if present(opts, ui):
        return 1
    print(f"check-design: {opts['--design']} declares the design ({len(ui)} UI files).")
    listing = opts.get("--files", "")
    files = [x for x in open(listing, encoding="utf-8").read().split("\n") if x] if listing else []
    return held_to_design(opts, files)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
