"""check-motion's pop rule: a change you can see moves (ui/behaviour.md).

What appears, leaves or changes its look when a state flips takes a short
animation; nothing swaps in one frame. It reads these stacks:

  - Compose visibility and background branches, CSS state selectors.
  - Rust with GPUI (a .rs file with a gpui:: path): a style switched on a
    condition, `.bg(if lifted { a } else { b })`, `.h(px(match ...))`, or
    set in `.when(cond, |el| el.bg(...))`, and a child shown by
    `.when(cond, |el| el.child(...))`, unless the value comes from a tween
    (`.value(`, `.progress(`) or `with_animation`.
  - SwiftUI: a view in a body shown by `if flag {` on a Bool @State or
    @Binding, with no `.transition(` on it, and a look switched by
    `flag ? a : b` in `.opacity`, `.frame`, `.offset`, `.background` and
    the like, unless the flag is set inside withAnimation (in any file) or
    an `.animation(_:value: flag)` follows it.
  - React Native and React (.tsx, .jsx, .ts, .js): an element shown by
    `{flag && <View>}` or `{flag ? <A/> : <B/>}` on a useState flag, and a
    style switched by `opacity: flag ? 1 : 0`, unless the element animates
    its own entry (`entering=`, `exiting=`, `layout=`, `Animated.`,
    `motion.`, `Moti`), the file uses `LayoutAnimation.configureNext` or
    `AnimatePresence`, or the flag drives an animation (`withTiming`,
    `withSpring`, `Animated.timing`, `Animated.spring`, `useAnimatedStyle`).

A selection and a press are left alone: they switch at once by their own
rules (ui/visual-craft.md, "A selection switches at once"; ui/behaviour.md,
"A press answers in the same frame"). A deliberate instant change is
marked on its line or the line above:
    // practices-allow pop: <the reason>

Why: on 11 Dec 2026 the owner of a GPUI app found five changes in one day
that swapped in a frame (a lifted row's tone, a pressed Done button, a row
marked done, a section closed, a row dropped into a folded group), each
found by eye in a walk, each fixed by a 200 to 280 ms fade or fold.
"""
import os
import re

import motion_timing

ALLOW = re.compile(r"practices-allow\s+pop\s*:\s*(.*)")
# Instant by their own rules: a selection, a press. Not a state that flips
# in view: the theme or the appearance (a live switch redraws, as a fresh
# start does), and a bare call with no arguments (the platform's, a
# setting read once).
INSTANT = re.compile(r"(?i)select|highlight|press|\bdark\b|\blight\b|theme|appearance|colou?r_?scheme"
                     r"|^\s*(?:if|match)?\s*!?\s*[\w:]+\(\)\s*$")

# GPUI's style methods whose value a state may switch.
GPUI_STYLE = (r"bg|background|opacity|text_color|border_color|h|w|min_h|max_h|min_w|max_w|size"
              r"|top|left|right|bottom|mt|mb|ml|mr|mx|my|pt|pb|pl|pr|px|py|p|m|gap|shadow")
GPUI_SWITCH = re.compile(r"\.(" + GPUI_STYLE + r")\(\s*(?:(?:px|relative|rems)\(\s*)?(if|match)\b")
GPUI_WHEN = re.compile(r"\.when\(")
DISCLOSURE = re.compile(r"(?<![a-z0-9])(?:open(?:ed)?|expand(?:ed)?|(?:un)?fold(?:ed)?|reveal(?:ed)?|collapsed|advanced)(?![a-z0-9])", re.I)
GPUI_TWEEN = re.compile(r"\.value\(|\.progress\(|with_animation|with_spring|\bTween\b")
GPUI_FILE = re.compile(r"\bgpui\w*::")

SWIFT_FLAG = re.compile(r"@(?:State|Binding)\s+(?:private\s+|fileprivate\s+)?var\s+(\w+)\s*(?::\s*Bool\s*)?(?:=\s*(?:true|false)\b|:\s*Bool\b)")
SWIFT_LOOK = (r"opacity|frame|offset|scaleEffect|rotationEffect|foregroundStyle|foregroundColor"
              r"|background|fill|padding|blur|tint")
SWIFT_VIEW = re.compile(r"\bsome\s+View\b")

JS_FLAG = re.compile(r"\bconst\s*\[\s*(\w+)\s*,\s*set\w*\s*\]\s*=\s*(?:React\.)?useState\b")
JS_LOOK = r"opacity|backgroundColor|color|borderColor|height|width|maxHeight|top|left|right|bottom|transform"
JS_SELF_ANIMATED = re.compile(r"^\s*<\s*(?:Animated\.|motion\.|Moti)|\b(?:entering|exiting|layout)\s*=")
JS_FILE_ANIMATES = re.compile(r"LayoutAnimation\.configureNext|AnimatePresence")
JS_DRIVES = re.compile(r"\b(?:withTiming|withSpring|useAnimatedStyle|Animated\.timing|Animated\.spring)\s*\(")

FIX = {
    "kotlin": "use AnimatedVisibility(visible = open) for content or animateColorAsState for the background. Keep the outgoing row until the fold ends.",
    "css": "transition the changed property on the resting selector (background-color 160ms ease-out, height 200ms ease-out). For display, fade opacity and defer hiding until exit. Respect prefers-reduced-motion.",
    "rust": "drive it from a tween over 150 to 300 ms, eased out: keep a Tween (or GPUI's with_animation) that heads for the new value when the state flips, read it in the frame (.opacity(t.value(now))), and keep drawing while it moves.",
    "swift": "animate the change: set the flag inside withAnimation(.snappy) (or put .animation(.snappy, value: flag) on the view), and give a view that comes and goes a .transition(.opacity) or a move from its edge.",
    "js": "animate it: Reanimated's entering={FadeIn.duration(200)} and exiting={FadeOut.duration(150)} on what comes and goes, withTiming or withSpring in a useAnimatedStyle for a look, or LayoutAnimation.configureNext(LayoutAnimation.Presets.easeInEaseOut) before the state changes; on the web, a CSS transition or AnimatePresence.",
}


def language(path):
    ext = os.path.splitext(path)[1].lower()
    if ext in (".css", ".scss"):
        return "css"
    if ext == ".kt":
        return "kotlin"
    if ext == ".rs":
        return "rust"
    if ext == ".swift":
        return "swift"
    if ext in (".ts", ".tsx", ".js", ".jsx"):
        return "js"
    return None


def matching(code, start, open_ch, close_ch):
    """The index just past the bracket that closes the one at start."""
    depth = 0
    for k in range(start, len(code)):
        if code[k] == open_ch:
            depth += 1
        elif code[k] == close_ch:
            depth -= 1
            if depth == 0:
                return k + 1
    return len(code)


def line_of(code, offset):
    return code.count("\n", 0, offset) + 1


def blanked(text, lang):
    """Comments and strings blanked; Rust's are read as Swift's (// and /* */, "...")."""
    return motion_timing.blank(text, "swift" if lang == "rust" else lang, line_comments=lang != "css")


def rust(code, source):
    """GPUI: (offset, what) for each style switched on a state, and each child shown on one."""
    if not GPUI_FILE.search(code):
        return []
    hits = []
    for m in re.finditer(r"\.(group_hover|hover)\s*\(", code):
        start = m.end() - 1
        args = code[start:matching(code, start, "(", ")")]
        style = re.search(r"\|\s*\w+\s*\|[\s{]*\w+\s*\.\s*(" + GPUI_STYLE + r")\s*\(", args)
        if style and not GPUI_TWEEN.search(args):
            hits.append((m.start(), f".{m[1]} switches .{style[1]}() in one frame; drive the tone from hover entry and exit"))
    for m in GPUI_SWITCH.finditer(code):
        arg_start = code.find("(", m.start() + 1)
        arg = code[arg_start:matching(code, arg_start, "(", ")")]
        head = arg[arg.find(m.group(2)):].split("{", 1)[0]
        if GPUI_TWEEN.search(arg) or INSTANT.search(head):
            continue
        hits.append((m.start(), f".{m.group(1)}() switches on \"{' '.join(head.split())[:60]}\" in one frame"))
    for m in GPUI_WHEN.finditer(code):
        args = code[m.end() - 1:matching(code, m.end() - 1, "(", ")")]
        cond, _, then = args[1:].partition(",")
        # A block often builds static platform chrome or a table separator.
        # Only infer interactive blocks from a disclosure or switch state.
        block = r"(?:\{\s*)?" if DISCLOSURE.search(cond) or re.fullmatch(
            r"\s*!?(?:self\.)?(?:on|checked|enabled|toggled)\s*", cond) else ""
        what = re.search(r"\|\s*(\w+)\s*\|\s*" + block + r"\1\s*\.\s*(" + GPUI_STYLE + r"|child|children)\s*\(", then)
        if not what or GPUI_TWEEN.search(args) or INSTANT.search(cond):
            continue
        kind = "shows a child" if what.group(2) in ("child", "children") else f"sets .{what.group(2)}()"
        detail = ""
        if kind == "shows a child" and DISCLOSURE.search(cond):
            detail = "; keep the row mounted through collapse, animate its height and reverse mid-fold from the current height"
        hits.append((m.start(), f".when({' '.join(cond.split())[:60]}) {kind} in one frame{detail}"))
    # Check only actual path expressions or a local fed to .path() in
    # this block. Read literals from source, never from comments.
    for m in re.finditer(r"(?:\.path\(\s*|\blet\s+(\w+)\s*=\s*)if\s+([^{};]+)\{", code):
        if INSTANT.search(m[2]) or not DISCLOSURE.search(m[2]):
            continue
        end = re.match(r'\s*"(\s*)"\s*\}\s*else\s*\{\s*"(\s*)"\s*\}', code[m.end():])
        if not end:
            continue
        stop = m.end() + end.end()
        if m[1] and not re.search(r"\.path\(\s*" + re.escape(m[1]) + r"\s*\)", code[stop:].split("}", 1)[0]):
            continue
        paths = [source[m.end()+end.start(i):m.end()+end.end(i)] for i in (1, 2)]
        signs = [re.search(r'(?:chevron|arrow)[-_](up|down|right|left)\.svg$', path) for path in paths]
        if all(signs) and signs[0][1] != signs[1][1]:
            hits.append((m.start(), "swaps the disclosure arrow in one frame; rotate one sign with the fold and reverse from its current angle"))
    return hits


def swift_animated(codes, flags):
    """The flags whose change something animates: set inside withAnimation, or .animation(_:value: flag)."""
    if not flags:
        return set()
    names = "|".join(sorted(flags))
    assign = re.compile(r"(?<![\w$])(?:self\.)?(" + names + r")\s*(?:=(?!=)|\.toggle\s*\()")
    out = set()
    for code in codes:
        for m in re.finditer(r"\bwithAnimation\b", code):
            k = code.find("{", m.end())
            if k >= 0:
                out.update(h.group(1) for h in assign.finditer(code[k:matching(code, k, "{", "}")]))
        out.update(re.findall(r"\.animation\s*\([^)]*\bvalue\s*:\s*(?:self\.|\$)?(" + names + r")\b", code))
    return out


def swift(code, context):
    """SwiftUI: (offset, what) for a view or a look switched on a Bool state nothing animates."""
    flags = {f for f in SWIFT_FLAG.findall(code) if not INSTANT.search(f)}
    if not flags:
        return []
    animated = swift_animated(context + [code], flags)
    live = sorted(flags - animated)
    if not live:
        return []
    names = "|".join(live)
    bodies = []
    for m in SWIFT_VIEW.finditer(code):
        k = code.find("{", m.end())
        if k >= 0 and not code[m.end():k].strip():
            bodies.append((k, matching(code, k, "{", "}")))
    hits = []
    for m in re.finditer(r"\bif\s+(!?\s*(?:self\.)?(" + names + r"))\s*\{", code):
        if not any(a < m.start() < b for a, b in bodies):
            continue
        k = code.find("{", m.start())
        if ".transition(" in code[k:matching(code, k, "{", "}")]:
            continue
        hits.append((m.start(), f"shows a view on \"{m.group(2)}\" in one frame"))
    look = re.compile(r"\.(" + SWIFT_LOOK + r")\s*\(([^()]|\([^()]*\))*?\b(?:self\.)?(" + names + r")\s*\?")
    for m in look.finditer(code):
        hits.append((m.start(), f".{m.group(1)} switches on \"{m.group(3)}\" in one frame"))
    return hits


def js(code):
    """React Native and React: (offset, what) for an element or a style switched on a useState flag."""
    flags = {f for f in JS_FLAG.findall(code) if not INSTANT.search(f)}
    if not flags or JS_FILE_ANIMATES.search(code):
        return []
    driven = set()
    for m in JS_DRIVES.finditer(code):
        k = m.end() - 1
        args = code[k:matching(code, k, "(", ")")]
        driven.update(f for f in flags if re.search(r"\b" + f + r"\b", args))
    for m in re.finditer(r"\buseAnimatedStyle\s*\(|\buseEffect\s*\(", code):
        k = m.end() - 1
        body = code[k:matching(code, k, "(", ")")]
        if JS_DRIVES.search(body) or "useAnimatedStyle" in m.group(0):
            driven.update(f for f in flags if re.search(r"\b" + f + r"\b", body))
    live = sorted(flags - driven)
    if not live:
        return []
    names = "|".join(live)
    hits = []
    for m in re.finditer(r"\{\s*!?\s*(" + names + r")\s*(?:&&|\?)\s*\(?\s*(?=<)", code):
        element = code[m.end():m.end() + 300].split(">", 1)[0]
        if JS_SELF_ANIMATED.search(element):
            continue
        hits.append((m.start(), f"shows an element on \"{m.group(1)}\" in one frame"))
    for m in re.finditer(r"\b(" + JS_LOOK + r")\s*:\s*!?\s*(" + names + r")\s*\?", code):
        hits.append((m.start(), f"style {m.group(1)} switches on \"{m.group(2)}\" in one frame"))
    return hits


def kotlin(code):
    """Only direct UI branches in a composable, not arbitrary business logic."""
    hits = []
    for fn in re.finditer(r"@Composable\s+(?:(?:private|internal|public|override|inline)\s+)*fun\s+[\w.]+\s*\(", code):
        end = matching(code, fn.end() - 1, "(", ")")
        start = re.match(r"\s*(?::\s*Unit\s*)?\{", code[end:])
        if not start:
            continue
        a = end + start.end()
        body = code[a:matching(code, a - 1, "{", "}") - 1]
        branch = r"\bif\s*\(\s*!?\s*(\w+(?:\.\w+)*)\s*\)"
        for m in re.finditer(branch + r"\s*\{?\s*([A-Z]\w*)\s*[(\{]", body):
            if INSTANT.search(m[1]) or m[2] in ("AnimatedVisibility", "AnimatedContent", "Crossfade"):
                continue
            prefix = body[:m.start()].rstrip()
            if prefix.endswith(("=", "(", ",", "return")):
                continue
            hits.append((a + m.start(), f"shows {m[2]} on {m[1]} in one frame"))
        for m in re.finditer(r"\.background\s*\(\s*(?:color\s*=\s*)?" + branch, body):
            if not INSTANT.search(m[1]):
                hits.append((a + m.start(), f"switches background on {m[1]} in one frame"))
    return hits


def css(code):
    """Pair a state with its resting selector. Leave media overrides and keyframes alone."""
    state = re.compile(r":hover\b|\.(?:is-)?(?:open|expanded|collapsed|visible|hidden|shown|revealed|lifted|busy|loading)\b|\[aria-expanded(?:=[^\]]*)?\]")
    blocks, motion = [], {}
    for name, around, start, own in motion_timing.css_blocks(code):
        if name.startswith("@") or any("keyframes" in p or re.search(r"prefers-reduced-motion\s*:\s*reduce", p) for p in around):
            continue
        decls = list(motion_timing.declarations(own, start))
        for selector in motion_timing.args_of(name):
            selector = selector.strip()
            if not selector or "(" in selector or ":active" in selector:
                continue
            blocks.append((selector, decls))
            props = motion.setdefault(selector, set())
            for prop, value, _ in decls:
                if prop not in ("transition", "transition-property", "animation", "animation-name") or value == "none":
                    continue
                if prop.startswith("animation") or value.startswith("var("):
                    props.add("all")
                else:
                    for part in motion_timing.args_of(value):
                        first = part.strip().split()
                        if first:
                            props.add("all" if re.match(r"[\d.]", first[0]) else first[0])
    hits = {}
    for selector, decls in blocks:
        base = state.sub("", selector)
        # A component sheet can inherit the resting transition from the
        # app shell. Require the resting rule here; the browser sees both.
        if not base or base == selector or base not in motion:
            continue
        animated = motion[selector] | motion.get(base, set())
        for prop, _, pos in decls:
            if prop not in ("display", "height", "max-height", "background", "background-color", "opacity"):
                continue
            matches = {"all", prop}
            if prop.startswith("background"):
                matches.update(("background", "background-color"))
            if prop == "display":
                matches.update(("opacity", "height", "max-height", "transform"))
            if not matches & animated:
                hits[pos] = f"{selector} switches {prop} in one frame"
    return list(hits.items())


def audit(path, text, context):
    """The pop findings in one file: (line, "pop", message). context: the other Swift files, blanked."""
    lang = language(path)
    if lang is None:
        return []
    code = blanked(text, lang)
    if lang == "rust":
        hits = rust(code, text)
    else:
        hits = swift(code, context) if lang == "swift" else {"js": js, "css": css, "kotlin": kotlin}[lang](code)
    lines = text.split("\n")
    out = []
    for offset, what in sorted(hits):
        ln = line_of(code, offset)
        here = ALLOW.search(lines[ln - 1])
        above = ALLOW.search(lines[ln - 2]) if ln >= 2 and lines[ln - 2].lstrip().startswith(("//", "/*")) else None
        mark = here or above
        if mark is None:
            out.append((ln, "pop", f"{what}: it pops. Fix: {FIX[lang]}"))
        elif len(mark.group(1).split("*/")[0].split()) < 3:
            out.append((ln, "pop", f"marks an exception without its reason (\"practices-allow pop: {mark.group(1).strip()}\"): say why in three words or more."))
    return out
