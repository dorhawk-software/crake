"""check-views' lone rule (view-audit.py loads it; ui/visual-craft.md, "A line that breaks stays one block"): a row
of chips broken onto two lines, one line's chips left at their natural width while the other line's span it.
Python 3, standard library only.

A VStack (a ViewThatFits fallback or an if's branch is one too) whose children hold, side by side, an HStack of two
or more chips and a single chip is read. A chip is a view with a .background: inline, or in a property or function of
the same file. It keeps its natural width unless a .frame(maxWidth: .infinity) comes before its background, and a
horizontal .fixedSize() after that frame takes it back. A row's item made in another file can't be read: it is
taken for a chip, and its width isn't judged. A row with a Spacer, or with an item that paints nothing (a bare
Text), isn't a row of chips. A stack that holds an if, a ForEach or a let isn't read.
"""
import collections
import re

from view_read import IDENT, chain, judged, line_of, matching, skip_ws, view_named

# A view a closure lists: where it starts, its name, its arguments and closure (None when it has none), its modifiers.
View = collections.namedtuple("View", "start root args body mods")
STACK = re.compile(r"(?<![\w.])(?:VStack|LazyVStack)\s*(?:\([^()]*(?:\([^()]*\)[^()]*)*\))?\s*\{")
ROW = ("HStack", "LazyHStack")
NOT_CHIPS = {"Spacer", "Divider", "Group", "VStack", "LazyVStack", "ZStack", "ViewThatFits", "ScrollView", "ForEach"}
# The keywords a closure of plain views never starts a line with.
NOT_VIEWS = {"if", "else", "for", "switch", "case", "let", "var", "guard", "label"}
# SwiftUI's own views: what they draw is their chain, at the call.
OWN = {"Text", "Image", "Label", "Button", "Link", "Toggle", "Circle", "Capsule", "Rectangle", "RoundedRectangle", "Color"}
PAINTED = re.compile(r"^background[({]")
FILLS = re.compile(r"^frame\(.*\bmaxWidth:\.infinity")
NATURAL = re.compile(r"^fixedSize\(\)$|^fixedSize\(horizontal:true")
DEPTH = 3


def views_in(code, a, b):
    """The views the code between a and b lists, in order; None when it holds anything else (an if, a ForEach, a let)."""
    out, k = [], a
    while True:
        k = skip_ws(code, k)
        while k < b and code[k] == ";":
            k = skip_ws(code, k + 1)
        if k >= b:
            return out
        m = IDENT.match(code, k)
        if not m or m.group(0) in NOT_VIEWS:
            return None
        if m.group(0) == "return":
            k = m.end()
            continue
        j, args, body = m.end(), None, None
        t = skip_ws(code, j)
        if t < b and code[t] == "(":
            j = matching(code, t, "(", ")")
            args = code[t + 1:j - 1]
        t = skip_ws(code, j)
        if t < b and code[t] == "{":
            j = matching(code, t, "{", "}")
            body = (t + 1, j - 1)
        mods, j = chain(code, j)
        out.append(View(k, m.group(0), args, body, mods))
        k = j


def drawn(code, view, depth=0):
    """A view's modifiers, with those of the property or function it names in this file first; None when what it
    draws isn't read here (a type or a name from another file)."""
    if view.root in OWN or view.body is not None:
        return view.mods
    if view.root[0].isupper():
        # A type of the app's: its call paints it, or it isn't read.
        return view.mods if any(PAINTED.match(x) for x in view.mods) else None
    own = view_named(code, view.root)
    inner = views_in(own, 1, len(own) - 1) if own and depth < DEPTH else None
    if not inner or len(inner) != 1:
        return None
    first = drawn(code, inner[0], depth + 1)
    return first + view.mods if first is not None else None


def natural(mods):
    """Whether a chip keeps its natural width: no infinite width before its background, or a horizontal fixedSize after."""
    paint = next(i for i, x in enumerate(mods) if PAINTED.match(x))
    fill = next((i for i, x in enumerate(mods[:paint]) if FILLS.match(x)), None)
    return fill is None or any(NATURAL.match(x) for x in mods[fill + 1:])


def chip(code, view):
    """A single view's modifiers when it is a chip (it paints a background), else None."""
    if view.root in NOT_CHIPS or view.root in ROW:
        return None
    mods = drawn(code, view)
    return mods if mods and any(PAINTED.match(x) for x in mods) else None


def row_items(code, view):
    """A row's items when it is an HStack of two or more chips, else None. An item made in another file is taken for a
    chip; one read here that paints nothing (a bare Text) isn't."""
    if view.root not in ROW or not view.body:
        return None
    items = views_in(code, *view.body)
    if not items or len(items) < 2 or any(v.root in NOT_CHIPS for v in items):
        return None
    for v in items:
        mods = drawn(code, v)
        if mods is not None and not any(PAINTED.match(x) for x in mods):
            return None
    return items


def name(code, view):
    """How the code names a view: `Counter.run` for a type's own maker, else its root."""
    after = view.start + len(view.root)
    if view.root[0].isupper() and view.args is None and code[after:after + 1] == "." and view.mods:
        return view.root + "." + IDENT.match(view.mods[0]).group(0)
    return view.root


def lone_audit(text, code, lines):
    found, said = [], set()
    for m in STACK.finditer(code):
        close = matching(code, m.end() - 1, "{", "}")
        kids = views_in(code, m.end(), close - 1)
        for a, b in zip(kids or [], (kids or [])[1:]):
            for row, single in ((a, b), (b, a)):
                items, mods = row_items(code, row), chip(code, single)
                if items is None or mods is None or single.start in said:
                    continue
                short = [name(code, v) for v in items if drawn(code, v) is not None and natural(drawn(code, v))]
                if not natural(mods) and not short:
                    continue
                said.add(single.start)
                what = (f"{name(code, single)} sits alone on its line at its natural width" if natural(mods)
                        else f"the row's {', '.join(short)} {'keeps its' if len(short) == 1 else 'keep their'} natural width")
                found.append(judged("lone", lines, line_of(code, single.start),
                                    f"{what}, beside a line of {len(items)} ({', '.join(name(code, v) for v in items)}): one line ends short of the other, its width left empty."))
    return [f for f in found if f]
