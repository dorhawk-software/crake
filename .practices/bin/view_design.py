"""check-views' design-system rules (view-audit.py loads it), read against the project's DESIGN.md (design_md.py):

- action (ui/visual-craft.md, "The action colour marks actions and selection only"): text set in the action
  colour outside a control, the action colour filling a screen, and two primary buttons side by side.
- palette (ui/visual-craft.md, "A palette of neutrals and the declared accents"): a colour written in a view that
  has a hue and isn't a DESIGN.md colour, and pure white or black text or page that DESIGN.md doesn't hold. A
  picture brings its own colours: a type that draws (Canvas, Path, shapes, a Shape) more than it sets text and
  holds no control, a Canvas, and code only a debug build compiles (#if DEBUG) are left out, as are the files
  PALETTE_EXCLUDE names (--apart).
- shape (ui/visual-craft.md, "One button shape, and one radius per role"): a button or a sheet whose shape or radius
  differs from DESIGN.md's rounded.button and rounded.sheet, or, with none declared, from the project's own others.

Each audit returns (line, rule, message). Python 3, standard library only."""
import collections
import re

import design_md
from view_read import BUTTON, back_over, button_end, button_label, chain_root, judged, label_chain, line_of, matching

TINTS = {".tint", "Color.accentColor", ".accentColor", "Color(.tintColor)", "Color(uiColor:.tintColor)", "TintShapeStyle()"}
CONTROLS = {"Button", "Link", "NavigationLink", "Menu", "Toggle", "Picker", "ShareLink", "PasteButton", "EditButton",
            "Stepper", "DatePicker", "ColorPicker", "PhotosPicker", "makeBody"}
FOREGROUND = re.compile(r"\.(?:foregroundStyle|foregroundColor)\s*\(")
TEXT_ROOT = re.compile(r"(?:Text|Label)\s*\(")
SCREEN_FILL = re.compile(r"\.(containerBackground|presentationBackground|toolbarBackground)\s*\(")
SAFE_AREA = re.compile(r"\.ignoresSafeArea\s*\(")
STYLE_USE = re.compile(r"\.buttonStyle\s*\(")
PROMINENT = {".borderedProminent", ".glassProminent", "BorderedProminentButtonStyle()"}
STATIC = re.compile(r"static\s+(?:var|func)\s+(\w+)\s*(?:\([^)]*\))?\s*(?:->)?\s*:?\s*(\w+)\s*\{\s*(\w+)\s*\(")
LITERAL = re.compile(r"(?<![\w.])(?:Color|UIColor)\s*\((?:hex|light|red|\.sRGB)\s*:(?:[^()]|\([^()]*\))*\)")
PURE = re.compile(r"^(?:Color|UIColor)?\.(white|black)$")
SHAPE_AT = re.compile(r"\.clipShape\s*\(\s*|\bin\s*:\s*|\.background\s*\(\s*|\.background\s*\{\s*|\.buttonBorderShape\s*\(\s*")
SHAPE = re.compile(r"(Capsule\s*\(|\.capsule\b|RoundedRectangle\s*\(|UnevenRoundedRectangle\s*\(|\.rect\s*\(|"
                   r"\.roundedRectangle\b|Circle\s*\(|\.circle\b)")
SHEET = re.compile(r"\.presentationCornerRadius\s*\(\s*(\d+(?:\.\d+)?)")
DRAWS = re.compile(r"(?<![\w.])(?:Canvas|Path|Circle|Ellipse|Capsule|Rectangle|RoundedRectangle|UnevenRoundedRectangle)\s*[({]"
                   r"|\bGraphicsContext\b")
SETS_TEXT = re.compile(r"(?<![\w.])(?:Text|Label)\s*\(")
HAS_CONTROL = re.compile(r"(?<![\w.])(?:Button|Toggle|Picker|Link|NavigationLink|Menu|TextField|SecureField|TextEditor|Stepper|"
                         r"Slider|DatePicker|List|Form)\s*[({]")
SHAPE_TYPE = re.compile(r"(?<![\w.])(?:struct|enum)\s+\w+\s*:\s*[^{]*\b(?:Shape|InsettableShape)\b[^{]*\{")
DIRECTIVE = re.compile(r"^[ \t]*#(if|elseif|else|endif)\b(.*)$", re.M)


class Ctx:
    """The project's design: DESIGN.md's action colour, palette and radii, and what every Swift file declares."""

    def __init__(self, design, contrast):
        self.design, self.palette = design, contrast.palette
        self.action = set(design.action().values()) if design else set()
        self.tokens = {c for c, _ in design.colors().values() if c} if design else set()
        self.styles, self.statics, self.shapes, self.sheets = {}, {}, [], []
        self.uses = collections.Counter()
        self.apart, self.left = set(), collections.Counter()  # PALETTE_EXCLUDE's files; what the palette left out

    def read(self, path, code, contrast):
        """A file's ButtonStyles (each with the properties whose default is the action colour), the static
        shortcuts that make them (`.flap` for FlapStyle()), and every button and sheet shape it draws."""
        for m in contrast.STYLE.finditer(code):
            body = code[m.end() - 1:contrast.group(code, m.end() - 1)[1]]
            props = {p.group(1) for p in contrast.STORED.finditer(body) if self.is_action(p.group(2), m.group(1))}
            direct = any(self.is_action(x, m.group(1)) for x in fills(body))
            self.styles[m.group(1)] = (props, direct)
            shape = first_shape(body)
            if shape:
                self.shapes.append((path, line_of(code, m.end() - 1 + shape[2]), shape[0], shape[1], m.group(1)))
        for m in STATIC.finditer(code):
            args = code[m.end() - 1:matching(code, m.end() - 1, "(", ")")]
            self.statics[m.group(1)] = (m.group(3), set(re.findall(r"(\w+)\s*:", args)))
        for m in BUTTON.finditer(code):
            label = button_label(code, m.start()) or ""
            words = label_chain(label) if label else ("Text", [])
            if not words or words[0] not in ("Text", "Label"):
                continue  # a tile or a row of several views: a card that acts, not a button's shape
            mods = "".join(button_end(code, m.start())[0])
            for text in (label, "." + "\n.".join(button_end(code, m.start())[0]) if mods else ""):
                shape = first_shape(text)
                if shape:
                    self.shapes.append((path, line_of(code, m.start()), shape[0], shape[1], "a Button"))
                    break
        for m in STYLE_USE.finditer(code):
            self.uses[flat(code[m.end():matching(code, m.end() - 1, "(", ")") - 1])] += 1
        for m in SHEET.finditer(code):
            self.sheets.append((path, line_of(code, m.start()), float(m.group(1))))

    def style_of(self, arg):
        """The ButtonStyle a .buttonStyle(…) argument makes: `.flap` through its static shortcut, or `Style(…)`."""
        m = re.fullmatch(r"\.(\w+)(?:\(.*\))?", arg)
        if m:
            return self.statics.get(m.group(1), (None,))[0]
        m = re.fullmatch(r"(\w+)\(.*\)", arg)
        return m.group(1) if m else None

    def weight(self, what):
        """How many buttons a shape stands for: a ButtonStyle by its uses, a button by one."""
        return max(1, sum(n for arg, n in self.uses.items() if self.style_of(arg) == what))

    def is_action(self, expr, scope=None):
        """Whether an expression is the action colour: the system's tint, or a colour DESIGN.md calls primary."""
        e = re.sub(r"\s+", "", expr or "")
        if e in TINTS:
            return True
        if not self.action or len(design_branches(e)) > 1:
            return False
        c = self.palette.resolve(e, scope)
        return bool(c) and (c[0] in self.action or c[1] in self.action)

    def prominent(self, arg):
        """Whether a .buttonStyle(…) argument fills the button with the action colour."""
        e = re.sub(r"\s+", "", arg)
        if e in PROMINENT:
            return True
        m = re.fullmatch(r"\.(\w+)(?:\(.*\))?", e)
        made = self.statics.get(m.group(1)) if m else None
        if made:
            name, given = made
        else:
            m = re.fullmatch(r"(\w+)\((.*)\)", e)
            if not m:
                return False
            name, given = m.group(1), set(re.findall(r"(\w+):", m.group(2)))
        props, direct = self.styles.get(name, (set(), False))
        return direct or bool(props - given)


def flat(text):
    return re.sub(r"\s+", "", text or "")


def design_branches(e):
    depth = 0
    for k, c in enumerate(e):
        depth += c in "({["
        depth -= c in ")}]"
        if c == "?" and depth == 0 and e[k + 1:k + 2] not in (".", "?", ""):
            return [e[:k], e[k + 1:]]
    return [e]


def fills(body):
    return [body[m.end():matching(body, m.end() - 1, "(", ")") - 1] for m in re.finditer(r"\.fill\s*\(", body)]


def first_shape(text):
    """The first shape a button is drawn in: (kind, radius or None, offset); kind is pill or rect. A circle is an
    icon button, not a shape to compare."""
    for m in SHAPE_AT.finditer(text):
        s = SHAPE.match(text, m.end())
        if not s:
            continue
        word = s.group(1)
        if word.startswith(("Circle", ".circle")):
            return None
        if word.startswith(("Capsule", ".capsule")):
            return ("pill", None, m.start())
        args = text[s.end() - 1:matching(text, s.end() - 1, "(", ")")] if text[s.end() - 1:s.end()] == "(" else ""
        nums = [float(x) for x in re.findall(r"(?<![\w.])(\d+(?:\.\d+)?)(?![\w.])", args)]
        if "infinity" in args or (nums and max(nums) >= design_md.PILL):
            return ("pill", None, m.start())
        return ("rect", max(nums) if nums else None, m.start())
    return None


def heads(code, at):
    """The names before each bracket that holds `at`, innermost first: the views and calls it sits in."""
    out, depth = [], 0
    for k in range(at - 1, -1, -1):
        c = code[k]
        if c in ")}]":
            depth += 1
        elif c in "({[":
            if depth:
                depth -= 1
                continue
            j = k - 1
            while c == "{" and j >= 0:
                # Back over the call's arguments and the closures before this one (`Button { … } label: {`).
                while j >= 0 and code[j].isspace():
                    j -= 1
                label = re.search(r"\w+\s*:\s*$", code[max(0, j - 40):j + 1])
                if label and j >= 0 and code[j] == ":":
                    j -= len(label.group(0))
                    continue
                if j >= 0 and code[j] in ")}":
                    j = back_over(code, j)
                    continue
                break
            m = re.search(r"(\w+)\s*$", code[max(0, j - 80):j + 1])
            line = code[code.rfind("\n", 0, k) + 1:k]
            out.append(("makeBody" if "func makeBody" in line else m.group(1) if m else "", line, k, c))
    return out


def action_audit(code, lines, ctx, contrast):
    out, spans = [], contrast.scopes(code)
    for m in FOREGROUND.finditer(code):
        arg = contrast.split_top(contrast.group(code, m.end() - 1)[0], ",")[0]
        if not ctx.is_action(arg, contrast.owner(spans, m.start())):
            continue
        root = chain_root(code, m.start())
        if not TEXT_ROOT.match(code, root) or any(h[0] in CONTROLS for h in heads(code, root)):
            continue
        out.append(judged("action", lines, line_of(code, root), f"text set in the action colour ({flat(arg)}), outside a button, a link or a selection: it reads as something to tap."))
    for m in list(SAFE_AREA.finditer(code)) + list(SCREEN_FILL.finditer(code)):
        if m.re is SAFE_AREA:
            expr = code[chain_root(code, m.start()):m.start()]
        else:
            expr = contrast.split_top(contrast.group(code, m.end() - 1)[0], ",")[0]
        if ctx.is_action(expr, contrast.owner(spans, m.start())):
            out.append(judged("action", lines, line_of(code, m.start()), f"the action colour ({flat(expr)}) fills the screen: a large fill of it makes the whole page read as one button."))
    out += primary_audit(code, lines, ctx, contrast)
    return [f for f in out if f]


def holder(code, at):
    """Which block a button is drawn in, for counting what shows at once: the nearest view block, with the
    if/else branches and switch cases on the way; None inside a ForEach or a List of rows."""
    branches = []
    for name, line, k, c in heads(code, at):
        if c != "{":
            continue
        if re.search(r"\bForEach\b|\bList\s*\(", line):
            return None
        if re.search(r"(^|[\s}])(if|else|switch|guard)\b", line):
            case = list(re.finditer(r"\b(case\b|default\s*:)", code[k:at]))
            branches.append((k, case[-1].start() if case else -1))
            continue
        if name not in ("", "background", "overlay", "label"):
            return (tuple(branches), k)
    return (tuple(branches), -1)


def primary_audit(code, lines, ctx, contrast):
    out, seen = [], collections.defaultdict(list)
    for m in STYLE_USE.finditer(code):
        arg = contrast.group(code, m.end() - 1)[0]
        if not ctx.prominent(arg):
            continue
        root = chain_root(code, m.start())
        ln = line_of(code, m.start())
        if not BUTTON.match(code, root):
            inner = code[root:m.start()]
            n = len(BUTTON.findall(inner))
            if n >= 2:
                out.append(judged("action", lines, ln, f"{flat(arg)} makes all {n} buttons in this stack primary at once: one primary action a screen."))
            continue
        key = holder(code, root)
        if key is not None:
            seen[key].append(line_of(code, root))
    for found in seen.values():
        for ln in found[1:]:
            out.append(judged("action", lines, ln, f"a second primary button beside the one at line {found[0]}: one primary action a screen."))
    return out


def pictures(code, contrast):
    """Where the file draws a picture: a type that draws more than it sets text and holds no control (a mascot, a
    flag, a mark), a Shape, and code only a debug build compiles (#if DEBUG: marketing art, previews)."""
    out = []
    for _, a, b in contrast.scopes(code):
        body = code[a:b]
        draws = len(DRAWS.findall(body))
        if draws and draws > len(SETS_TEXT.findall(body)) and not HAS_CONTROL.search(body):
            out.append((a, b, "picture"))
    out += [(m.start(), contrast.group(code, m.end() - 1)[1], "picture") for m in SHAPE_TYPE.finditer(code)]
    stack = []  # each open #if: where its DEBUG branch began, or None while in another branch
    for m in DIRECTIVE.finditer(code):
        kind, debug = m.group(1), m.group(2).strip() == "DEBUG"
        if kind == "if":
            stack.append(m.start() if debug else None)
            continue
        if not stack:
            continue
        if stack[-1] is not None:
            out.append((stack[-1], m.start(), "debug"))  # the DEBUG branch ends at #else, #elseif or #endif
        if kind == "endif":
            stack.pop()
        else:
            stack[-1] = m.start() if kind == "elseif" and debug else None
    return out


def palette_audit(path, code, lines, ctx, contrast):
    """Colours written in views that have a hue and aren't DESIGN.md's; pure white or black text or page."""
    if not ctx.tokens:
        return []
    if path in ctx.apart:
        ctx.left["PALETTE_EXCLUDE"] += 1
        return []
    out, members, drawn = [], member_spans(code, contrast), pictures(code, contrast)
    for m in LITERAL.finditer(code):
        if any(a <= m.start() < b for a, b in members):
            continue
        art = [kind for a, b, kind in drawn if a <= m.start() < b]
        if art or "Canvas" in [h[0] for h in heads(code, m.start())]:
            ctx.left[art[0] if art else "picture"] += 1
            continue
        c = ctx.palette.resolve(m.group(0))
        off = [x for x in dict.fromkeys(c or ()) if design_md.chromatic(x) and x not in ctx.tokens]
        if off:
            what = " and ".join(design_md.hex_of(x) for x in off)
            out.append(judged("palette", lines, line_of(code, m.start()), f"{flat(m.group(0))} draws {what}, a colour with a hue that DESIGN.md's palette doesn't hold."))
    for m in FOREGROUND.finditer(code):
        arg = contrast.split_top(contrast.group(code, m.end() - 1)[0], ",")[0]
        pure = pure_of(arg, ctx)
        if pure and any(a <= m.start() < b for a, b, _ in drawn):
            ctx.left["picture"] += 1
            continue
        if pure and TEXT_ROOT.match(code, chain_root(code, m.start())):
            out.append(judged("palette", lines, line_of(code, m.start()), f"text in pure {pure} ({flat(arg)}), which DESIGN.md doesn't hold as a token."))
    for m in list(SAFE_AREA.finditer(code)) + list(SCREEN_FILL.finditer(code)):
        expr = code[chain_root(code, m.start()):m.start()] if m.re is SAFE_AREA else contrast.split_top(contrast.group(code, m.end() - 1)[0], ",")[0]
        pure = pure_of(expr, ctx)
        if pure:
            out.append(judged("palette", lines, line_of(code, m.start()), f"a page of pure {pure} ({flat(expr)}), which DESIGN.md doesn't hold as a token."))
    return [f for f in out if f]


def pure_of(expr, ctx):
    """"white" or "black" for a literal pure white or black DESIGN.md has no token for; else None."""
    e = re.sub(r"\s+", "", expr or "")
    m = PURE.match(e)
    c = ({"white": (255, 255, 255), "black": (0, 0, 0)}[m.group(1)],) * 2 if m else (ctx.palette.resolve(e) if LITERAL.fullmatch(e) else None)
    if not c or c[0] != c[1] or c[0] not in ((255, 255, 255), (0, 0, 0)) or c[0] in ctx.tokens:
        return None
    return "white" if c[0] == (255, 255, 255) else "black"


def member(code, at):
    """Whether a declaration at `at` is a type's member or global, not a local inside a function or a view."""
    depth = 0
    for k in range(at - 1, -1, -1):
        c = code[k]
        if c == "}":
            depth += 1
        elif c == "{":
            if depth:
                depth -= 1
                continue
            head = code[max(0, k - 300):k].split("\n")[-1]
            return bool(re.search(r"(?<![\w.])(?:enum|struct|extension|class|actor)\s+\w", head)) and "func " not in head
    return True


def member_spans(code, contrast):
    """Where the file declares its colour constants: check-design holds those to DESIGN.md."""
    return [(m.start(), m.end() + len(contrast.statement(code, m.end()))) for m in contrast.DECL.finditer(code) if member(code, m.start())]


def shape_audit(path, lines, ctx):
    """The project's buttons and sheets in one shape: DESIGN.md's rounded.button and rounded.sheet, or, with
    none declared, the shape most of them have."""
    out = []
    want = ctx.design.radius("button") if ctx.design else None
    shapes = [(p, ln, kind, r, what) for p, ln, kind, r, what in ctx.shapes]
    if want is not None:
        kind = "pill" if want >= design_md.PILL else "rect"
        for p, ln, k, r, what in shapes:
            if p != path:
                continue
            if k != kind:
                out.append(judged("shape", lines, ln, f"{what} is drawn as a {shape_name(k, r)}; DESIGN.md's rounded.button is {shape_name(kind, want)}."))
            elif k == "rect" and r is not None and abs(r - want) > 0.5:
                out.append(judged("shape", lines, ln, f"{what} is rounded {r:g} pt; DESIGN.md's rounded.button is {want:g}."))
    else:
        kinds = collections.Counter()
        for _, _, k, _, what in shapes:
            kinds[k] += ctx.weight(what)
        if len(kinds) == 2:
            odd = "rect" if kinds["rect"] <= kinds["pill"] else "pill"
            others = [f"{p}:{ln}" for p, ln, k, _, _ in shapes if k != odd][:3]
            for p, ln, k, r, what in shapes:
                if p == path and k == odd:
                    out.append(judged("shape", lines, ln, f"{what} is drawn as a {shape_name(k, r)}, where the project's other buttons ({', '.join(others)}) are {'pills' if odd == 'rect' else 'rectangles'}; DESIGN.md records no rounded.button."))
        radii = collections.Counter()
        for _, _, k, r, what in shapes:
            if k == "rect" and r is not None:
                radii[r] += ctx.weight(what)
        if len(radii) > 1:
            common = radii.most_common(1)[0][0]
            for p, ln, k, r, what in shapes:
                if p == path and k == "rect" and r is not None and r != common:
                    out.append(judged("shape", lines, ln, f"{what} is rounded {r:g} pt, where most of the project's rectangular buttons are rounded {common:g}."))
    sheet = ctx.design.radius("sheet") if ctx.design else None
    values = collections.Counter(r for _, _, r in ctx.sheets)
    common = sheet if sheet is not None else (values.most_common(1)[0][0] if len(values) > 1 else None)
    for p, ln, r in ctx.sheets:
        if p == path and common is not None and abs(r - common) > 0.5:
            out.append(judged("shape", lines, ln, f"a sheet rounded {r:g} pt, where {'DESIGN.md' + chr(39) + 's rounded.sheet is' if sheet is not None else 'most of the project' + chr(39) + 's sheets are'} {common:g}."))
    return [f for f in out if f]


def shape_name(kind, r):
    return "pill" if kind == "pill" else f"rectangle ({r:g} pt corners)" if r is not None else "rectangle"


def summary(ctx, path, note=""):
    """The line every run prints: what DESIGN.md declared for the three rules, and what was left out."""
    note = f" ({note})" if note else ""
    if not ctx.design:
        return (f"check-views design: no DESIGN.md{note}: action knows only the system tint, palette is left out, "
                "and buttons and sheets are held to each other's shape.")
    act = ", ".join(f"{p} {design_md.hex_of(c)}" for p, c in ctx.design.action().items()) or "none (only the system tint)"
    button = ctx.design.radius("button")
    shape = "undeclared (held to each other)" if button is None else "a pill" if button >= design_md.PILL else f"{button:g} pt"
    left = ctx.left
    apart = (f", {left['picture']} colours in pictures, {left['debug']} in debug-only code, {left['PALETTE_EXCLUDE']} files by "
             "PALETTE_EXCLUDE left out") if ctx.tokens else ""
    return (f"check-views design ({path}{note}): action colour {act}; palette {len(ctx.tokens)} colour tokens"
            f"{apart if ctx.tokens else ' (left out)'}; rounded.button {shape}; {len(ctx.shapes)} button shapes read.")
