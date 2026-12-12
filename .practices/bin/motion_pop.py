"""check-motion's pop rule: a change you can see moves (ui/behaviour.md).

What appears, leaves or changes its look when a state flips takes a short
animation; nothing swaps in one frame. It reads three stacks:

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
GPUI_TWEEN = re.compile(r"\.value\(|\.progress\(|with_animation|\bTween\b")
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
    "rust": "drive it from a tween over 150 to 300 ms, eased out: keep a Tween (or GPUI's with_animation) that heads for the new value when the state flips, read it in the frame (.opacity(t.value(now))), and keep drawing while it moves.",
    "swift": "animate the change: set the flag inside withAnimation(.snappy) (or put .animation(.snappy, value: flag) on the view), and give a view that comes and goes a .transition(.opacity) or a move from its edge.",
    "js": "animate it: Reanimated's entering={FadeIn.duration(200)} and exiting={FadeOut.duration(150)} on what comes and goes, withTiming or withSpring in a useAnimatedStyle for a look, or LayoutAnimation.configureNext(LayoutAnimation.Presets.easeInEaseOut) before the state changes; on the web, a CSS transition or AnimatePresence.",
}


def language(path):
    ext = os.path.splitext(path)[1].lower()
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
    return motion_timing.blank(text, "swift" if lang == "rust" else lang)


def rust(code):
    """GPUI: (offset, what) for each style switched on a state, and each child shown on one."""
    if not GPUI_FILE.search(code):
        return []
    hits = []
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
        what = re.search(r"\|\s*(\w+)\s*\|\s*\1\s*\.\s*(" + GPUI_STYLE + r"|child|children)\s*\(", then)
        if not what or GPUI_TWEEN.search(args) or INSTANT.search(cond):
            continue
        kind = "shows a child" if what.group(2) in ("child", "children") else f"sets .{what.group(2)}()"
        hits.append((m.start(), f".when({' '.join(cond.split())[:60]}) {kind} in one frame"))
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


def audit(path, text, context):
    """The pop findings in one file: (line, "pop", message). context: the other Swift files, blanked."""
    lang = language(path)
    if lang is None:
        return []
    code = blanked(text, lang)
    hits = {"rust": lambda: rust(code), "swift": lambda: swift(code, context), "js": lambda: js(code)}[lang]()
    lines = text.split("\n")
    out = []
    for offset, what in sorted(hits):
        ln = line_of(code, offset)
        here = ALLOW.search(lines[ln - 1])
        above = ALLOW.search(lines[ln - 2]) if ln >= 2 and lines[ln - 2].lstrip().startswith("//") else None
        mark = here or above
        if mark is None:
            out.append((ln, "pop", f"{what}: it pops. Fix: {FIX[lang]}"))
        elif len(mark.group(1).split()) < 3:
            out.append((ln, "pop", f"marks an exception without its reason (\"practices-allow pop: {mark.group(1).strip()}\"): say why in three words or more."))
    return out
