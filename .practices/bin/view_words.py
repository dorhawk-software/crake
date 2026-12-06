"""check-views' rules on words and buttons (view-audit.py loads it): join, stack,
menu, back, load and tap. Each returns its findings as (line, rule, message);
view-audit.py documents each rule. Python 3, standard library only."""
import glob
import json
import os
import re

from view_read import BUTTON, IDENT, button_calls, button_end, calls, chain, container, judged, line_of, matching, skip_ws

TEXT = re.compile(r"(?<![\w.])Text\s*\(")
# A separator beside an ordinary space, where a line may break. Tied with no-break spaces
# (U+00A0) on both sides, it can't: that passes, the fix for a dot inside a sentence.
DOT = r"(?:·|\\u\{00B7\}|\\u\{b7\})"
JOIN = re.compile(r"[ \n](?:" + DOT + r"|\|)[ \n]|[ \n]" + DOT + r"|" + DOT + r"[ \n]", re.I)
ONE_LINE = re.compile(r"^lineLimit\(\s*1\s*[,)]|^fixedSize\(\s*\)|^fixedSize\(\s*horizontal\s*:\s*true")


def operand(code, k):
    """Past one operand of a +: a name or call, with its modifiers."""
    j = skip_ws(code, k)
    m = IDENT.match(code, j)
    if not m:
        if j < len(code) and code[j] == "(":
            return chain(code, matching(code, j, "(", ")"))[1]
        return j
    j = m.end()
    t = skip_ws(code, j)
    if t < len(code) and code[t] == "(":
        j = matching(code, t, "(", ")")
    return chain(code, j)[1]


def grouping(code, close):
    """Whether the ")" at close ends parentheses that group, not a call's arguments."""
    depth = 0
    for k in range(close, -1, -1):
        if code[k] == ")":
            depth += 1
        elif code[k] == "(":
            depth -= 1
            if depth == 0:
                # A call's "(" follows its callee on the same line; one that starts a line groups.
                b = k - 1
                while b >= 0 and code[b].isspace():
                    if code[b] == "\n":
                        return True
                    b -= 1
                return b < 0 or not (code[b].isalnum() or code[b] in "_?!])>")
    return False


def join_audit(text, code, lines):
    out = []
    for m in TEXT.finditer(code):
        open_at = m.end() - 1
        close = matching(code, open_at, "(", ")")
        # Only the first argument is what the Text shows (comment: and the rest aren't).
        depth, end = 0, close - 1
        for k in range(open_at + 1, close - 1):
            if code[k] in "([{":
                depth += 1
            elif code[k] in ")]}":
                depth -= 1
            elif code[k] == "," and depth == 0:
                end = k
                break
        # The Text's own string literals: their spans in the stripped code, read in the source.
        joined = None
        q = open_at
        while True:
            a = code.find('"', q, end)
            if a < 0:
                break
            b = code.find('"', a + 1, end)
            if b < 0:
                break
            if JOIN.search(text[a + 1:b]):
                joined = text[a + 1:b]
                break
            q = b + 1
        if joined is None:
            continue
        mods, k = chain(code, close)
        # A sum of Texts is one line: read on to its end, and out of the parentheses around it,
        # where .lineLimit goes ((Text(a) + Text(" · ") + Text(b)).lineLimit(1)). An operand's
        # own modifiers return Text (.bold, .foregroundStyle), never a line limit.
        while True:
            j = skip_ws(code, k)
            if j < len(code) and code[j] == "+" and code[j + 1:j + 2] != "=":
                k = operand(code, j + 1)
                continue
            if j < len(code) and code[j] == ")" and grouping(code, j):
                more, k = chain(code, j + 1)
                mods += more
                continue
            break
        if any(ONE_LINE.match(x) for x in mods):
            continue
        ln = line_of(code, m.start())
        shown = joined if len(joined) <= 60 else joined[:57] + "…"
        f = judged("join", lines, ln, f"Text(\"{shown}\") joins parts with a separator and may wrap: the dot can end one line or start the next.")
        if f:
            out.append(f)
    return out


def stack_audit(text, code, lines):
    out = []
    for m in BUTTON.finditer(code):
        mods, k = button_end(code, m.start())
        style = next((x for x in mods if x.startswith("buttonStyle(")), None)
        if not style:
            continue
        # What follows: only closing braces and #if blocks before another Button?
        j = skip_ws(code, k)
        while j < len(code):
            if code[j] == "}":
                j = skip_ws(code, j + 1)
            elif code.startswith("#if", j) or code.startswith("#endif", j) or code.startswith("#else", j):
                j = skip_ws(code, code.find("\n", j) if code.find("\n", j) > 0 else len(code))
            else:
                break
        n = BUTTON.match(code, j)
        if not n:
            continue
        mods2, _ = button_end(code, j)
        if next((x for x in mods2 if x.startswith("buttonStyle(")), None) != style:
            continue
        holder = container(code, m.start())
        if holder in ("HStack", "LazyHStack", "GridRow", "Form", "List", "Section", "ToolbarItem", "ToolbarItemGroup") or holder.startswith("Toolbar"):
            continue
        ln = line_of(code, j)
        f = judged("stack", lines, ln, f"two buttons in .{style}, one under the other with nothing between: they read as one button twice. Make them one block (rows rounded at its ends, a separator between) or put a word between.")
        if f:
            out.append(f)
    return out


MENU = re.compile(r"(?<![\w.])Menu\s*[({]")
PICKER = re.compile(r"(?<![\w.])Picker\s*\(")
WHEELISH = re.compile(r"^pickerStyle\(\s*\.(wheel|inline|segmented|palette|navigationLink)\b|^pickerStyle\(\s*(Wheel|Inline|Segmented|Palette|NavigationLink)PickerStyle")


def menu_audit(text, code, lines):
    out, menus = [], []
    for m in MENU.finditer(code):
        k = skip_ws(code, m.end() - 1)
        if code[k] == "(":
            k = skip_ws(code, matching(code, k, "(", ")"))
        if k >= len(code) or code[k] != "{":
            continue
        end = matching(code, k, "{", "}")
        menus.append((m.start(), end))
        if re.search(r"(?<![\w.])ForEach\s*[({]", code[k:end]):
            ln = line_of(code, m.start())
            f = judged("menu", lines, ln, "a Menu built from a ForEach: choices made from data (every quarter hour) scroll in a popover. Pick a time or a long list on a wheel (DatePicker, or Picker with .pickerStyle(.wheel)).")
            if f:
                out.append(f)
    for m in PICKER.finditer(code):
        if any(a <= m.start() < b for a, b in menus):
            continue
        k = matching(code, m.end() - 1, "(", ")")
        body_start, body_end = k, k
        while True:
            j = skip_ws(code, k)
            lab = re.match(r"\w+\s*:\s*\{", code[j:])
            if j < len(code) and code[j] == "{":
                body_end = k = matching(code, j, "{", "}")
            elif lab:
                k = matching(code, j + lab.end() - 1, "{", "}")
            else:
                break
        content = code[m.start():body_end]
        if not re.search(r"(?<![\w.])ForEach\s*[({]", content):
            continue
        mods, _ = chain(code, k)
        if any(WHEELISH.match(x) for x in mods):
            continue
        ln = line_of(code, m.start())
        f = judged("menu", lines, ln, "a Picker built from a ForEach, in its default menu style: choices made from data scroll in a popover. Give it .pickerStyle(.wheel), or use a DatePicker for a time.")
        if f:
            out.append(f)
    return out


EDGE = re.compile(r"startLocation\.x\s*<")


def swipe_body(code, at):
    """The block of the closure that reads the edge: the { … } opened before `at`."""
    depth = 0
    for k in range(at, -1, -1):
        if code[k] == "}":
            depth += 1
        elif code[k] == "{":
            if depth == 0:
                return k, matching(code, k, "{", "}")
            depth -= 1
    return 0, 0


def back_audit(text, code, lines, buttons):
    out = []
    for m in EDGE.finditer(code):
        start, end = swipe_body(code, m.start())
        done = calls(code[start:end])
        if not done or done & buttons:
            continue
        ln = line_of(code, m.start())
        f = judged("back", lines, ln, f"a swipe from the edge calls {', '.join(sorted(done))}, and no Button does: the gesture is the only way back.")
        if f:
            out.append(f)
    return out


LOADS = re.compile(r"^(load|fetch)(?=[A-Z])|^(load|fetch)$")
STRING = re.compile(r'"((?:[^"\\\n]|\\.)*)"')


def load_words():
    """The load and retry words of every language in copy-rules/, as check-ui reads them."""
    out = {"loadButtons": [], "retryWords": []}
    for path in sorted(glob.glob(os.path.join(os.path.dirname(os.path.abspath(__file__)), "copy-rules", "*.mjs"))):
        text = open(path, encoding="utf-8").read()
        for name in out:
            m = re.search(r"export const " + name + r" = (\[[^\]]*\])", text)
            out[name] += json.loads(m.group(1)) if m else []
    return out["loadButtons"], out["retryWords"]


LOAD_WORDS, RETRY_WORDS = load_words()


def asks_to_load(words):
    said = re.sub(r"\s+", " ", words.replace("\u00a0", " ")).strip().lower()
    return any(said == w or said.startswith(w + " ") for w in LOAD_WORDS) and not any(w in said for w in RETRY_WORDS)


def load_audit(text, code, lines, project):
    out = []
    for m in BUTTON.finditer(code):
        _, end = button_end(code, m.start())
        ln = line_of(code, m.start())
        said = [v for s in STRING.findall(text[m.start():end]) for v in project["catalog"].get(s, [s])]
        word = next((v for v in said if asks_to_load(v)), None)
        only = sorted(f for f in button_calls(code[m.start():end]) if LOADS.match(f) and f not in project["elsewhere"])
        what = f"the Button \"{word}\" asks the person to load" if word else f"a tap is the only caller of {only[0]}()" if only else None
        f = judged("load", lines, ln, f"{what}: the app loads it by itself.") if what else None
        if f:
            out.append(f)
    return out


FIELD = re.compile(r"(?<![\w.])(TextField|SecureField|TextEditor)\s*\(")
FOCUS = re.compile(r"@FocusState(?:<[^>]*>)?\s+(?:private\s+)?var\s+(\w+)")
ENDS = re.compile(r"\b(?:endEditing|resignFirstResponder)\b")


def ends_editing(code):
    """Whether a tap ends editing from here for the whole app."""
    return "UITapGestureRecognizer" in code and ENDS.search(code) is not None


def tap_audit(text, code, lines, ends):
    if ends:
        return []
    left = {name for name in FOCUS.findall(code) if re.search(r"\.onTapGesture\s*\{[^{}]*\b" + name + r"\s*=\s*(?:false|nil)\b", code)}
    if left:
        return []
    found = (judged("tap", lines, line_of(code, m.start()), f"a {m.group(1)} that a tap outside it doesn't leave: the cursor and the keyboard stay.")
             for m in FIELD.finditer(code))
    return [f for f in found if f]
