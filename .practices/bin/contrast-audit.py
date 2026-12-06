#!/usr/bin/env python3
"""check-views' contrast rule: text measured against the ground it is drawn
on, in the app's own Swift (ui/visual-craft.md, "Text meets its contrast,
on boards and in the app's code"). view-audit.py loads it; it doesn't run
alone.

1. The colours: each constant the project's Swift files declare
   (`static let accent = …` in an enum, struct or extension, or at the
   top) whose value resolves, in both themes:
     Color(hex: 0xRRGGBB), UIColor(hex: 0xRRGGBB)   the same in both
     Color(light: 0x…, dark: 0x…)                   one per theme
     Color(red: 0.84, green: 0.24, blue: 0.09)      literals, or N / 255
     UIColor { $0.userInterfaceStyle == .dark ? A : B }, and Color(that)
     .white, .black, and another constant by its name
   Anything else (an asset, .secondary, a colour with .opacity) doesn't
   resolve, and says nothing.
2. The pairs, in one chain of modifiers: on Text(…), Label(…), a
   ButtonStyle's configuration.label, or a stack whose own content is
   only Text, Image and stacks with no colour of their own. The text's
   .foregroundStyle (or .foregroundColor) against each colour its
   .background puts under it: the colour itself, each .fill(X) in a
   background block, a gradient's colours, both sides of `a ? b : c`.
   A hairline (a fill 2 pt or less) isn't a ground. A ButtonStyle's
   stored properties are read with their defaults, and again with each
   `Style(top: …, text: …)` the project writes. When both the text and
   the ground could be one of several colours, which goes with which
   isn't known: the pair is left unread.
3. The ratio: WCAG 2.x, per theme. 4.5:1, or 3:1 for large text: 24 pt,
   or 18.66 pt and bold (.largeTitle and .title; .title2 and .title3
   only bold; .system(size:weight:)), at iOS's default text size. A
   font it can't read needs 4.5:1.

Every run counts the pairs measured and those left unread, so a silence
can be told from a pass.
"""
import re

HEX = r"0x([0-9A-Fa-f]{6})\b"
# Text sizes in points at the default (Large) text size, from Apple's Human Interface Guidelines.
SIZES = {"largeTitle": 34, "title": 28, "title2": 22, "title3": 20, "headline": 17, "body": 17, "callout": 16,
         "subheadline": 15, "footnote": 13, "caption": 12, "caption2": 11}
BOLD = ("bold", "heavy", "black")
NORMAL_TEXT, LARGE_TEXT = 4.5, 3.0
LARGE_PT, LARGE_BOLD_PT, HAIRLINE_PT = 24, 18.66, 2
WHITE, BLACK = (255, 255, 255), (0, 0, 0)
DECL = re.compile(r"^[ \t]*(?:(?:public|private|fileprivate|internal|static|nonisolated)\s+)*let\s+(\w+)\s*(?::\s*[\w.]+\s*)?=[ \t]*", re.M)
SCOPE = re.compile(r"(?<![\w.])(?:enum|struct|extension|class)\s+(\w+)[^{\n]*\{")
STYLE = re.compile(r"(?<![\w.])struct\s+(\w+)\s*:\s*[^{]*\bButtonStyle\b[^{]*\{")
STORED = re.compile(r"^[ \t]*(?:(?:private|fileprivate|public|internal)\s+)?(?:var|let)\s+(\w+)\s*(?::\s*[\w.]+\s*)?=\s*([^\n]+)$", re.M)
TEXT_ROOT = re.compile(r"(?<![\w.])(?:Text|Label)\s*\(|(?<![\w.])configuration\.label\b")
STACK_ROOT = re.compile(r"(?<![\w.])(?:HStack|VStack|ZStack)\s*(?:\([^(){}]*\))?\s*\{")
# What a stack may hold for its text to take the stack's colour: no view of the project's own, no colour set inside.
PLAIN_CONTENT = re.compile(r"(?<![\w.])(?!(?:Text|Image|Label|Spacer|HStack|VStack|ZStack|ForEach|Group|ViewThatFits)\b)[A-Z]\w*\s*[({]|\.foreground(?:Style|Color)\(")
LAYOUT = {"ignoresSafeArea", "edgesIgnoringSafeArea", "frame", "padding", "clipShape", "cornerRadius", "allowsHitTesting", "accessibilityHidden"}


def hexed(h):
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16))


def unit(v):
    """A colour channel written 0…1, or N / 255, as 0…255."""
    m = re.fullmatch(r"\s*(?:CGFloat\()?\s*(\d+(?:\.\d+)?)\s*\)?\s*(?:/\s*(\d+(?:\.\d+)?)\s*)?", v)
    if not m:
        return None
    x = float(m.group(1)) / (float(m.group(2)) if m.group(2) else 1)
    return round(x * 255) if 0 <= x <= 1 else None


def group(text, at):
    """The text inside the brackets that open at `at`, and the index past them."""
    depth = 0
    for k in range(at, len(text)):
        depth += text[k] in "({["
        depth -= text[k] in ")}]"
        if depth == 0:
            return text[at + 1:k], k + 1
    return text[at + 1:], len(text)


def split_top(text, sep):
    out, depth, last = [], 0, 0
    for k, c in enumerate(text):
        depth += c in "({["
        depth -= c in ")}]"
        if c == sep and depth == 0:
            out.append(text[last:k])
            last = k + 1
    return out + [text[last:]]


def branches(expr):
    """Each side of a top-level `cond ? a : b` (`a?b:c` once spaces are gone), or the expression itself."""
    depth = 0
    for k, c in enumerate(expr):
        depth += c in "({["
        depth -= c in ")}]"
        if c == "?" and depth == 0 and expr[k + 1:k + 2] not in (".", "?", "") and expr[k - 1:k] != "?":
            parts = split_top(expr[k + 1:], ":")
            if len(parts) >= 2:
                return branches(parts[0].strip()) + branches(":".join(parts[1:]).strip())
    return [expr.strip()]


def statement(code, k):
    """The expression that starts at k: to the end of its line, its brackets balanced."""
    depth, j = 0, k
    while j < len(code):
        depth += code[j] in "({["
        depth -= code[j] in ")}]"
        if depth < 0 or (code[j] == "\n" and depth == 0):
            break
        j += 1
    return code[k:j].strip()


def scopes(code):
    return [(m.group(1), m.end() - 1, group(code, m.end() - 1)[1]) for m in SCOPE.finditer(code)]


def owner(spans, at):
    inside = [s for s in spans if s[1] < at < s[2]]
    return max(inside, key=lambda s: s[1])[0] if inside else None


class Palette:
    """The project's named colours: "Type.name" and, read inside that type, "name"; resolved when asked."""

    def __init__(self):
        self.exprs, self.cache = {}, {}

    def read(self, code):
        spans = scopes(code)
        for m in DECL.finditer(code):
            scope = owner(spans, m.start())
            key = f"{scope}.{m.group(1)}" if scope else m.group(1)
            self.exprs.setdefault(key, (statement(code, m.end()), scope))

    def named(self, name, scope, depth):
        for key in ([f"{scope}.{name}"] if scope else []) + [name]:
            if key in self.exprs:
                if key not in self.cache:
                    self.cache[key] = None  # a name that leads back to itself resolves to nothing
                    value, where = self.exprs[key]
                    self.cache[key] = self.resolve(value, where, None, depth + 1)
                return self.cache[key]
        return None

    def resolve(self, expr, scope=None, local=None, depth=0):
        """(light, dark) as RGB for a colour expression, or None."""
        raw = re.sub(r"\s+", " ", expr).strip()
        expr = raw.replace(" ", "")
        if depth > 8 or not expr:
            return None
        if local and expr in local:
            return self.resolve(local[expr], scope, None, depth + 1)
        m = re.fullmatch(r"UIColor ?\{ ?(?:(\w+) in )?(.*)\}", raw)
        if m:
            return self.themed(m.group(1) or "$0", m.group(2), scope, local, depth)
        m = re.fullmatch(r"(?:Color|AnyShapeStyle) ?\( ?(?:uiColor: ?)?(.+)\)", raw)
        if m and not re.match(r"(?:hex|light|red|\.sRGB)\b", m.group(1)):
            return self.resolve(m.group(1), scope, local, depth + 1)
        m = re.fullmatch(r"(?:Color|UIColor)?\.(white|black)", expr)
        if m:
            c = WHITE if m.group(1) == "white" else BLACK
            return (c, c)
        m = re.fullmatch(r"(?:Color|UIColor)\(hex:" + HEX + r"\)", expr)
        if m:
            return (hexed(m.group(1)),) * 2
        m = re.fullmatch(r"(?:Color|UIColor)\(light:" + HEX + r",dark:" + HEX + r"(?:,\w+:0x[0-9A-Fa-f]{6})*\)", expr)
        if m:
            return (hexed(m.group(1)), hexed(m.group(2)))
        m = re.fullmatch(r"(?:Color|UIColor)\((?:\.sRGB,)?red:([^,]+),green:([^,]+),blue:([^,)]+)(?:,(?:opacity|alpha):1(?:\.0)?)?\)", expr)
        if m:
            rgb = tuple(unit(v) for v in m.groups())
            return (rgb,) * 2 if None not in rgb else None
        if re.fullmatch(r"[A-Za-z_][\w.]*", expr):
            return self.named(expr, scope, depth)
        return None

    def themed(self, traits, body, scope, local, depth):
        """A UIColor closure that answers per theme: `traits.userInterfaceStyle == .dark ? a : b`."""
        t = re.fullmatch(r"(?:return )?\(?" + re.escape(traits) + r"\.userInterfaceStyle ?== ?\.(dark|light) ?\)? ?\?(.+)", body.strip())
        sides = split_top(t.group(2), ":") if t else []
        if len(sides) != 2:
            return None
        a, b = (self.resolve(x, scope, local, depth + 1) for x in sides)
        if not (a and b):
            return None
        return (b[0], a[1]) if t.group(1) == "dark" else (a[0], b[1])


def font_need(font):
    """The ratio a .font(…) needs, and the words for it; 4.5:1 when it can't be read."""
    font = re.sub(r"\s+", "", font or "")
    weight = next((w for w in BOLD if re.search(r"weight(?::|\()\.?" + w + r"\b", font)), "bold" if ".bold()" in font else None)
    m = re.search(r"\.system\(size:(\d+(?:\.\d+)?)", font)
    size = float(m.group(1)) if m else None
    if size is None:
        m = re.match(r"(?:Font)?\.(?:system\(\.)?(\w+)", font)
        size = SIZES.get(m.group(1)) if m else None
    if size is None:
        return NORMAL_TEXT, "text of unknown size"
    large = size >= LARGE_PT or (size >= LARGE_BOLD_PT and weight)
    return (LARGE_TEXT if large else NORMAL_TEXT), f"{size:g} pt{' ' + weight if weight else ''} text"


def luminance(c):
    def lin(v):
        v /= 255
        return v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4
    return 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2])


def ratio(a, b):
    hi, lo = sorted((luminance(a), luminance(b)), reverse=True)
    return (hi + 0.05) / (lo + 0.05)


def hex_of(c):
    return "#%02X%02X%02X" % c


def trailing(text, k):
    """The modifiers written after k in whitespace-free text: their names and arguments."""
    out = []
    while True:
        m = re.match(r"\.(\w+)", text[k:])
        if not m:
            return out
        k += m.end()
        args = ""
        if text[k:k + 1] == "(":
            args, k = group(text, k)
        out.append((m.group(1), args))


def hairline(mods):
    """Whether a fill's own frame makes it a line, not a ground."""
    for name, args in mods:
        m = re.fullmatch(r"(?:width|height):(\d+(?:\.\d+)?)", args) if name == "frame" else None
        if m and float(m.group(1)) <= HAIRLINE_PT:
            return True
    return False


def gradient(expr):
    m = re.match(r"(?:Linear|Radial|Angular|Elliptical)Gradient\((?:gradient:Gradient\()?colors:\[", expr)
    if not m:
        return []
    inner, _ = group(expr, m.end() - 1)
    return [c for c in split_top(inner, ",") if c]


def views(block):
    """The views a background block draws, one by one, stacks opened: whitespace-free text, so a view starts
    where a name follows a closing bracket."""
    out, depth, last = [], 0, 0
    for k, c in enumerate(block):
        if depth == 0 and k > last and c.isalpha() and block[k - 1] in ")}":
            out.append(block[last:k])
            last = k
        depth += c in "({["
        depth -= c in ")}]"
    out.append(block[last:])
    leaves = []
    for view in filter(None, out):
        stack = re.match(r"(?:VStack|HStack|ZStack|Group)(?:\([^(){}]*\))?\{", view)
        if stack:
            body, end = group(view, stack.end() - 1)
            leaves += views(body) if not hairline(trailing(view, end)) else []
        else:
            leaves.append(view)
    return leaves


def fills(block):
    """The colours a background's views fill with: `.fill(X)`, a gradient, a bare colour; a hairline (a view 2 pt
    thick or less, and what it holds) left out."""
    out = []
    for view in views(block):
        root = re.match(r"[A-Z]\w*(?:\([^()]*(?:\([^()]*\)[^()]*)*\))?", view)
        if root and hairline(trailing(view, root.end())):
            continue
        for m in re.finditer(r"\.fill\(", view):
            inner, _ = group(view, m.end() - 1)
            out += gradient(inner) or branches(inner)
        for m in re.finditer(r"(?:Linear|Radial|Angular|Elliptical)Gradient\(", view):
            if not view[:m.start()].endswith(".fill("):
                out += gradient(view[m.start():])
        bare = re.fullmatch(r"([A-Z]\w*(?:\.[a-z]\w*)+?)((?:\.\w+\([^()]*\))*)", view)
        if bare and all(n in LAYOUT for n, _ in trailing(bare.group(2), 0)):
            out.append(bare.group(1))
    return out


def grounds(mods):
    """The colour expressions the chain's first .background(…) puts under its text."""
    out = []
    # The first background is the one under the text; one after it sits behind a padding or a ring.
    for mod in [x for x in mods if x.startswith("background")][:1]:
        body, block = mod[len("background"):], ""
        if body.startswith("("):
            inner, k = group(body, 0)
            first = split_top(inner, ",")[0]
            if not first.startswith("alignment:"):
                out += gradient(first) or fills(first) if (".fill(" in first or "Gradient(" in first) else branches(first)
            block = body[k:]
        else:
            block = body
        if block.startswith("{"):
            out += fills(group(block, 0)[0])
    return out


def first_arg(mods, name):
    for mod in mods:
        if mod.startswith(name + "("):
            return split_top(group(mod, len(name))[0], ",")[0]
    return None


class Contrast:
    """The rule over a project: its palette and its ButtonStyles' constructions, then each file's pairs."""

    def __init__(self):
        self.palette, self.made, self.codes = Palette(), {}, []
        self.measured = self.unread = 0

    def read(self, path, code, line_of):
        """A file of the project: its colours, and each `Style(label: value)` it writes."""
        self.palette.read(code)
        self.codes.append((path, code, line_of))

    def styles_made(self, names):
        """Each construction of these ButtonStyles with labelled arguments, by name: (where, arguments)."""
        for name in names:
            if name in self.made:
                continue
            self.made[name] = []
            for path, code, line_of in self.codes:
                for m in re.finditer(r"(?<![\w.])" + name + r"\(", code):
                    over = {}
                    for part in split_top(group(code, m.end() - 1)[0], ","):
                        a = re.match(r"\s*(\w+)\s*:(.+)", part, re.S)
                        if a:
                            over[a.group(1)] = re.sub(r"\s+", "", a.group(2))
                    if over:
                        self.made[name].append((f"{path}:{line_of(code, m.start())}", over))

    def pair(self, fg, gs, font, scope, local):
        """What fails between a text's colours and its grounds, per theme; counts what it measured."""
        texts = gradient(fg) or branches(fg)
        colours = [self.palette.resolve(t, scope, local) for t in texts]
        ground, seen = [], set()
        for g in dict.fromkeys(gs):  # one ground per colour: both halves of a one-colour flap are one pair
            c = self.palette.resolve(g, scope, local)
            if c is None or c not in seen:
                ground.append((g, c))
                seen.add(c)
        if None in colours or not any(c for _, c in ground) or (len(texts) > 1 and len(ground) > 1):
            self.unread += 1
            return None
        need, size = font_need(local.get(font, font) if local and font else font)
        shown = lambda x: f"{x} ({local[x]})" if local and x in local else x  # noqa: E731
        bad = []
        for t, f in zip(texts, colours):
            for g, b in ground:
                if b is None:
                    self.unread += 1
                    continue
                self.measured += 1
                low = {theme: (ratio(f[i], b[i]), hex_of(f[i]), hex_of(b[i])) for theme, i in (("light", 0), ("dark", 1))}
                low = {theme: v for theme, v in low.items() if v[0] < need - 0.005}
                if not low:
                    continue
                if len(low) == 2 and low["light"] == low["dark"]:
                    low = {"both themes": low["light"]}
                bad += [f"{shown(t)} {ft} on {shown(g)} {gt} is {r:.2f}:1 in {theme if theme == 'both themes' else 'the ' + theme + ' theme'}"
                        for theme, (r, ft, gt) in low.items()]
        return f"{size} needs {need:g}:1: " + "; ".join(bad) if bad else None

    def audit(self, code, chain, line_of):
        """(line, message) for each text whose ground fails; a ButtonStyle once per way it is made."""
        spans, out = scopes(code), []
        styles = [(m.group(1), m.end() - 1, group(code, m.end() - 1)[1]) for m in STYLE.finditer(code)]
        self.styles_made([s[0] for s in styles])
        for at, mods in self.chains(code, chain):
            fg, gs = first_arg(mods, "foregroundStyle") or first_arg(mods, "foregroundColor"), grounds(mods)
            if fg is None or not gs:
                continue
            font, scope = first_arg(mods, "font"), owner(spans, at)
            style = next((s for s in styles if s[1] < at < s[2]), None)
            variants = [("", None)]
            if style:
                props = {m.group(1): re.sub(r"\s+", "", m.group(2)) for m in STORED.finditer(code[style[1]:style[2]])}
                variants = [(" with its defaults", props)] + [(f" as made at {where}", dict(props, **over)) for where, over in self.made[style[0]]]
            for how, local in variants:
                msg = self.pair(fg, gs, font, scope, local)
                if msg:
                    out.append((line_of(code, at), f"{style[0] + how + ': ' if style else ''}{msg}"))
        return out

    @staticmethod
    def chains(code, chain):
        """Each text root, and each stack of plain text, with the modifiers chained on it."""
        for m in TEXT_ROOT.finditer(code):
            k = group(code, m.end() - 1)[1] if code[m.end() - 1] == "(" else m.end()
            yield m.start(), chain(code, k)[0]
        for m in STACK_ROOT.finditer(code):
            body, k = group(code, m.end() - 1)
            if re.search(r"(?<![\w.])Text\s*\(", body) and not PLAIN_CONTENT.search(body):
                yield m.start(), chain(code, k)[0]
