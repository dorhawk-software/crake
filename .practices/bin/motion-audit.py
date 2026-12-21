#!/usr/bin/env python3
"""check-motion's reading half: a selection switches at once
(ui/visual-craft.md). In Swift it finds the two ways SwiftUI animates a
change of a selection state:

  - withAnimation(...) { selected = day }   (any assignment or toggle()
    of a selection state inside the closure);
  - .animation(.snappy, value: selected)    (a view animated whenever
    the selection changes).

A selection state is a name matched whole by --names (a regex; the
default below, MOTION_SELECTION in .practices/config adds the app's
own, added to these). Animated, the old and the new choice cross-fade: for a moment both
are half lit, which reads as a flicker.

    motion-audit.py [--names REGEX] [--places REGEX] [--context LIST]
                    [--baseline FILE --ratchet write-baseline|held] FILE...

Findings an app had before a rule are held in a ratchet (--baseline,
MOTION_BASELINE, ratchet.py): a count per file and rule may only fall.

A deliberate moving highlight (a capsule that slides to the new tab) is
marked on the line of withAnimation or .animation, or the line above,
with a reason of three words or more:
    // practices-allow motion: the capsule slides between tabs

How motion moves (its curve) is read in motion_timing.py, in Swift and in
Kotlin, TypeScript, JavaScript and CSS; the selection and place rules read
Swift only. Whether a change you can see moves at all (pop) is read in
motion_pop.py, in Rust with GPUI, SwiftUI, Compose, CSS, React Native and React.

Exit 0 clean, 1 findings, 2 a file it couldn't read.
Why: on 25 Nov 2026 an iPhone app's two-week chart flickered on every tap
on a bar: withAnimation(.snappy) set the selected day, and the old and the
new bar faded across each other.
"""
import collections
import os
import re
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import motion_pop  # noqa: E402
import motion_timing  # noqa: E402
import ratchet  # noqa: E402

Finding = collections.namedtuple("Finding", "file line rule msg")

NAMES = r"selected\w*|selection\w*|highlighted\w*|\w+Selection|\w+Selected"
ALLOW = re.compile(r"practices-allow\s+motion\s*:\s*(.*)")
WITH = re.compile(r"\bwithAnimation\b")
MODIFIER = re.compile(r"\.animation\s*\(")


def strip(text):
    """The code with comments and string contents blanked, same length, so offsets and lines hold."""
    out, i, n = [], 0, len(text)
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = n if j < 0 else j
            out.append(" " * (j - i)); i = j
        elif text.startswith("/*", i):
            j = text.find("*/", i + 2)
            j = n if j < 0 else j + 2
            out.append(re.sub(r"[^\n]", " ", text[i:j])); i = j
        elif text.startswith('"""', i):
            j = text.find('"""', i + 3)
            j = n if j < 0 else j + 3
            out.append('"' + re.sub(r"[^\n]", " ", text[i + 1:j - 1]) + '"'); i = j
        elif c == '"':
            j = i + 1
            while j < n and text[j] not in '"\n':
                j += 2 if text[j] == "\\" else 1
            j = min(j, n)
            closed = j < n and text[j] == '"'
            out.append('"' + " " * (j - i - 1) + ('"' if closed else "")); i = j + (1 if closed else 0)
        else:
            out.append(c); i += 1
    return "".join(out)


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


def allowed(lines, ln):
    """The reason marked on the line, or on a comment line just above it."""
    here = ALLOW.search(lines[ln - 1]) if ln - 1 < len(lines) else None
    above = lines[ln - 2] if ln >= 2 else ""
    m = here or (ALLOW.search(above) if above.lstrip().startswith("//") else None)
    return m.group(1).strip() if m else None


# A whole word, or a name that ends in one (calendarPage, nextStep); not stepUp or pageCount.
PLACES = r"(?:page|screen|route|step|destination|\w+(?:Page|Screen|Route|Step|Destination))(?![\w])"
VIEW = re.compile(r"\bsome\s+View\b")
TRANSITION = re.compile(r"\.(?:transition|navigationTransition|matchedGeometryEffect)\s*\(")


def view_bodies(code):
    """(start, end) of every body that returns some View: var body, a @ViewBuilder func, a computed view."""
    out = []
    for m in VIEW.finditer(code):
        k = code.find("{", m.end())
        if k < 0 or code[m.end():k].strip() not in ("", ) and not code[m.end():k].lstrip().startswith("where"):
            continue
        out.append((k, matching(code, k, "{", "}")))
    return out


def animated_places(codes, places):
    """The place names whose change something animates: set inside withAnimation, or .animation(_:value:) on them."""
    names = set()
    assign = re.compile(r"(?<![\w$])(?:[\w.]*\.)?(" + places + r")\s*(?:=(?!=)|\.toggle\s*\(|\.append\s*\(|\.removeLast\s*\()")
    for code in codes:
        for m in WITH.finditer(code):
            k = code.find("{", m.end())
            if k < 0:
                continue
            names.update(h.group(1) for h in assign.finditer(code[k:matching(code, k, "{", "}")]))
        for m in MODIFIER.finditer(code):
            args = code[m.end() - 1:matching(code, m.end() - 1, "(", ")")]
            names.update(re.findall(r"\bvalue\s*:\s*(?:[\w.]*\.)?(" + places + r")\b", args))
    return names


def cuts(text, places, animated):
    """Lines where a view swaps screens on a place state that nothing animates: a hard cut."""
    code = strip(text)
    lines = text.split("\n")
    swap = re.compile(r"\bswitch\s+(?:[\w.]*\.)?(" + places + r")\s*\{"
                      r"|\bif\s+let\s+(?:\w+\s*=\s*(?:[\w.]*\.)?)?(" + places + r")\s*[{,]")
    bodies = view_bodies(code)
    out = []
    for m in swap.finditer(code):
        name = m.group(1) or m.group(2)
        if name in animated or not any(a < m.start() < b for a, b in bodies):
            continue
        # A transition on the swapped views says the change is animated where it's set, under any name.
        block = code[m.start():matching(code, code.find("{", m.start()), "{", "}")]
        if TRANSITION.search(block):
            continue
        ln = line_of(code, m.start())
        reason = allowed(lines, ln)
        if reason is None:
            out.append((ln, f"swaps screens on \"{name}\" with nothing animating its change: a hard cut. Animate the change (withAnimation where it's set, or .animation(_:value: {name})) with a transition in the direction of travel, or use NavigationStack, sheets and TabView, which move by themselves."))
        elif len(reason.split()) < 3:
            out.append((ln, f"marks an exception without its reason (\"practices-allow motion: {reason}\"): say why in three words or more."))
    return out


def audit(path, text, names):
    code = strip(text)
    lines = text.split("\n")
    assign = re.compile(r"(?<![\w.$])(?:self\.)?(" + names + r")\s*(?:=(?!=)|\.toggle\s*\()")
    found = []
    for m in WITH.finditer(code):
        k = m.end()
        while k < len(code) and code[k].isspace():
            k += 1
        if k < len(code) and code[k] == "(":
            k = matching(code, k, "(", ")")
            while k < len(code) and code[k].isspace():
                k += 1
        if k >= len(code) or code[k] != "{":
            continue
        body = code[k:matching(code, k, "{", "}")]
        hit = assign.search(body)
        if hit:
            found.append((line_of(code, m.start()), hit.group(1), "withAnimation sets"))
    for m in MODIFIER.finditer(code):
        args = code[m.end() - 1:matching(code, m.end() - 1, "(", ")")]
        hit = re.search(r"\bvalue\s*:\s*(?:self\.)?(" + names + r")\b", args)
        if hit:
            found.append((line_of(code, m.start()), hit.group(1), ".animation follows"))
    out = []
    for ln, name, how in found:
        reason = allowed(lines, ln)
        if reason is None:
            out.append((ln, f"{how} the selection \"{name}\": the old and the new choice cross-fade, both half lit."))
        elif len(reason.split()) < 3:
            out.append((ln, f"marks an exception without its reason (\"practices-allow motion: {reason}\"): say why in three words or more."))
    return out


def read_all(paths, broken):
    texts = {}
    for path in paths:
        try:
            texts[path] = open(path, encoding="utf-8").read()
        except (OSError, UnicodeDecodeError) as e:
            broken.append(f"{path}: {e}")
    return texts


# Each rule: its name, its practice, the fix, a deliberate one and its mark, and why.
RULES = {
    "motion": ("A selection switches at once", "ui/visual-craft.md",
               "set the selection without animation (drop withAnimation, or the .animation(_:value:) on it). Animate only what moves, such as a scroll to the chosen item.",
               "A highlight that slides from the old choice to the new one on purpose? Mark it on the line or the line above: practices-allow motion: <the reason>.",
               "an iPhone app's chart flickered on every tap on a bar (25 Nov 2026): the old and the new bar faded across each other."),
    "place": ("A change of place moves, in the direction of travel", "ui/behaviour.md",
              "a deeper screen slides in from the trailing edge and back slides it out; a step slides the way it goes; a sheet rises; tabs still switch at once. With Reduce Motion, a cross-fade.",
              "A cut on purpose (a screen that replaces the whole app, like a lock)? Mark it: practices-allow motion: <the reason>.",
              "an app's every screen change was a hard cut, 7 lines of animation in 127 Swift files, and its owner found it boring (4 Dec 2026)."),
    "ease": ("Motion starts fast and lands soft", "ui/behaviour.md",
             "ease out or spring: SwiftUI .snappy, .spring or .easeOut(duration: 0.25); Compose spring() or FastOutSlowInEasing; React Native withSpring or Easing.out(Easing.cubic); CSS ease-out. A spinner repeats: .repeatForever, infiniteRepeatable, Animated.loop, infinite.",
             "Continuous motion that doesn't repeat (a ticker, a progress bar's fill)? Mark it on the line or the line above: practices-allow continuous: <what runs>. Another deliberate one: practices-allow ease: <the reason>.",
             "the owner, 4 Dec 2026, from a UI video: animations \"are not meant to be linear but … start fast and ease out\"; an earlier app with no transitions was \"boring\"."),
    "enter": ("Nothing enters from scale 0", "ui/behaviour.md",
              "start at about 0.97 with a fade: SwiftUI .transition(.scale(scale: 0.97).combined(with: .opacity)); Compose scaleIn(initialScale = 0.97f) + fadeIn(); Reanimated FadeIn; CSS from { transform: scale(0.97); opacity: 0 }.",
              "A burst on purpose (a badge that pops on a win)? Mark it on the line or the line above: practices-allow enter: <the reason>.",
              "the owner, 4 Dec 2026, from a UI video: an entering view starts at \"about 0.97 and a fade\"; SwiftUI's .scale and Compose's scaleIn() start at 0."),
    "duration": ("Interface transitions stay under about 300 ms", "ui/behaviour.md",
                 "write 150 to 300 ms (SwiftUI .easeOut(duration: 0.25), Compose tween(250), CSS 200ms), or a spring for a longer move: it starts fast, so it reads as quick.",
                 "A long one on purpose (a website's first reveal)? Mark it on the line or the line above: practices-allow duration: <the reason>. Continuous motion that doesn't repeat: practices-allow continuous: <what runs>.",
                 "the owner, 4 Dec 2026, from a UI video: motion added to an app found \"boring\" must not make it slow; the place rule's \"under about 300 ms\" was measured by nothing."),
    "pop": ("A change you can see moves", "ui/behaviour.md",
            "give what appears, leaves or changes its look a 150 to 300 ms animation, eased out, from where it was: a fade for what comes and goes, a fold for what changes height, a tween for a tone, a size or a place (each finding says how in its stack). With reduced motion, a fade or nothing.",
            "An instant change on purpose (a caret, a value read live, a jump the person asked for)? Mark it on the line or the line above: practices-allow pop: <the reason>. A selection and a press are already left alone.",
            "a GPUI app's owner found five changes in one day that swapped in a frame (11 Dec 2026: a lifted row's tone, a pressed Done button, a row marked done, a closed section, a row dropped into a folded group), each by eye, each fixed by a 200 to 280 ms fade or fold."),
    "press": ("A press answers in the same frame", "ui/behaviour.md",
              "show the pressed look at once: no delay, and a curve of 150 ms or less (.easeOut(duration: 0.1), tween(100)) or a spring; the release may take longer.",
              "A slow press look on purpose (a long press that fills a ring)? Mark it on the line or the line above: practices-allow press: <the reason>.",
              "the owner, 4 Dec 2026, from a UI video: motion must never cost the response; a pressed look that waits trails the finger, and the press feels missed."),
}


def report(listed):
    """Each rule's findings, under its name, its fix and how to mark a deliberate one."""
    for rule, (name, doc, fix, deliberate, why) in RULES.items():
        mine = [f for f in listed if f.rule == rule]
        if not mine:
            continue
        n = len(mine)
        print(f"[{rule}] {n} finding{'s' if n > 1 else ''}. Rule: {name} (.practices/docs/{doc}).")
        print(f"  Fix: {fix}")
        print(f"  {deliberate}")
        print(f"  Why: {why}")
        for f in mine:
            print(f"  - {f.file}:{f.line} {f.msg}")


def contract(text):
    """App-owned evidence outranks guesses from source. Never infer that a tween runs."""
    try:
        import tomllib
    except ImportError as exc:
        raise ValueError("use Python 3.11 or newer to read the motion contract") from exc
    changes = tomllib.loads(text).get("change", [])
    if not isinstance(changes, list) or not all(isinstance(item, dict) for item in changes):
        raise ValueError("expected [[change]] entries")
    headers = list(re.finditer(r"(?m)^[ \t]*\[\[\s*change\s*\]\]", text))
    for i, change in enumerate(changes):
        status = change.get("status")
        if status in ("moves", "at-once"):
            continue
        if status != "pops":
            raise ValueError(f"change {i + 1}: expected status moves, pops or at-once; got {status!r}")
        start = headers[i].end() if i < len(headers) else 0
        match = re.search(r"(?m)^[ \t]*status\s*=", text[start:])
        ln = line_of(text, start + (match.start() if match else 0))
        part, old, new, pattern, reduced = (change.get(k, "?") for k in ("part", "from", "to", "pattern", "reduced"))
        yield ln, (f"{part}: {old} → {new} still pops. Fix: implement {pattern} in the view "
                   f"(reduced: {reduced}). Prove intermediate frames in a window test before changing status to moves.")


def main(argv):
    names, places, context, baseline, mode = NAMES, PLACES, None, "", ""
    while argv[:1] in (["--names"], ["--places"], ["--context"], ["--baseline"], ["--ratchet"]):
        if argv[0] == "--names":
            names = NAMES + ("|" + argv[1] if argv[1] else "")
        elif argv[0] == "--places":
            places = PLACES + ("|" + argv[1] if argv[1] else "")
        elif argv[0] == "--context":
            context = [f for f in open(argv[1], encoding="utf-8").read().split("\n") if f]
        elif argv[0] == "--baseline":
            baseline = argv[1]
        else:
            mode = argv[1]
        argv = argv[2:]
    broken = []
    texts = read_all(argv, broken)
    # Where a place is animated may be another file: read every Swift file for that.
    others = read_all([f for f in (context or []) if f not in texts], [])
    swift = {path: text for path, text in list(texts.items()) + list(others.items()) if path.endswith(".swift")}
    animated = animated_places([strip(t) for t in swift.values()], places)
    # A Swift flag animated where another file sets it isn't a pop.
    swift_blanked = [motion_timing.blank(t, "swift") for t in swift.values()]
    findings = []
    for path, text in texts.items():
        if path.endswith("docs/design/motion.toml"):
            try:
                findings += [Finding(path, ln, "pop", msg) for ln, msg in contract(text)]
            except ValueError as exc:
                print(f"check-motion: unreadable contract {path}: {exc}")
                return 2
            continue
        if path.endswith(".swift"):
            findings += [Finding(path, ln, "motion", msg) for ln, msg in sorted(audit(path, text, names))]
            findings += [Finding(path, ln, "place", msg) for ln, msg in sorted(cuts(text, places, animated))]
        findings += [Finding(path, ln, rule, msg) for ln, rule, msg in motion_timing.audit(path, text)]
        findings += [Finding(path, ln, rule, msg) for ln, rule, msg in motion_pop.audit(path, text, swift_blanked)]
    if broken:
        print("check-motion could not read these, so it can't say they are clean:")
        for b in broken:
            print(f"  - {b}")
        print("  Fix: re-save it as UTF-8, or leave it out with MOTION_OTHER_FILES (MOTION_FILES for Swift) in .practices/config.")
        return 2
    if mode == "write-baseline":
        ratchet.write_baseline(baseline, findings, "check-motion", "Motion that breaks a rule (ui/visual-craft.md, ui/behaviour.md)", "file")
        return 0
    try:
        allowed = ratchet.read_baseline(baseline)
    except ratchet.OldBaseline as e:
        print(f"check-motion can't read {baseline} (\"{e}\"): a line is \"path<TAB>rule<TAB>count\". Fix: run .practices/bin/check-motion --write-baseline.")
        return 2
    shown, held, notes = ratchet.ratchet(findings, allowed, set(argv), baseline)
    if mode != "held":
        ratchet.print_notes(notes)
    report(held if mode == "held" else shown)
    n = 0 if mode == "held" else len(shown) + len(notes)
    print(f"\ncheck-motion: {len(argv)} file{'s' if len(argv) != 1 else ''}: {n or 'no'} finding{'s' if n != 1 else ''}.")
    ratchet.held_line(held, "check-motion", "file", baseline, mode == "held")
    return 1 if n else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
