"""check-views' shared reading of SwiftUI code (view-audit.py loads it): a view's
modifier chain, where it starts, what holds it, a Button's label and calls, and
the practices-allow marks. Python 3, standard library only."""
import collections
import importlib.util
import os
import re

_spec = importlib.util.spec_from_file_location("motion_audit", os.path.join(os.path.dirname(os.path.abspath(__file__)), "motion-audit.py"))
_motion = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_motion)
strip, matching, line_of = _motion.strip, _motion.matching, _motion.line_of

ALLOW = {rule: re.compile(r"practices-allow\s+" + rule + r"\s*:\s*(.*)") for rule in ("join", "stack", "menu", "stripe", "back", "load", "stretch", "tap", "ring", "end", "detent", "hit", "contrast", "lone", "action", "palette", "shape")}


IDENT = re.compile(r"[A-Za-z_]\w*")
# A finding: its file, line, rule and what it says.
Finding = collections.namedtuple("Finding", "file line rule msg")


def allowed(rule, lines, ln):
    here = ALLOW[rule].search(lines[ln - 1]) if ln - 1 < len(lines) else None
    above = lines[ln - 2] if ln >= 2 else ""
    m = here or (ALLOW[rule].search(above) if above.lstrip().startswith("//") else None)
    return m.group(1).strip() if m else None


def judged(rule, lines, ln, finding):
    """The finding, an unreasoned mark, or None for a reasoned mark."""
    reason = allowed(rule, lines, ln)
    if reason is None:
        return (ln, rule, finding)
    if len(reason.split()) < 3:
        return (ln, rule, f"marks an exception without its reason (\"practices-allow {rule}: {reason}\"): say why in three words or more.")
    return None


def skip_ws(code, k):
    while k < len(code) and code[k].isspace():
        k += 1
    return k


def chain(code, k):
    """The modifiers after k (".a(…) .b { … }"), and the index past them."""
    mods = []
    while True:
        j = skip_ws(code, k)
        if code.startswith("#if", j):
            e = code.find("#endif", j)
            if e < 0:
                return mods, k
            inner, _ = chain(code, j + 3 + len(re.match(r"[^\n]*", code[j + 3:]).group(0)))
            mods += inner
            k = e + len("#endif")
            continue
        if j >= len(code) or code[j] != "." or not IDENT.match(code, j + 1):
            return mods, k
        m = IDENT.match(code, j + 1)
        start, j = m.start(), m.end()
        if j < len(code) and code[j] == "(":
            j = matching(code, j, "(", ")")
        t = skip_ws(code, j)
        if t < len(code) and code[t] == "{":
            j = matching(code, t, "{", "}")
        mods.append(re.sub(r"\s+", "", code[start:j]))
        k = j


BUTTON = re.compile(r"(?<![\w.])Button\s*[({]")
CONTAINER = re.compile(r"(VStack|LazyVStack|HStack|LazyHStack|ZStack|Grid|GridRow|Form|List|Section|ScrollView|Group|ViewThatFits|ToolbarItem\w*|var\s+body\s*:\s*some\s+View|\w+)\s*(?:\([^()]*(?:\([^()]*\)[^()]*)*\))?\s*$")


def button_end(code, k):
    """Past a Button's call: its arguments, trailing closures (label: too), then its modifiers."""
    k = skip_ws(code, k + len("Button"))
    if k < len(code) and code[k] == "(":
        k = matching(code, k, "(", ")")
    while True:
        j = skip_ws(code, k)
        m = re.match(r"\w+\s*:\s*\{", code[j:])
        if j < len(code) and code[j] == "{":
            k = matching(code, j, "{", "}")
        elif m:
            k = matching(code, j + m.end() - 1, "{", "}")
        else:
            break
    return chain(code, k)


def container(code, at):
    """The view that holds what starts at `at`: the nearest enclosing block that isn't an
    if, else, ForEach or closure argument, by the words before its brace."""
    depth = 0
    for k in range(at - 1, -1, -1):
        c = code[k]
        if c == "}":
            depth += 1
        elif c == "{":
            if depth:
                depth -= 1
                continue
            before = code[max(0, k - 200):k].rstrip()
            last = before.split("\n")[-1].strip()
            if re.search(r"(^|[\s}])(if|else|for|switch|case)\b|\bForEach\b|\bin$|label:$", last) or not last:
                continue
            m = re.search(r"([A-Za-z_]\w*)\s*(?:\(.*\))?\s*$", last)
            return m.group(1) if m else ""
    return ""


CALL = re.compile(r"(?<![\w.])((?:[A-Za-z_]\w*\.)*[A-Za-z_]\w*)\s*\(")
NOT_CALLS = {"if", "guard", "switch", "while", "for", "return", "abs", "min", "max", "withAnimation", "DragGesture"}


def calls(code):
    """The functions the code calls, by their last name: app.leave() and leave() are one."""
    return {m.group(1).split(".")[-1] for m in CALL.finditer(code)} - NOT_CALLS


def button_calls(code):
    """What the file's Buttons call: "action: back" and "{ back() }"."""
    names = set()
    for m in BUTTON.finditer(code):
        _, end = button_end(code, m.start())
        span = code[m.start():end]
        names |= calls(span)
        names |= {x.split(".")[-1] for x in re.findall(r"\baction\s*:\s*([A-Za-z_][\w.]*)", span)}
    return names


def back_over(code, j):
    """From a ")" or "}" at j, the index just before the bracket that opens it."""
    opener, depth = "(" if code[j] == ")" else "{", 0
    for i in range(j, -1, -1):
        depth += code[i] == code[j]
        depth -= code[i] == opener
        if depth == 0:
            return i - 1
    return -1


def chain_root(code, at):
    """Where the view starts that the modifier at `at` (its ".") is chained on: back over the
    modifiers before it, their arguments and closures (`label:` ones too), to the first name."""
    k = at
    while True:
        j = k - 1
        while j >= 0 and code[j].isspace():
            j -= 1
        start = j + 1
        while j >= 0 and code[j] in ")}":
            j = back_over(code, j)
            start = j + 1
            while j >= 0 and code[j].isspace():
                j -= 1
            label = re.search(r"\b\w+\s*:$", code[max(0, j - 40):j + 1])
            if label and code[j:j + 1] == ":" and code[start:start + 1] == "{":
                j -= len(label.group(0))
                while j >= 0 and code[j].isspace():
                    j -= 1
        end = j + 1
        while j >= 0 and (code[j].isalnum() or code[j] == "_"):
            j -= 1
        if j + 1 == end:
            return start
        if j >= 0 and code[j] == "#":
            # An #endif closes a block of modifiers: on, from its #if.
            k = code.rfind("#if", 0, j)
            if k < 0:
                return end
            continue
        if j >= 0 and code[j] == ".":
            k = j
            continue
        return j + 1


def view_named(code, name):
    """What a name stands for in this file: a property's or a function's body, or a struct's."""
    n = re.escape(name)
    m = re.search(r"\b(?:var\s+" + n + r"\s*:[^{=\n]*|func\s+" + n + r"\s*\([^)]*\)[^{\n]*|struct\s+" + n + r"\b[^{]*)\{", code)
    return code[m.end() - 1:matching(code, m.end() - 1, "{", "}")] if m else None


def button_label(code, k):
    """The code of a Button's label closure (`label: { }`, or the closure after `action:`), or None for a title."""
    k = skip_ws(code, k + len("Button"))
    args = ""
    if k < len(code) and code[k] == "(":
        end = matching(code, k, "(", ")")
        args = code[k:end]
        lab = re.search(r"\blabel\s*:\s*\{", args)
        if lab:
            return code[k + lab.end():matching(code, k + lab.end() - 1, "{", "}") - 1]
        k = end
    closures = []
    while True:
        j = skip_ws(code, k)
        named = re.match(r"(\w+)\s*:\s*\{", code[j:])
        if j < len(code) and code[j] == "{":
            k = matching(code, j, "{", "}")
            closures.append((None, code[j + 1:k - 1]))
        elif named:
            k = matching(code, j + named.end() - 1, "{", "}")
            closures.append((named.group(1), code[j + named.end():k - 1]))
        else:
            break
    labelled = [body for name, body in closures if name == "label"]
    if labelled:
        return labelled[0]
    return closures[0][1] if closures and re.search(r"\baction\s*:", args) else None


def label_chain(label):
    """The label's one view and its modifiers, or None when it holds more than one."""
    j = skip_ws(label, 0)
    m = IDENT.match(label, j)
    if not m:
        return None
    k = m.end()
    t = skip_ws(label, k)
    if t < len(label) and label[t] == "(":
        k = matching(label, t, "(", ")")
    t = skip_ws(label, k)
    if t < len(label) and label[t] == "{":
        k = matching(label, t, "{", "}")
    mods, k = chain(label, k)
    return (m.group(0), mods) if skip_ws(label, k) >= len(label) else None


def calls_elsewhere(code):
    """What the file calls outside its Buttons (a .task, an init, another function), its own declarations left out."""
    spans = [(m.start(), button_end(code, m.start())[1]) for m in BUTTON.finditer(code)]
    return {m.group(1).split(".")[-1] for m in CALL.finditer(code)
            if not code[:m.start()].rstrip().endswith("func") and not any(a <= m.start() < b for a, b in spans)}
