"""A project's DESIGN.md, read as Google's DESIGN.md format writes it (github.com/google-labs-code/design.md,
docs/spec.md, version alpha): YAML front matter holding the tokens, then "## " sections of prose. check-design,
check-views and check-ui (through --boards, its JSON) use it. Python 3, standard library only: the front matter is
read as the subset of YAML the format uses (nested maps of scalars, block scalars, flow maps and lists, a list under
omitted:), not as all of YAML.

  design_md.py --boards DESIGN.md   # {"action", "tokens", "roles"} for check-ui, as JSON; null with none declared"""
import difflib
import json
import re
import sys

KEYS = ("version", "name", "description", "omitted", "colors", "typography", "rounded", "spacing", "motion", "components")
GROUPS = ("colors", "typography", "rounded", "spacing", "motion")
# A typography or motion token is a map of these; any other map in those groups is a group of tokens.
LEAF_PROPS = {"typography": {"fontFamily", "fontSize", "fontWeight", "lineHeight", "letterSpacing", "fontFeature", "fontVariation"},
              "motion": {"duration", "delay", "timingFunction"}}
# The body's sections, in Google's order, each with the names it also goes by; the kit adds Known gaps, last.
SECTIONS = (("overview", ("overview", "brand & style")), ("colors", ("colors",)), ("typography", ("typography",)),
            ("layout", ("layout", "layout & spacing")), ("elevation", ("elevation & depth", "elevation")),
            ("shapes", ("shapes",)), ("motion", ("motion & micro-interactions", "motion & micro-interaction", "motion")),
            ("voice", ("voice & content strategy",)), ("components", ("components",)),
            ("dos", ("do's and don'ts", "dos and don'ts")), ("gaps", ("known gaps",)))
ORDER = "Overview, Colors, Typography, Layout, Elevation & Depth, Shapes, Motion, Voice & Content Strategy, Components, Do's and Don'ts, Known gaps"
DIMENSION = re.compile(r"^-?\d+(?:\.\d+)?(px|em|rem|pt|dp)$")
REF = re.compile(r"\{([A-Za-z][\w.-]*)\}")
CSS_COLOR = re.compile(r"^(#[0-9A-Fa-f]{3,8}|(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color|color-mix)\(.*\)|[a-zA-Z]+)$")
PILL = 999  # a radius this big is a pill, the format's "full"
REM = 16  # px in a rem or an em, as a browser's default: check-ui's boards measure the same
BLOCK = re.compile(r"^[|>][+-]?\d*$")  # a block scalar's indicator: description: |


def rgb(value):
    """A colour value as (r, g, b), or None when the kit doesn't read its kind (hsl, oklch, a name but two)."""
    v = (value or "").strip()
    m = re.fullmatch(r"#([0-9A-Fa-f]{3}|[0-9A-Fa-f]{6}|[0-9A-Fa-f]{8})", v)
    if m:
        h = m.group(1)
        h = "".join(c * 2 for c in h) if len(h) == 3 else h[:6]
        return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16))
    m = re.fullmatch(r"rgba?\(\s*(\d+)[\s,]+(\d+)[\s,]+(\d+)\s*(?:[,/]\s*[\d.]+%?\s*)?\)", v)
    if m:
        return tuple(int(x) for x in m.groups())
    return {"white": (255, 255, 255), "black": (0, 0, 0)}.get(v.lower())


def hex_of(c):
    return "#%02X%02X%02X" % c


def chromatic(c):
    """Whether a colour has a hue (not a grey, black or white): the HSV chroma ui-audit's ink rule uses."""
    return (max(c) - min(c)) / 255 >= 0.12


class Design:
    """DESIGN.md: its tokens by dot path, each with its line, and its sections; errors as (line, message)."""

    def __init__(self, path):
        self.path, self.tree, self.lines, self.errors = path, {}, {}, []
        self.sections, self.text, self.unreadable, self.raw, self.body_from = [], "", None, [], 0
        try:
            self.text = open(path, encoding="utf-8-sig").read()
        except (OSError, UnicodeDecodeError) as e:
            self.unreadable = f"can't be read: {e}"
            return
        self.raw = self.text.split("\n")
        m = re.match(r"---\n(.*?)\n---[ \t]*(?:\n|$)", self.text, re.S)
        if not m:
            self.errors.append((1, "has no front matter: the tokens go between two --- lines at its top (Google's format)."))
            self.body_from = 0
        else:
            try:
                self.front(m.group(1).split("\n"))
            except (KeyError, TypeError, ValueError, IndexError) as e:
                # A form of YAML this reader doesn't follow: never a pass, never a traceback.
                self.unreadable = f"has a front matter this reader can't follow ({type(e).__name__}: {e}); write it as the kit's template does"
            self.body_from = m.group(0).count("\n")
        self.read_sections()

    def front(self, rows):
        """The front matter's nested maps, by indentation; each key's line kept by its dot path."""
        stack = [(-1, self.tree, "", None, None)]
        block = None  # (indent of its key, parent, key) while a block scalar's lines are read
        for i, row in enumerate(rows):
            ln = i + 2
            indent = len(row) - len(row.lstrip(" "))
            if block and (not row.strip() or indent > block[0]):
                parent, key = block[1], block[2]
                parent[key] = (parent[key] + "\n" + row.strip()).strip()
                continue
            block = None
            if not row.strip() or row.lstrip().startswith("#"):
                continue
            while stack[-1][0] >= indent:
                stack.pop()
            _, node, path, parent, pkey = stack[-1]
            item = re.match(r"^\s*-\s*(.*)$", row)
            if item:
                if isinstance(node, dict) and not node and parent is not None:
                    node = parent[pkey] = []
                    stack[-1] = (stack[-1][0], node, path, parent, pkey)
                if isinstance(node, list):
                    node.append(scalar(item.group(1))[0])
                continue
            kv = re.match(r"^\s*([^:#]+?)\s*:(?:\s+(.*))?$", row)
            if not kv or not isinstance(node, dict):
                self.errors.append((ln, f"line \"{row.strip()}\" isn't a key: value pair the format reads."))
                continue
            key, rest = kv.group(1).strip().strip("\"'"), (kv.group(2) or "").strip()
            full = f"{path}.{key}" if path else key
            if key in node:
                self.errors.append((ln, f"{full} is declared twice; the format allows each key once."))
            self.lines[full] = ln
            if rest == "":
                node[key] = {}
                stack.append((indent, node[key], full, node, key))
                continue
            if BLOCK.match(rest):
                node[key], block = "", (indent, node, key)
                continue
            if rest[:1] in "{[":
                node[key] = flow(rest)
                self.flow_lines(node[key], full, ln)
                continue
            value, bare_hash = scalar(rest)
            if bare_hash:
                self.errors.append((ln, f"{full}'s value starts with an unquoted #, which YAML reads as a comment (no value): quote it, \"{rest.split()[0]}\"."))
            node[key] = value

    def flow_lines(self, value, path, ln):
        """Every key of a flow map takes its line: {primary: "#2B4C7E", ink: "#1F2328"} on one line."""
        for k, v in (value.items() if isinstance(value, dict) else []):
            self.lines[f"{path}.{k}"] = ln
            self.flow_lines(v, f"{path}.{k}", ln)

    def read_sections(self):
        fenced = False
        for i in range(self.body_from, len(self.raw)):
            line = self.raw[i]
            if line.startswith("```"):
                fenced = not fenced
            elif not fenced and line.startswith("## "):
                self.sections.append((i + 1, line[3:].strip()))

    def tokens(self, group):
        """{dot path: (value, line)} for a group's tokens: a colour, a dimension, or a typography or motion map."""
        out = {}

        def walk(node, path):
            for k, v in node.items():
                p = f"{path}.{k}"
                leaf = not isinstance(v, dict) or (group in LEAF_PROPS and set(v) & LEAF_PROPS[group])
                if leaf:
                    out[p] = (v, self.lines.get(p, 1))
                else:
                    walk(v, p)
        node = self.tree.get(group)
        if isinstance(node, dict):
            walk(node, group)
        return out

    def colors(self):
        """{dot path: ((r, g, b) or None, line)}: every colour token, a {colors.x} reference followed."""
        out = {}
        for p, (v, ln) in self.tokens("colors").items():
            v = resolve(self, v)
            out[p] = (rgb(v) if isinstance(v, str) else None, ln)
        return out

    def action(self):
        """The action colour's tokens: colors.primary and its variants (primary-dark, light.primary), never on-primary."""
        return {p: c for p, (c, _) in self.colors().items() if c and re.fullmatch(r"primary(?:-[\w-]+)?", p.split(".")[-1])}

    def radius(self, role):
        """A role's radius from rounded:, in points (a pill at 999 or more), or None when undeclared or unread."""
        for p, (v, _) in self.tokens("rounded").items():
            if p.split(".")[-1] == role:
                v = resolve(self, v)
                if isinstance(v, str) and v.strip() == "full":
                    return float(PILL)
                m = DIMENSION.match(v.strip()) if isinstance(v, str) else None
                if m:
                    n = float(re.match(r"-?\d+(?:\.\d+)?", v.strip()).group(0))
                    return n * REM if m.group(1) in ("rem", "em") else n
        return None

    def roles(self):
        """{role: radius} for every rounded: token: the roles a radius is declared for."""
        return {p.split(".")[-1]: self.radius(p.split(".")[-1]) for p in self.tokens("rounded")}


def scalar(text):
    """A YAML scalar: quotes taken off, a trailing comment dropped. Also whether it was an unquoted #, a comment."""
    t = text.strip()
    if t[:1] in "\"'":
        q = t[0]
        end = t.find(q, 1)
        return (t[1:end] if end > 0 else t[1:]), False
    if t.startswith("#"):
        return "", True
    return re.sub(r"\s+#.*$", "", t).strip(), False


def flow(text):
    """A flow map or list ({a: 1, b: {c: "#fff"}}, [x, y]), as YAML writes it on one line."""
    t = text.strip()
    if t[:1] not in "{[" or t[-1:] not in "}]":
        raise ValueError(f"`{t}` opens a flow map or list it doesn't close on its line")
    parts, depth, quote, last = [], 0, None, 1
    for k, c in enumerate(t[1:-1], start=1):
        if quote:
            quote = None if c == quote else quote
        elif c in "\"'":
            quote = c
        elif c in "{[":
            depth += 1
        elif c in "}]":
            depth -= 1
        elif c == "," and not depth:
            parts.append(t[last:k])
            last = k + 1
    parts = [p.strip() for p in parts + [t[last:-1]] if p.strip()]
    if t[0] == "[":
        return [flow(p) if p[:1] in "{[" else scalar(p)[0] for p in parts]
    out = {}
    for p in parts:
        key, sep, value = p.partition(":")
        if not sep:
            raise ValueError(f"`{p}` in a flow map isn't key: value")
        value = value.strip()
        out[key.strip().strip("\"'")] = flow(value) if value[:1] in "{[" else scalar(value)[0]
    return out


def resolve(design, value, depth=0):
    """A {group.token} reference followed to its value, as far as it leads."""
    m = REF.fullmatch(value.strip()) if isinstance(value, str) else None
    if not m or depth > 8:
        return value
    node = design.tree
    for part in m.group(1).split("."):
        if not isinstance(node, dict) or part not in node:
            return None
        node = node[part]
    return resolve(design, node, depth + 1)


def section_key(title):
    t = title.lower().replace("’", "'")
    t = re.sub(r"^\d+\.\s*", "", t).strip()
    return next((k for k, names in SECTIONS if t in names), None)


def format_findings(d):
    """(line, message) for every part of Google's format the file breaks, and the kit's two additions."""
    out = list(d.errors)
    if d.unreadable:
        return [(1, d.unreadable)]
    if not d.tree and not d.errors:
        out.append((1, "has an empty front matter: declare name: and the tokens (colors:, rounded:, spacing:, typography:)."))
    if d.tree and not d.tree.get("name"):
        out.append((1, "has no name: in its front matter (Google's format requires one)."))
    for key in d.tree:
        if key not in KEYS:
            near = difflib.get_close_matches(key, KEYS, n=1)
            hint = f" Did you mean {near[0]}:?" if near else f" The format's keys: {', '.join(KEYS)}."
            out.append((d.lines.get(key, 1), f"{key}: isn't a key of the format, so no tool reads its tokens.{hint}"))
    for path, (value, ln) in d.tokens("colors").items():
        if not isinstance(value, str) or not (CSS_COLOR.match(value.strip()) or REF.fullmatch(value.strip())):
            out.append((ln, f"{path} is \"{value}\", not a colour (hex is best: \"#2B4C7E\")."))
    for group in ("rounded", "spacing"):
        for path, (value, ln) in d.tokens(group).items():
            v = value.strip() if isinstance(value, str) else ""
            ok = DIMENSION.match(v) or REF.fullmatch(v) or (group == "rounded" and v == "full") or (group == "spacing" and re.fullmatch(r"-?\d+(?:\.\d+)?", v))
            if not ok:
                out.append((ln, f"{path} is \"{value}\", not a dimension (a number in px, em or rem; pt or dp for a native app)."))
    out += ref_findings(d)
    if d.tokens("colors") and not d.action():
        out.append((d.lines.get("colors", 1), "colors: has no primary: name the action colour primary (Google's format asks for one)."))
    seen, order = {}, [k for k, _ in SECTIONS]
    last = -1
    for ln, title in d.sections:
        if title.lower() in seen:
            out.append((ln, f"\"## {title}\" is a second section of that name (first at line {seen[title.lower()]})."))
            continue
        seen[title.lower()] = ln
        k = section_key(title)
        if k is None:
            continue
        if order.index(k) < last:
            out.append((ln, f"\"## {title}\" comes after a section the format puts later: {ORDER}, in that order."))
        last = max(last, order.index(k))
    keys = {section_key(t) for _, t in d.sections}
    if "dos" not in keys and not d.tokens("colors"):
        out.append((len(d.raw) if d.text else 1, "has no \"## Do's and Don'ts\" section: each colour token gets a Do and a Don't there."))
    if "gaps" not in keys:
        out.append((len(d.raw) if d.text else 1, "has no \"## Known gaps\" section: say what the design doesn't settle yet, or \"None.\""))
    out += do_findings(d, "dos" in keys)
    return out


def ref_findings(d):
    out = []

    def walk(node, path):
        for k, v in (node.items() if isinstance(node, dict) else []):
            p = f"{path}.{k}" if path else k
            if isinstance(v, dict):
                walk(v, p)
            elif isinstance(v, str):
                for m in REF.finditer(v):
                    target = d.tree
                    for part in m.group(1).split("."):
                        target = target.get(part) if isinstance(target, dict) else None
                    if target is None:
                        out.append((d.lines.get(p, 1), f"{p} refers to {{{m.group(1)}}}, which no token is."))
                    elif isinstance(target, dict) and not p.startswith("components.") and not (
                            m.group(1).split(".")[0] in LEAF_PROPS and set(target) & LEAF_PROPS[m.group(1).split(".")[0]]):
                        out.append((d.lines.get(p, 1), f"{p} refers to {{{m.group(1)}}}, a group; outside components a reference names one token."))
    walk(d.tree, "")
    return out


def do_lines(d):
    """The Do's and Don'ts section's lines, each as ("do" | "dont", text): by a "### Do" or "### Don't" heading
    over them, or by the word the line starts with."""
    out, inside, kind = [], False, None
    for i in range(d.body_from, len(d.raw)):
        line = d.raw[i]
        if line.startswith("## "):
            inside = section_key(line[3:]) == "dos"
            kind = None
            continue
        if not inside:
            continue
        if line.startswith("### "):
            h = line[4:].strip().lower().replace("’", "'")
            kind = "dont" if h.startswith("don't") or h.startswith("dont") else "do" if h.startswith("do") else None
            continue
        words = re.sub(r"^[\s*>-]*(?:\*\*|__)?", "", line).lower().replace("’", "'")
        own = "dont" if re.match(r"(don't|do not|never)\b", words) else "do" if re.match(r"(do|always)\b", words) else None
        if own or (kind and line.strip()):
            out.append((own or kind, line))
    return out


def do_findings(d, has_section):
    """A colour token no Do line or no Don't line names, in backticks (`chestnut` or `colors.chestnut`). Colours
    only: a colour is misused in ways a type size or a spacing isn't (the owner, 5 Dec 2026, after 31 such
    findings on an iOS app, 18 of them on type, spacing and radii). With no section yet, each colour token is
    its own finding all the same: a ratchet then falls as lines are written, never rises when the heading is."""
    lines = do_lines(d) if has_section else []
    where = "in Do's and Don'ts" if has_section else "(there is no \"## Do's and Don'ts\" section yet)"
    out = []
    for group in ("colors",):
        for path, (_, ln) in d.tokens(group).items():
            short = path.split(".", 1)[1]
            names = {f"`{path}`", f"`{short}`", f"`{path.split('.')[-1]}`"}
            missing = [k for k in ("do", "dont") if not any(kind == k and any(n in text for n in names) for kind, text in lines)]
            if missing:
                word = "Do line and no Don't line" if len(missing) == 2 else "Do line" if missing[0] == "do" else "Don't line"
                out.append((ln, f"{path} has no {word} naming it (`{short}`) {where}."))
    return out


def boards(path):
    """What check-ui measures boards against: the action colours, every colour token, each role's radius."""
    d = Design(path)
    if d.unreadable:
        return None
    tokens = [c for c, _ in d.colors().values() if c]
    roles = {k: v for k, v in d.roles().items() if v is not None}
    if not tokens and not roles:
        return None
    return {"action": [list(c) for c in d.action().values()], "tokens": [list(c) for c in tokens], "roles": roles}


if __name__ == "__main__":
    if sys.argv[1:2] != ["--boards"] or len(sys.argv) != 3:
        print("usage: design_md.py --boards DESIGN.md", file=sys.stderr)
        sys.exit(2)
    print(json.dumps(boards(sys.argv[2])))
