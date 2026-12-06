"""check-views' rules on shapes and sizes (view-audit.py loads it): stripe,
stretch, ring, end, detent and hit. Each returns its findings as (line, rule,
message); view-audit.py documents each rule. Python 3, standard library only."""
import re

from view_read import BUTTON, button_end, button_label, chain, chain_root, judged, label_chain, line_of, matching, view_named

EDGED = re.compile(r"\.(overlay|background)\s*\(\s*alignment\s*:\s*\.(leading|trailing|top|bottom)\s*\)\s*\{")
SHAPE = re.compile(r"(?<![\w.])(Rectangle|RoundedRectangle|UnevenRoundedRectangle|Capsule|Color)\b|(?<![\w])\.fill\(")
THICK = {"leading": "width", "trailing": "width", "top": "height", "bottom": "height"}


def stripe_audit(text, code, lines):
    out = []
    for m in EDGED.finditer(code):
        start = m.end() - 1
        body = code[start:matching(code, start, "{", "}")]
        if not SHAPE.search(body):
            continue
        side = THICK[m.group(2)]
        size = re.search(r"\.frame\(\s*" + side + r"\s*:\s*(\d+(?:\.\d+)?)\s*[,)]", body)
        if not size or not 2 <= float(size.group(1)) <= 6:
            continue
        ln = line_of(code, m.start())
        f = judged("stripe", lines, ln, f"a {size.group(1)} pt shape along the box's {m.group(2)} edge, an accent stripe. Say it with the product's own sign (its badge or chip, an icon in the line), or the box's whole tone.")
        if f:
            out.append(f)
    return out


TOKEN_LABEL = re.compile(r"(?<![\w.])Label\s*\(\s*(?:\w+\.)*(?:token|\w+Token)\s*\)")
STRUCT = re.compile(r"(?<![\w.])struct\s+\w+[^{]*\{")
FIXED = re.compile(r"\.fixedSize\(\s*\)|\.fixedSize\([^)]*vertical\s*:\s*true")


def stretch_audit(text, code, lines):
    out = []
    structs = [(m.start(), matching(code, m.end() - 1, "{", "}")) for m in STRUCT.finditer(code)]
    for m in TOKEN_LABEL.finditer(code):
        mods, _ = chain(code, m.end())
        if any(x.startswith("labelStyle(.iconOnly") for x in mods):
            continue
        # The innermost struct that holds it: a Group around the switch may fix the height for both cases.
        holders = [(a, b) for a, b in structs if a <= m.start() < b]
        start, end = max(holders, default=(0, len(code)))
        if FIXED.search(code[start:end]):
            continue
        ln = line_of(code, m.start())
        label = re.sub(r"\s+", "", m.group(0))
        f = judged("stretch", lines, ln, f"{label} draws the app's name as the system does, taking all the height it's offered: its row stretches where there is height to spare.")
        if f:
            out.append(f)
    return out


# ring: a ground-coloured stroke over a filled shape of the same size. The fill's anti-aliased edge shows outside it.
FILLED = re.compile(r"\.background\s*\(")
SHAPE_NAME = re.compile(r"^(?:in:)?(Circle|Capsule|Ellipse|RoundedRectangle|\.circle|\.capsule|\.rect)\b")
GROUND = re.compile(r"(?i)(ground|background|page|canvas|backdrop)")
RING = re.compile(r"^overlay[({](?:alignment:[^,]*,)?(Circle|Capsule|Ellipse|RoundedRectangle|\.circle|\.capsule|\.rect)\b.*?\.(?:strokeBorder|stroke)\(([^,)]+)")


def shape_key(name):
    return name.lstrip(".").lower().replace("roundedrectangle", "rect")


def filled_shape(args):
    """The shape a .background fills: its `in:` shape, or the shape it starts with."""
    for part in reversed(args.split(",")) if "in:" in args else [args]:
        m = SHAPE_NAME.match(re.sub(r"\s+", "", part))
        if m:
            return shape_key(m.group(1))
    return None


def ring_audit(text, code, lines):
    found = []
    for m in FILLED.finditer(code):
        end = matching(code, m.end() - 1, "(", ")")
        shape = filled_shape(code[m.end():end - 1])
        if not shape:
            continue
        mods, _ = chain(code, end)
        for mod in mods:
            r = RING.match(mod)
            colour = r.group(2).split(".")[-1] if r else ""
            if r and shape_key(r.group(1)) == shape and (GROUND.search(colour) or colour == "systemBackground"):
                ln = line_of(code, m.start())
                found.append(judged("ring", lines, ln, f"fills a {shape} and draws a ring of `{r.group(2).strip()}` over it: the fill's edge shows outside the ring."))
    return [f for f in found if f]


# end: a scroll's last content ends with a space written here, per screen, as a number.
SCROLL = re.compile(r"(?<![\w.])(ScrollView|List)\s*(?:\([^()]*(?:\([^()]*\)[^()]*)*\))?\s*\{")
END_GAP = re.compile(r"(\.padding\(\s*\.bottom\s*,\s*(\d+(?:\.\d+)?)\s*\)|(?:Spacer\(\s*\)|Color\.clear)\s*\.frame\(\s*height\s*:\s*(\d+(?:\.\d+)?)\s*\))\s*$")
AFTER_GAP = re.compile(r"^(?:padding|contentMargins|safeAreaPadding)\(\.bottom,(\d+(?:\.\d+)?)[,)]")


def end_audit(text, code, lines):
    found = []
    for m in SCROLL.finditer(code):
        if m.group(1) == "List" and "(" in m.group(0):
            continue
        close = matching(code, m.end() - 1, "{", "}")
        g = END_GAP.search(code, m.end(), close - 1)
        if g:
            n = g.group(2) or g.group(3)
            found.append(judged("end", lines, line_of(code, g.start()), f"ends its {m.group(1)} with {n} pt written here: this screen's end sits its own distance above the tab bar."))
        for mod in chain(code, close)[0]:
            a = AFTER_GAP.match(mod)
            if a:
                found.append(judged("end", lines, line_of(code, close), f"gives its {m.group(1)} a bottom margin of {a.group(1)} pt written here: this screen's end sits its own distance above the tab bar."))
    return [f for f in found if f]


# detent: a sheet as tall as its content, with nothing in it that scrolls.
DETENT = re.compile(r"\.presentationDetents\s*\(")
SCROLLS = re.compile(r"(?<![\w.])(?:ScrollView(?!\s*\(\s*\.horizontal)|List|Form)\s*[({]|\.onScrollGeometryChange\b")
STACKS = re.compile(r"(?:VStack|LazyVStack|HStack|ZStack|Group|Grid|NavigationStack)\b")


def detent_audit(text, code, lines):
    found = []
    for m in DETENT.finditer(code):
        args = code[m.end() - 1:matching(code, m.end() - 1, "(", ")")]
        if not re.search(r"\.height\s*\(", args):
            continue
        held = code[chain_root(code, m.start()):m.start()]
        # A name or a view of this file (`sheet.presentationDetents`, `Sheet().presentationDetents`) is read where it's made.
        name = re.match(r"([A-Za-z_]\w*)\s*(?:\(\s*\))?\s*(?:\.|$)", held)
        own = view_named(code, name.group(1)) if name else None
        if SCROLLS.search(held) or (own and SCROLLS.search(own)):
            continue
        if own is None and not STACKS.match(held):
            continue  # made in another file, or a modifier's content: not read here
        found.append(judged("detent", lines, line_of(code, m.start()), "a sheet as tall as its content (.presentationDetents([.height(…)])) with nothing in it that scrolls: at the largest text sizes it runs past the screen, and its buttons can't be reached."))
    return [f for f in found if f]


# hit: a plain or borderless button framed larger than what its label draws, with no content shape.
PLAIN = re.compile(r"^buttonStyle\((?:\.plain|\.borderless|PlainButtonStyle\(\)|BorderlessButtonStyle\(\))\)$")
GROWS = re.compile(r"^frame\((?=.*(?:(?<![\w])(?:width|height|minWidth|minHeight):|max(?:Width|Height):\.infinity))")
DRAWN = re.compile(r"^(?:background|contentShape)[({]")
DRAWN_ROOT = re.compile(r"(?:Rectangle|RoundedRectangle|UnevenRoundedRectangle|Capsule|Circle|Ellipse|Color)\b")


def hit_audit(text, code, lines):
    found = []
    for m in BUTTON.finditer(code):
        mods, _ = button_end(code, m.start())
        if not any(PLAIN.match(x) for x in mods) or any(x.startswith("contentShape(") for x in mods):
            continue
        label = button_label(code, m.start())
        read = label_chain(label) if label else (None, [])
        if read is None:  # a label of several views is left to review (ui/visual-craft.md)
            continue
        root, inner = read
        drawn = bool(DRAWN_ROOT.match(root or "")) or "resizable()" in inner
        framed = None
        for i, mod in enumerate(inner):
            if GROWS.match(mod) and not drawn and "resizable()" not in inner[:i] \
                    and not any(DRAWN.match(x) for x in inner[i + 1:]):
                framed = mod
                break
        if framed is None and not drawn and not any(x.startswith("contentShape(") for x in inner):
            framed = next((x for x in mods if GROWS.match(x)), None)
        if framed:
            style = next(x for x in mods if PLAIN.match(x))
            found.append(judged("hit", lines, line_of(code, m.start()), f"a button in .{style} drawn in .{framed}: a plain or borderless button takes taps only on what its label draws, so the rest of that frame doesn't answer."))
    return [f for f in found if f]
