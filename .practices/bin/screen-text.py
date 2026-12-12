#!/usr/bin/env python3
"""screen-text's reading half (ui/visual-craft.md, "A screen says what it is about"): an XCUITest
hierarchy (XCUIApplication's debugDescription, as a UI test saves it) becomes the screen's text, the
words a cold reader is given: one line per thing on the screen, top to bottom, its kind and its words.

    screen-text.py HIERARCHY...         # each to stdout, a blank line between them
    screen-text.py --out DIR HIERARCHY  # DIR/<its name>.txt

A line is "kind: words": text, button, image, switch, field, link, slider, tab. A control (a
button, a switch…) is one line, its parts left out; a group whose parts are single characters (a
flip clock's digits, a counter) is its own label, once. Text the screen doesn't show (outside the
window) is left out, and a line the one before already said is said once. An image with no label is
"image: (no label)": a reader of the text can't see it, and nor can VoiceOver.

Why: on 8 Dec 2026 the owner asked whether cold reads could read a screen's text instead of its
picture: a picture costs about 4,700 tokens a read, its text about 750 (measured on 8 Dec 2026, sonnet), and a text's hash changes only
when the words do, not when a colour does.
"""
import os
import re
import sys

sys.dont_write_bytecode = True

NODE = re.compile(r"^(?P<indent>\s*)→?(?P<kind>[A-Za-z]+)(?: \([^)]*\))?, 0x[0-9a-f]+(?P<rest>.*)$")
FRAME = re.compile(r"\{\{(-?[\d.]+), (-?[\d.]+)\}, \{([\d.]+), ([\d.]+)\}\}")
# A value isn't escaped: "can't" stays as it is, so a value ends at a quote that ends the field.
FIELD = re.compile(r"(identifier|label|placeholderValue): '(.*?)'(?=, [a-zA-Z]+: |, (?:Selected|Disabled)\b| <|$)")
VALUE = re.compile(r", value: (.*?)(?: <AX|$)")
KINDS = {"StaticText": "text", "Button": "button", "Image": "image", "Switch": "switch", "Toggle": "switch",
         "TextField": "field", "SecureTextField": "field", "SearchField": "field", "TextView": "field",
         "Link": "link", "Slider": "slider", "Stepper": "stepper", "SegmentedControl": "tabs",
         "PageIndicator": "page dots", "ProgressIndicator": "progress", "Tab": "tab", "Picker": "picker",
         "DatePicker": "picker", "Other": "text", "Cell": "text"}
CONTROLS = {"button", "switch", "field", "link", "slider", "stepper", "tab", "picker"}
SHORT = 3
# What iOS adds to every scrolling view, not the screen's own words.
SYSTEM = re.compile(r"^(Vertical|Horizontal) scroll bar, \d+ pages?$")


class Node:
    def __init__(self, depth, kind, frame, label, value, placeholder, selected=False):
        self.depth, self.kind, self.frame, self.selected = depth, kind, frame, selected
        self.label, self.value, self.placeholder = label, value, placeholder
        self.children = []


# debugDescription's sections: "Attributes:", "Element subtree:" (the tree, its root marked "→"),
# "Path to element:" and "Query chain:", which name the application again. Read as a whole, the
# query chain's application replaced the tree: a real hierarchy gave no text (8 Dec 2026).
SECTION = re.compile(r"^[A-Z][A-Za-z ]*:")


def subtree(text):
    """The lines of the element subtree; all of them when there are no sections."""
    lines = text.split("\n")
    if "Element subtree:" not in lines:
        return lines
    start = lines.index("Element subtree:") + 1
    end = next((i for i in range(start, len(lines)) if SECTION.match(lines[i])), len(lines))
    return lines[start:end]


def parse(text):
    """The hierarchy's nodes as a tree; the root is the application."""
    root, stack = None, []
    for line in subtree(text):
        m = NODE.match(line)
        if not m:
            continue
        rest = m.group("rest")
        f = FRAME.search(rest)
        fields = dict(FIELD.findall(rest))
        v = VALUE.search(rest)
        label = fields.get("label", "").strip()
        node = Node(len(m.group("indent")) // 2, m.group("kind"), tuple(float(x) for x in f.groups()) if f else None,
                    "" if SYSTEM.match(label) else label, v.group(1).strip() if v else "", fields.get("placeholderValue", ""),
                    bool(re.search(r", Selected\b", rest)))
        while stack and stack[-1].depth >= node.depth:
            stack.pop()
        if stack:
            stack[-1].children.append(node)
        else:
            root = node
        stack.append(node)
    return root


def window_of(root):
    for child in root.children if root else []:
        if child.kind == "Window" and child.frame:
            return child.frame
    return None


def shown(node, window):
    if not node.frame or not window:
        return True
    x, y, w, h = node.frame
    wx, wy, ww, wh = window
    return w > 0 and h > 0 and x < wx + ww and x + w > wx and y < wy + wh and y + h > wy


def labelled(node, window):
    """The labelled things shown under a node, itself left out."""
    out = []
    for c in node.children:
        if shown(c, window) and c.label:
            out.append(c)
        out += labelled(c, window)
    return out


def line(node):
    kind = KINDS.get(node.kind, node.kind.lower())
    words = node.label or ("(no label)" if kind == "image" else "")
    if kind == "field" and not node.label and node.placeholder:
        words = f"(empty) {node.placeholder}"
    if node.selected and kind in CONTROLS:
        words += " (selected)"
    if kind == "switch" and node.value in ("0", "1"):
        words += " (on)" if node.value == "1" else " (off)"
    return f"{kind}: {words}" if words else ""


def lines(node, window):
    """The screen's lines under a node, in the hierarchy's order (the order the screen draws)."""
    out = []
    for c in node.children:
        if not shown(c, window):
            continue
        kind = KINDS.get(c.kind, c.kind.lower())
        inner = labelled(c, window)
        if kind in CONTROLS or (c.label and inner and all(len(i.label) <= SHORT for i in inner)):
            out.append(line(c))
        elif c.label and inner and all(i.kind == "Image" for i in inner):
            # A drawing named as a whole ("Your shrike, a fledgling, looking sad"), not by its parts (its tear).
            out.append(f"image: {c.label}")
        elif c.label and not inner and (c.kind in KINDS or kind == "image"):
            out.append(line(c))
        elif c.kind == "Image" and not c.label and not inner:
            out.append(line(c))
        else:
            out += lines(c, window)
    return out


def screen_text(text):
    root = parse(text)
    window = window_of(root)
    out = []
    for item in lines(root, window) if root else []:
        if item and (not out or out[-1] != item):
            out.append(item)
    return "\n".join(out) + "\n" if out else ""


def main(argv):
    out_dir = None
    if argv[:1] == ["--out"]:
        out_dir, argv = argv[1], argv[2:]
    if not argv:
        print("screen-text.py [--out DIR] HIERARCHY...", file=sys.stderr)
        return 2
    texts = []
    for path in argv:
        with open(path, encoding="utf-8") as f:
            text = screen_text(f.read())
        if not text:
            print(f"screen-text: {path} holds no XCUITest hierarchy with anything on screen (a line like "
                  f"\"StaticText, 0x…, {{{{x, y}}, {{w, h}}}}, label: '…'\"). Fix: save XCUIApplication's debugDescription "
                  f"while the screen shows.", file=sys.stderr)
            return 1
        if out_dir:
            os.makedirs(out_dir, exist_ok=True)
            with open(os.path.join(out_dir, os.path.splitext(os.path.basename(path))[0] + ".txt"), "w", encoding="utf-8") as f:
                f.write(text)
        else:
            texts.append(text)
    if texts:
        print("\n".join(texts), end="")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
