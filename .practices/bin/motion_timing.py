"""check-motion's reading of how interface motion moves (ui/behaviour.md), in Swift, Kotlin (Compose),
TypeScript and JavaScript (React Native, the web) and CSS:

  - ease: motion starts fast and lands soft. A linear curve on interface motion: SwiftUI's .linear in
    withAnimation(...) or .animation(...), UIKit's .curveLinear; Compose's LinearEasing; React Native's
    Easing.linear; a CSS transition or animation timed linear.
  - enter: nothing enters from scale 0. A start under ENTER_MIN_SCALE: SwiftUI's .transition(.scale) or
    .scale(scale:) and a .scaleEffect switched to 0; Compose's scaleIn(); Reanimated's ZoomIn; a CSS scale() in
    a keyframe's from, in @starting-style, or at rest under a transition.
  - duration: interface transitions stay under about 300 ms. A written duration over MOTION_MAX_MS: SwiftUI's
    timed curves, UIKit's withDuration, Compose's tween and keyframes, React Native's timing, CSS durations.
  - press: a press answers in the same frame. A press state (SwiftUI's configuration.isPressed, Compose's
    collectIsPressedAsState) animated with a delay or a curve over PRESS_MAX_MS.

Continuous motion (a spinner, a progress bar, a ticker) may move at one speed and take its time. A repeated
animation is read as continuous and left alone: repeatForever or repeatCount, infiniteRepeatable or repeatable,
Animated.loop or withRepeat, a CSS animation that runs more than once. Any other is marked on its line or the comment lines
just above it, with a reason of three words or more:
    // practices-allow continuous: the ticker scrolls at one speed
and another deliberate one with its rule's name: practices-allow ease: <the reason>.

    audit(path, text) -> [(line, rule, message)]
"""
import os
import re

# A number as code writes it: 300, 0.3, .3.
NUM = r"(\d+(?:\.\d+)?|\.\d+)"
SOURCES = {".swift": "swift", ".kt": "kotlin", ".kts": "kotlin", ".ts": "js", ".tsx": "js", ".js": "js",
           ".jsx": "js", ".mjs": "js", ".css": "css", ".scss": "css"}
MARK = re.compile(r"practices-allow\s+([\w-]+)\s*:\s*(.*?)\s*(?:\*/\s*)?$")
COMMENT_LINE = re.compile(r"\s*(?://|/\*|\*)")
# The rules a continuous motion's mark covers: its curve and its length.
CONTINUOUS = ("ease", "duration")
# An entering view starts at about 0.97 with a fade; under 0.9 it reads as growing out of nothing.
ENTER_MIN_SCALE = 0.9
# A scale this small is nothing: a view that switches to it (a press squeezing to 0.92 doesn't) enters from 0.
NOTHING = 0.01
# Interface transitions stay at or under 300 ms: the place rule's "under about 300 ms", Compose's default
# tween (AnimationConstants.DefaultDurationMillis) and Material's standard transition (medium2) are 300 ms.
MOTION_MAX_MS = 300
# A press shows in the frame it happens: its look may ease in over at most 150 ms, and never waits.
PRESS_MAX_MS = 150
# SwiftUI's timed curves with no duration written (.easeOut) run 0.35 s.
SWIFT_DEFAULT_MS = 350
MIN_REASON_WORDS = 3


def language(path):
    return SOURCES.get(os.path.splitext(path)[1].lower())


def blank(text, lang, line_comments=True):
    """The code with comments and strings blanked, the same length, its newlines kept."""
    out, i, n = list(text), 0, len(text)
    quotes = {"swift": '"', "kotlin": "\"'", "js": "\"'`", "css": "\"'"}[lang]

    def wipe(a, b):
        for k in range(a, min(b, n)):
            if out[k] != "\n":
                out[k] = " "
    while i < n:
        if line_comments and text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            wipe(i, j)
            i = j
        elif text.startswith("/*", i):
            j = text.find("*/", i + 2)
            j = n if j < 0 else j + 2
            wipe(i, j)
            i = j
        elif lang in ("swift", "kotlin") and text.startswith('"""', i):
            j = text.find('"""', i + 3)
            j = n if j < 0 else j + 3
            wipe(i + 1, j - 1)
            i = j
        elif text[i] in quotes:
            q, j = text[i], i + 1
            while j < n and text[j] != q and (text[j] != "\n" or q == "`"):
                j += 2 if text[j] == "\\" else 1
            wipe(i + 1, j)
            i = j + 1
        else:
            i += 1
    return "".join(out)


def close(code, a, pair="()"):
    """The index just past the bracket that closes the one at a."""
    depth = 0
    for k in range(a, len(code)):
        if code[k] == pair[0]:
            depth += 1
        elif code[k] == pair[1]:
            depth -= 1
            if depth == 0:
                return k + 1
    return len(code)


def calls(code, name):
    """(start, inside start, inside end) of each call of name (a regex)."""
    for m in re.finditer(r"(?:" + name + r")\s*\(", code):
        b = close(code, m.end() - 1)
        yield m.start(), m.end(), b - 1


def args_of(text):
    """The top-level arguments of a call's inside, split at its commas."""
    parts, depth, start = [], 0, 0
    for k, ch in enumerate(text):
        if ch in "([{":
            depth += 1
        elif ch in ")]}":
            depth -= 1
        elif ch == "," and depth == 0:
            parts.append(text[start:k])
            start = k + 1
    parts.append(text[start:])
    return [p.strip() for p in parts if p.strip()]


def literal(text):
    """The number a whole argument writes, or None when it's a name or an expression."""
    m = re.fullmatch(NUM + r"[fFdDL]?", text.strip())
    return float(m.group(1)) if m else None


def line_of(code, offset):
    return code.count("\n", 0, offset) + 1


def marks(lines, ln):
    """The marks on a line and on the comment lines just above it: {rule: reason}."""
    found, k = {}, ln
    while k >= 1:
        if k != ln and not COMMENT_LINE.match(lines[k - 1]):
            break
        m = MARK.search(lines[k - 1])
        if m:
            found.setdefault(m.group(1), m.group(2).strip())
        k -= 1
    return found


def judged(lines, hits):
    """The hits (line, rule, message) a mark doesn't excuse; a mark without its reason is a finding of its own."""
    out = []
    for ln, rule, msg in hits:
        found = marks(lines, ln)
        names = [rule] + (["continuous"] if rule in CONTINUOUS else [])
        reason = next((found[x] for x in names if x in found), None)
        name = next((x for x in names if x in found), rule)
        if reason is None:
            out.append((ln, rule, msg))
        elif len(reason.split()) < MIN_REASON_WORDS:
            out.append((ln, rule, f"marks an exception without its reason (\"practices-allow {name}: {reason}\"): say why in {MIN_REASON_WORDS} words or more."))
    return sorted(set(out))


# --- Swift (SwiftUI, UIKit)

# Where SwiftUI and UIKit take an animation: withAnimation(...), .animation(...), UIView.animate(...).
SWIFT_ANIMATION = r"\bwithAnimation|\.animation|\bUIView\s*\.\s*animate(?:Keyframes)?|\bUIViewPropertyAnimator"
SWIFT_REPEATED = re.compile(r"\.repeat(?:Forever|Count)\b|\.repeat\b|\.autoreverse\b")
# A member of Animation written .linear or Animation.linear; not someValue.linear, not .linearGradient.
SWIFT_MEMBER = r"(?:\bAnimation|(?<![\w)\]]))\."
SWIFT_LINEAR = re.compile(SWIFT_MEMBER + r"linear\b|\.curveLinear\b")


def swift_animations(code):
    """(start, argument) of each animation SwiftUI or UIKit is given, and whether it repeats."""
    for start, a, b in calls(code, SWIFT_ANIMATION):
        arg = code[a:b]
        yield start, arg, bool(SWIFT_REPEATED.search(arg))


def swift_timed(arg):
    """The milliseconds of each timed curve an animation writes: .easeOut(duration: 0.3), UIView.animate's
    withDuration; None for one with no duration written (SwiftUI's own 0.35 s). A spring's duration is left out."""
    for m in re.finditer(SWIFT_MEMBER + r"(?:easeIn|easeOut|easeInOut|linear|timingCurve)\b", arg):
        rest = arg[m.end():].lstrip()
        if not rest.startswith("("):
            yield None
            continue
        given = re.search(r"\bduration\s*:\s*" + NUM + r"\s*[,)]", rest[:close(rest, 0)])
        if given:
            yield float(given.group(1)) * 1000
    if not re.search(r"usingSpringWithDamping|dampingRatio", arg):
        for m in re.finditer(r"(?:\bwithDuration|^\s*duration)\s*:\s*" + NUM + r"\s*(?:,|$)", arg):
            yield float(m.group(1)) * 1000


def swift_press(code, start, arg):
    """What keeps a press from showing at once, when this is .animation(_, value:) on a press state: a delay,
    or a timed curve over PRESS_MAX_MS. None otherwise."""
    if not code.startswith(".animation", start):
        return None
    value = re.search(r"\bvalue\s*:\s*(?:self\.)?([\w.]+)\s*$", arg)
    names = {"configuration.isPressed", "isPressed", "pressed"}
    names.update(re.findall(r"\b(?:let|var)\s+(\w+)\s*=\s*configuration\s*\.\s*isPressed\b", code))
    if not value or value.group(1) not in names:
        return None
    delay = re.search(r"\.delay\s*\(([^()]*)\)", arg)
    if delay and literal(delay.group(1)) != 0:
        return f"the pressed look ({value.group(1)}) waits for .delay({delay.group(1).strip()}): it shows after the finger, not with it."
    longest = max((SWIFT_DEFAULT_MS if ms is None else ms for ms in swift_timed(arg)), default=0)
    if longest > PRESS_MAX_MS:
        return f"the pressed look ({value.group(1)}) takes {longest:g} ms, over {PRESS_MAX_MS} ms: it trails the finger."
    return None


def swift(code):
    hits = []
    for start, arg, repeated in swift_animations(code):
        ln = line_of(code, start)
        if not repeated and SWIFT_LINEAR.search(arg):
            hits.append((ln, "ease", "animates with a linear curve: it starts and stops at full speed."))
        pressed = swift_press(code, start, arg)
        if pressed:
            hits.append((ln, "press", pressed))
        longest = max((ms for ms in swift_timed(arg) if ms is not None), default=0)
        if not repeated and not pressed and longest > MOTION_MAX_MS:
            hits.append((ln, "duration", f"animates for {longest:g} ms, over {MOTION_MAX_MS} ms."))
    for start, a, b in calls(code, r"\.transition"):
        arg = code[a:b]
        # An asymmetric transition enters by its insertion only.
        ins = re.search(r"\binsertion\s*:", arg)
        if ins:
            rem = re.search(r"\bremoval\s*:", arg[ins.end():])
            arg = arg[ins.end():ins.end() + rem.start()] if rem else arg[ins.end():]
        for m in re.finditer(r"(?:\bAnyTransition|(?<![\w)\]]))\.scale\b", arg):
            rest = arg[m.end():].lstrip()
            if not rest.startswith("("):
                scale = 0.0  # SwiftUI's .scale starts at 0
            else:
                given = re.match(r"\(\s*scale\s*:\s*" + NUM + r"\s*[,)]", rest)
                if not given:
                    continue
                scale = float(given.group(1))
            if scale < ENTER_MIN_SCALE:
                hits.append((line_of(code, start), "enter", f"a transition enters from scale {scale:g}: it grows out of nothing."))
    for start, a, b in calls(code, r"\.scaleEffect"):
        for t in re.finditer(r"\?\s*" + NUM + r"\s*:\s*" + NUM + r"(?![\w.])", code[a:b]):
            if min(float(t.group(1)), float(t.group(2))) <= NOTHING:
                hits.append((line_of(code, start), "enter", "a .scaleEffect switches to scale 0: what it shows grows out of nothing."))
    return hits


# --- Kotlin (Compose)

GENERIC = r"(?:\s*<[^<>()]*>)?"


def spans(code, name):
    return [(a, b) for _, a, b in calls(code, name + GENERIC)]


def inside(offset, regions):
    return any(a <= offset < b for a, b in regions)


def repeated_regions(code, repeaters):
    """Where repeated motion is written: inside a repeating call, and in the initialiser of a name the file
    passes to one (const spin = Animated.timing(...); Animated.loop(spin))."""
    regions = spans(code, repeaters)
    passed = set()
    for a, b in regions:
        passed.update(re.findall(r"\b[A-Za-z_]\w*\b", code[a:b]))
    for m in re.finditer(r"\b(?:val|var|const|let)\s+(\w+)\s*(?::[^=\n]+)?=(?!=)\s*", code):
        if m.group(1) not in passed:
            continue
        line_end = code.find("\n", m.end())
        line_end = len(code) if line_end < 0 else line_end
        k = code.find("(", m.end(), line_end)
        regions.append((m.start(), close(code, k) if k >= 0 else line_end))
    return regions


def tween_ms(inside_call):
    """The milliseconds a tween(...) writes: durationMillis = 500, or 500 as its first argument."""
    args = args_of(inside_call)
    named = [x for x in args if re.match(r"durationMillis\s*=", x)]
    if named:
        return literal(named[0].split("=", 1)[1])
    return literal(args[0]) if args and "=" not in args[0] else None


def kotlin(code):
    hits = []
    repeated = repeated_regions(code, r"\b(?:infiniteRepeatable|repeatable)")
    for m in re.finditer(r"\bLinearEasing\b", code):
        if inside(m.start(), repeated) or re.match(r"\s*import\b", code[code.rfind("\n", 0, m.start()) + 1:]):
            continue
        hits.append((line_of(code, m.start()), "ease", "LinearEasing moves at one speed: it starts and stops at full speed."))
    for start, a, b in calls(code, r"\btween" + GENERIC):
        if inside(start, repeated):
            continue
        ms = tween_ms(code[a:b])
        if ms is not None and ms > MOTION_MAX_MS:
            hits.append((line_of(code, start), "duration", f"tween runs {ms:g} ms, over {MOTION_MAX_MS} ms."))
    for m in re.finditer(r"\bkeyframes" + GENERIC + r"\s*\{", code):
        body = code[m.end() - 1:close(code, m.end() - 1, "{}")]
        given = re.search(r"\bdurationMillis\s*=\s*" + NUM, body)
        if given and not inside(m.start(), repeated) and float(given.group(1)) > MOTION_MAX_MS:
            hits.append((line_of(code, m.start()), "duration", f"keyframes run {float(given.group(1)):g} ms, over {MOTION_MAX_MS} ms."))
    # A press read with collectIsPressedAsState, animated by an animate*AsState over PRESS_MAX_MS or with a delay.
    pressed = re.findall(r"\bva[lr]\s+(\w+)\s*(?:by|=)[^\n]*\bcollectIsPressedAsState\b", code)
    for start, a, b in calls(code, r"\banimate\w*AsState" + GENERIC):
        inside_call = code[a:b]
        name = next((n for n in pressed if re.search(r"\b" + n + r"\b", inside_call)), None)
        if not name:
            continue
        slow = [tween_ms(inside_call[ta:tb]) for _, ta, tb in calls(inside_call, r"\btween" + GENERIC)]
        waits = re.search(r"\bdelayMillis\s*=\s*" + NUM, inside_call)
        longest = max((x for x in slow if x is not None), default=0)
        if waits and float(waits.group(1)) > 0:
            hits.append((line_of(code, start), "press", f"the pressed look ({name}) waits {float(waits.group(1)):g} ms: it shows after the finger, not with it."))
        elif longest > PRESS_MAX_MS:
            hits.append((line_of(code, start), "press", f"the pressed look ({name}) takes {longest:g} ms, over {PRESS_MAX_MS} ms: it trails the finger."))
    for start, a, b in calls(code, r"\bscaleIn"):
        args = args_of(code[a:b])
        named = [x for x in args if re.match(r"initialScale\s*=", x)]
        positional = [x for x in args if not re.match(r"\w+\s*=", x)]
        if named:
            scale = literal(named[0].split("=", 1)[1])
        elif len(positional) >= 2:
            scale = literal(positional[1])
        else:
            scale = 0.0  # Compose's scaleIn() starts at 0
        if scale is not None and scale < ENTER_MIN_SCALE:
            hits.append((line_of(code, start), "enter", f"scaleIn enters from scale {scale:g}: it grows out of nothing."))
    return hits


# --- TypeScript and JavaScript (React Native, the web)

# element.animate(..., {iterations: Infinity}) or 2 and more runs again; iterations: 1 doesn't.
WEB_REPEATS = re.compile(r"\biterations\s*:\s*(?:Infinity|[2-9]|[1-9]\d)")

def javascript(code, raw):
    hits = []
    repeated = repeated_regions(code, r"\bAnimated\s*\.\s*loop|\bwithRepeat")
    for m in re.finditer(r"\bEasing\s*\.\s*linear\b|\bLayoutAnimation\s*\.\s*(?:Presets|Types)\s*\.\s*linear\b", code):
        if not inside(m.start(), repeated):
            name = re.sub(r"\s", "", m.group(0))
            hits.append((line_of(code, m.start()), "ease", f"{name} moves at one speed: it starts and stops at full speed."))
    timed = [(start, a, b) for start, a, b in calls(code, r"\bAnimated\s*\.\s*timing|\bwithTiming|\.animate")]
    for start, a, b in timed:
        given = re.search(r"\bduration\s*:\s*" + NUM + r"\s*[,}]", code[a:b])
        if given and not inside(start, repeated) and not WEB_REPEATS.search(raw[a:b]) \
                and float(given.group(1)) > MOTION_MAX_MS:
            hits.append((line_of(code, start), "duration", f"runs {float(given.group(1)):g} ms, over {MOTION_MAX_MS} ms."))
    # Reanimated's layout animations take theirs as .duration(300); LayoutAnimation.create its first argument.
    reanimated = "react-native-reanimated" in raw
    for m in re.finditer(r"\.\s*duration\s*\(\s*" + NUM + r"\s*\)|\bLayoutAnimation\s*\.\s*create\s*\(\s*" + NUM, code):
        ms = float(m.group(1) or m.group(2))
        if (reanimated or m.group(2)) and not inside(m.start(), repeated) and ms > MOTION_MAX_MS:
            hits.append((line_of(code, m.start()), "duration", f"runs {ms:g} ms, over {MOTION_MAX_MS} ms."))
    # Reanimated's ZoomIn animations start at scale 0.
    for m in re.finditer(r"\bentering\s*=\s*\{\s*(ZoomIn\w*)", code):
        hits.append((line_of(code, m.start()), "enter", f"{m.group(1)} enters from scale 0: it grows out of nothing."))
    # The web's element.animate(keyframes, {easing: "linear"}): the option is a string, read in the raw text.
    for start, a, b in calls(code, r"\.animate"):
        if re.search(r"\beasing\s*:\s*['\"]linear['\"]", raw[a:b]) and not WEB_REPEATS.search(raw[a:b]):
            hits.append((line_of(code, start), "ease", "animate() is timed linear: it starts and stops at full speed."))
    return hits


# --- CSS

def css_blocks(code):
    """(prelude, the preludes around it, start, its own text) of each {...} block: its own text keeps its
    offsets, its nested blocks blanked."""
    pairs, stack = [], []
    for i, ch in enumerate(code):
        if ch == "{":
            stack.append(i)
        elif ch == "}" and stack:
            pairs.append((stack.pop(), i))
    pairs.sort()
    out = []
    for a, b in pairs:
        own = list(code[a + 1:b])
        for ca, cb in pairs:
            if a < ca and cb < b:
                for k in range(ca - a - 1, cb - a):
                    if own[k] != "\n":
                        own[k] = " "
        out.append((prelude(code, a), [prelude(code, pa) for pa, pb in pairs if pa < a and b < pb], a + 1, "".join(own)))
    return out


def prelude(code, a):
    """The selector or at-rule written before the brace at a."""
    k = max(code.rfind(c, 0, a) for c in ";{}")
    return code[k + 1:a].strip()


def declarations(own, start):
    """(property, value, offset) of each declaration in a block's own text."""
    for m in re.finditer(r"(?<![\w-])([a-z-]+)\s*:\s*([^;{}]*)", own):
        yield m.group(1).lower(), m.group(2).strip(), start + m.start()


def repeats(prop, value):
    """Whether an animation declaration runs more than once (infinite, or a count over one)."""
    if prop == "animation-iteration-count":
        return any(t == "infinite" or (literal(t) or 0) > 1 for t in re.split(r"[\s,]+", value))
    if prop != "animation":
        return False
    for item in args_of(value):
        for token in re.findall(r"[\w.%-]+(?:\([^)]*\))?", item):
            if token == "infinite" or (literal(token) is not None and literal(token) > 1):
                return True
    return False


CSS_LINEAR = re.compile(r"(?<![\w-])linear(?![\w(-])")


def looped_keyframes(blocks):
    """The names of the @keyframes an animation runs more than once: infinite, or a count of 2 or more."""
    names = set()
    for _, _, start, own in blocks:
        decls = list(declarations(own, start))
        count = [v for p, v, _ in decls if p == "animation-iteration-count"]
        for prop, value, _ in decls:
            if prop == "animation":
                names.update(t for item in args_of(value) if repeats("animation", item)
                             for t in re.findall(r"[\w-]+", item))
            elif prop == "animation-name" and count and repeats("animation-iteration-count", count[0]):
                names.update(re.findall(r"[\w-]+", value))
    return names


def css(code):
    hits = []
    blocks = css_blocks(code)
    looped_frames = looped_keyframes(blocks)
    for name, around, start, own in blocks:
        decls = list(declarations(own, start))
        looped = any(repeats(p, v) for p, v, _ in decls)
        for prop, value, at in decls:
            kind = prop.split("-")[0]
            if kind not in ("transition", "animation") or (kind == "animation" and looped):
                continue
            if prop in (kind, kind + "-timing-function") and CSS_LINEAR.search(value):
                hits.append((line_of(code, at), "ease", f"{prop} is timed linear: it starts and stops at full speed."))
            longest = max(css_durations(prop, kind, value), default=0)
            if longest > MOTION_MAX_MS:
                hits.append((line_of(code, at), "duration", f"{prop} runs {longest:g} ms, over {MOTION_MAX_MS} ms."))
        hits += css_entries(code, name, around, decls, looped_frames)
    return hits


def css_durations(prop, kind, value):
    """The milliseconds of each item: the first time in a shorthand's item (the second is its delay), every
    time in a -duration."""
    for item in args_of(value):
        times = re.findall(r"(?<![\w.-])" + NUM + r"(ms|s)\b", item)
        if prop == kind + "-duration" or (prop == kind and times):
            for number, unit in (times if prop != kind else times[:1]):
                yield float(number) * (1 if unit == "ms" else 1000)


def scales(decls):
    """(scale, offset, uniform) of each transform: scale(...) and scale: property a block declares. Uniform:
    scale(s) or scale: s, the same both ways; scaleX(0) is a line drawn across, an underline or a fill."""
    for prop, value, at in decls:
        if prop == "transform":
            for m in re.finditer(r"\bscale(3d|X|Y)?\(\s*" + NUM + r"\s*([,)])", value):
                yield float(m.group(2)), at, m.group(1) is None and m.group(3) == ")"
        elif prop == "scale":
            m = re.match(NUM + r"\s*$", value)
            if m:
                yield float(m.group(1)), at, True


def css_entries(code, name, around, decls, looped):
    """A block an element enters from: a keyframe's from or 0% (of keyframes no animation repeats), a
    @starting-style, or the closed state of a transition from a uniform scale 0."""
    hits = []
    frames = [re.match(r"@(?:-\w+-)?keyframes\s+([\w-]+)", p) for p in around]
    frames = [f.group(1) for f in frames if f]
    keyframe = bool(frames) and frames[0] not in looped and any(x.strip() in ("from", "0%") for x in name.split(","))
    starting = name.startswith("@starting-style") or any(p.startswith("@starting-style") for p in around)
    transitioned = any(p == "transition" and re.search(r"\b(?:transform|scale|all)\b|^\s*" + NUM + r"m?s\b", v)
                       for p, v, _ in decls)
    for scale, at, uniform in scales(decls):
        if (keyframe or starting) and scale < ENTER_MIN_SCALE:
            hits.append((line_of(code, at), "enter", f"enters from scale {scale:g}: it grows out of nothing."))
        elif transitioned and uniform and scale <= NOTHING:
            hits.append((line_of(code, at), "enter", f"a transition grows it from scale {scale:g}: out of nothing."))
    return hits


def audit(path, text):
    """The findings in one file: (line, rule, message)."""
    lang = language(path)
    if lang is None:
        return []
    code = blank(text, lang, line_comments=not path.endswith(".css"))
    if lang == "swift":
        hits = swift(code)
    elif lang == "kotlin":
        hits = kotlin(code)
    elif lang == "js":
        hits = javascript(code, text)
    else:
        hits = css(code)
    return judged(text.split("\n"), hits)
