#!/usr/bin/env python3
"""check-views' reading half: SwiftUI views read for seventeen of the craft
rules. Each finding names its rule.

- join (ui/visual-craft.md, "A joined line breaks between its parts"): a
  Text whose own string joins parts with a separator (" · ",
  "\\u{00B7}", " | ") beside an ordinary space, with no .lineLimit(1)
  and no horizontal .fixedSize. Wrapped, the dot ends one line or starts
  the next ("tento týden ·" / "celkem 18"). A sum of Texts is read to its
  end and out of the parentheses around it.
- stack (ui/visual-craft.md, "Alike buttons stacked become one block"):
  two Buttons in the same .buttonStyle, the second straight after the
  first (only closing braces and #if blocks between), in a vertical
  stack. They read as one button twice. One block (rows rounded at its
  ends, a separator view between) or a word between passes.
- menu (ui/pickers.md, "A time turns on a wheel; a menu holds a
  handful"): a Menu whose content has a ForEach, or a Picker with a
  ForEach that isn't .wheel, .inline, .segmented, .palette or
  .navigationLink. Choices built from data (every quarter hour) scroll
  in a popover over the screen.
- stripe (ui/visual-craft.md, "A box has no stripe down one side"): an
  .overlay or .background aligned to one edge (.leading, .trailing,
  .top, .bottom) that draws a shape 2 to 6 points thick along it
  (.frame(width:) for a side, .frame(height:) for the top or bottom). A
  generic callout's accent, not the product's own sign, and a second
  shape whose corners fight the box's. A hairline (under 2) passes.
- back (ui/visual-craft.md, "A way back is a button you can see"): a
  swipe from the screen's edge (a gesture that reads startLocation.x <)
  that calls what no Button in the project's Swift files calls. The
  person who doesn't know the gesture has no way back.

- load (common/it-just-works.md, "The app loads it by itself"): a Button
  whose words ("Load …", its own or its key's in a String Catalog) ask the
  person to fetch, or the only caller of a load…() or fetch…() function.
- stretch (ui/visual-craft.md, "A row is as tall as what it holds"): a
  Label made from a Screen Time token (Label(token), Label(app.token)),
  not .iconOnly, in a struct that never fixes its height. The system's
  label takes all the height it's offered, and its row with it.
- tap (ui/behaviour.md, "A tap outside a field ends typing"): a
  TextField, SecureField or TextEditor in a project where nothing ends
  editing on a tap (a UITapGestureRecognizer beside endEditing or
  resignFirstResponder), in a file whose own .onTapGesture doesn't set
  its @FocusState to false or nil.
- ring (ui/visual-craft.md, "No background leaks at a ring's edge"): a
  .background filling a shape, then an .overlay stroking the same shape
  in a ground colour. The fill's edge shows outside the ring.
- end (ui/visual-craft.md, "Every scrolling screen ends the same distance
  above the tab bar"): a ScrollView or List whose end space is a number
  written on that screen, not one shared margin.
- detent (ui/behaviour.md, "A sheet sized to its content scrolls when it
  is taller than the screen"): a .presentationDetents with a .height(…)
  on a stack, or on a property, function or struct of the same file,
  with no ScrollView, List, Form or .onScrollGeometryChange in it. At
  the largest text sizes the sheet runs past the screen.
- hit (ui/visual-craft.md, "A plain-style button takes taps on its whole
  frame"): a Button in .buttonStyle(.plain) or .borderless whose label's
  one view, or the button, has a .frame with a width, a height, a
  minimum or an infinite maximum, and no .background or .contentShape
  after it (or .contentShape on the button). Only the label's drawn
  content takes taps.
- contrast (ui/visual-craft.md, "Text meets its contrast, on boards and
  in the app's code"): a text's .foregroundStyle on its chain's first
  .background, both resolved from the project's colour constants, under
  4.5:1 (3:1 for large text) in either theme. contrast-audit.py reads
  and measures; every run prints the pairs measured and left unread.
- lone (ui/visual-craft.md, "A line that breaks stays one block"): a
  VStack holding an HStack of two or more chips beside a single chip,
  the single chip at its natural width (.fixedSize(), or no
  .frame(maxWidth: .infinity) before its .background) or the row's chips
  at theirs while it spans the line. One line ends short of the other.
  view_lines.py reads it.
- action, palette, shape (ui/visual-craft.md, "The action colour marks
  actions and selection only", "A palette of neutrals and the declared
  accents", "One button shape, and one radius per role"): read against
  DESIGN.md (--design, design_md.py) in view_design.py, which documents
  each.

    view-audit.py [--buttons LIST] [--catalogs LIST] [--design FILE] [--apart LIST] FILE...

--buttons LIST is a file of paths, one a line: the Swift files whose
buttons count as ways back, the whole project's when only a few files
are checked. --catalogs LIST: the String Catalogs (.xcstrings) whose
values a Button's key stands for.

A deliberate one is marked on its line or the line above, with a reason
of three words or more:
    // practices-allow join: the dot is quoted, not a separator
    // practices-allow stack: an alert's two answers, which iOS spaces
    // practices-allow menu: the flock's members, six at most
    // practices-allow stripe: a progress bar along the bottom
    // practices-allow back: the screen closes by itself in two seconds
    // practices-allow load: the person picks the file to load
    // practices-allow stretch: the label fills its card on purpose
    // practices-allow tap: the search field stays while its results are tapped
    // practices-allow ring: a visible rim in the accent colour
    // practices-allow end: a sheet, not a tab, with its own close button
    // practices-allow detent: two words that never grow past one line
    // practices-allow hit: a link inside a sentence, its words the target
    // practices-allow contrast: a disabled label, which says it is disabled
    // practices-allow lone: the add chip stays small, after the list
    // practices-allow action: a link inside a sentence, styled as text
    // practices-allow palette: the partner's own orange, as in their logo
    // practices-allow shape: the system's own stepper keeps its shape

Exit 0 clean, 1 findings, 2 a file it couldn't read.
Why: 25 Nov 2026, one iPhone app. Its Today read "tento týden ·" over
"celkem 18"; its Focus card had "Close all until 04:00" and "Until a
date…" alike, one under the other; and its time came from a menu of 96
quarter hours. The owner asked for a rule and a check for each. The same
day its lock's confirmation drew its warning as a grey box with a 4 pt
stripe down its left edge, whose corners broke the box's ("Seems kinda ai
sloppy and on top of that it contains rounding visual bug").
"""
import importlib.util
import json
import os
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import ratchet  # noqa: E402
from view_read import Finding, button_calls, calls_elsewhere, chain, judged, line_of, strip  # noqa: E402
from view_shapes import detent_audit, end_audit, hit_audit, ring_audit, stretch_audit, stripe_audit  # noqa: E402
from view_lines import lone_audit  # noqa: E402
from view_words import back_audit, ends_editing, join_audit, load_audit, menu_audit, stack_audit, tap_audit  # noqa: E402
import design_md  # noqa: E402
import view_design  # noqa: E402
_spec = importlib.util.spec_from_file_location("contrast_audit", os.path.join(os.path.dirname(os.path.abspath(__file__)), "contrast-audit.py"))
_contrast = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_contrast)


def catalog_values(listing):
    """Each String Catalog key's words, in every language it has."""
    out = {}
    for path in open(listing, encoding="utf-8").read().split("\n") if listing else []:
        if not path:
            continue
        for key, entry in json.load(open(path, encoding="utf-8")).get("strings", {}).items():
            units = [loc.get("stringUnit", {}).get("value") for loc in entry.get("localizations", {}).values()]
            out.setdefault(key, []).extend(u for u in units if u)
    return out


def audit(path, text, project):
    code = strip(text)
    lines = text.split("\n")
    design = project["design"]
    return (join_audit(text, code, lines) + stack_audit(text, code, lines) + menu_audit(text, code, lines)
            + stripe_audit(text, code, lines) + back_audit(text, code, lines, project["buttons"] | button_calls(code))
            + load_audit(text, code, lines, dict(project, elsewhere=project["elsewhere"] | calls_elsewhere(code)))
            + stretch_audit(text, code, lines) + tap_audit(text, code, lines, project["ends"] or ends_editing(code))
            + ring_audit(text, code, lines) + end_audit(text, code, lines) + detent_audit(text, code, lines)
            + hit_audit(text, code, lines) + contrast_audit(code, lines, project["contrast"]) + lone_audit(text, code, lines)
            + view_design.action_audit(code, lines, design, _contrast) + view_design.palette_audit(path, code, lines, design, _contrast)
            + view_design.shape_audit(path, lines, design))


def contrast_audit(code, lines, contrast):
    found = (judged("contrast", lines, ln, f"{msg}.") for ln, msg in contrast.audit(code, chain, line_of))
    return [f for f in found if f]


def project_calls(listing, contrast, design):
    """Every Button's calls in the listed files, every call outside one, whether a tap ends editing app-wide, and
    every colour and ButtonStyle made (into contrast); a file that can't be read counts for nothing, and is checked
    on its own."""
    names, elsewhere, ends, codes = set(), set(), False, []
    for path in open(listing, encoding="utf-8").read().split("\n") if listing else []:
        if not path:
            continue
        try:
            code = strip(open(path, encoding="utf-8").read())
        except (OSError, UnicodeDecodeError):
            continue
        names |= button_calls(code)
        contrast.read(path, code, line_of)
        codes.append((path, code))
        elsewhere |= calls_elsewhere(code)
        ends = ends or ends_editing(code)
    # The design's reading needs every colour first: a ButtonStyle's action fill may be a constant of another file.
    for path, code in codes:
        design.read(path, code, _contrast)
    return names, elsewhere, ends


RULES = {
    "action": ("The action colour marks actions and selection only", "ui/visual-craft.md",
               "set reading text in the ink and fill pages with a neutral; keep one primary button a screen, the others quiet (.bordered, the plain style, a tone fill). Selection may take the action colour: choose it by the state (on ? .tint : .secondary).",
               "the owner's count of 134 brand DESIGN.md analyses (4 Dec 2026): 105 keep the action colour for actions, 52 ask for one primary action a screen."),
    "palette": ("A palette of neutrals and the declared accents", "ui/visual-craft.md",
                "draw with a DESIGN.md colour token, by its constant; a new accent is the owner's call, added to DESIGN.md's colors: with a Do and a Don't first. Text and pages take the ink and surface tokens, or DESIGN.md holds pure white or black as a token.",
                "57 of 134 brand DESIGN.md analyses budget the palette, 32 forbid pure black or white for text and page (4 Dec 2026); an iOS app's DESIGN.md held 12 colours while its code declared 101 (5 Dec 2026)."),
    "shape": ("One button shape, and one radius per role", "ui/visual-craft.md",
              "draw the button in DESIGN.md's rounded.button (a pill at 9999px: Capsule(); else RoundedRectangle(cornerRadius:) of its value) and a sheet in rounded.sheet; with none declared, the project's most common shape, then record it in DESIGN.md.",
              "52 brands draw pill buttons and 36 rectangles, and both say never mix (4 Dec 2026); an iOS app whose DESIGN.md agreed three radii drew about 30 (2 Dec 2026)."),
    "join": ("A joined line breaks between its parts", "ui/visual-craft.md",
             "one line where it fits, a line for each part where it doesn't: ViewThatFits(in: .horizontal) { the joined Text with .lineLimit(1); VStack(alignment: .leading) { the parts, without the dot } }. In a sentence that wraps anyway, tie the dot to both words with no-break spaces (\\u{00A0}·\\u{00A0}).",
             "an iPhone app's Today read \"tento týden ·\" over \"celkem 18\" (25 Nov 2026): the joined line wrapped at its dot."),
    "stack": ("Alike buttons stacked become one block", "ui/visual-craft.md",
              "make the two one block: rows rounded only at the block's ends, a hairline view between; or put a word between them (\"or\").",
              "an iPhone app's Focus card had \"Close all until 04:00\" and \"Until a date…\" alike, one under the other (25 Nov 2026): the owner read one button twice."),
    "menu": ("A time turns on a wheel; a menu holds a handful", "ui/pickers.md",
             "pick a time with a DatePicker (a wheel, in minute steps) and a list built from data with Picker(...).pickerStyle(.wheel); a menu keeps a few fixed choices.",
             "an iPhone app picked a lock's end time from a menu of 96 quarter hours (25 Nov 2026), a popover over the calendar."),
    "stripe": ("A box has no stripe down one side", "ui/visual-craft.md",
               "drop the stripe: say it with the product's own sign (the chip or badge it already uses for that meaning, an icon at the line's start), or tint the whole box.",
               "an iPhone app's lock confirmation drew its warning as a grey box with a 4 pt stripe down its left edge (25 Nov 2026): a generic callout, and the stripe's corners broke the box's."),
    "back": ("A way back is a button you can see", "ui/visual-craft.md",
             "give the screen a labelled button (\"Back\", or its words) that calls the same function; the gesture stays as a shortcut.",
             "an app's changed setting opened two screens with only the edge swipe as a way back (29 Nov 2026). The owner: \"the design cannot hide its intent and must be understandable even by non power users\"."),
    "load": ("The app loads it by itself", "common/it-just-works.md",
             "load it when the screen opens (.task, .onAppear) or with the model, show the work, and drop the button; keep one for a retry after a failure.",
             "an app's plan would have offered \"Načíst\" each time a child's age moved it to a new band (29 Nov 2026). The owner: \"it must load automatically, reducing the total count of interactions\"."),
    "stretch": ("A row is as tall as what it holds", "ui/visual-craft.md",
                "fix the name's height once, where it's drawn: Group { the label, and the demo's stand-in as Text(name).frame(maxHeight: .infinity) }.fixedSize(horizontal: false, vertical: true).",
                "a sheet's two 58 pt rows were 154 pt tall each on a phone (30 Nov 2026); the demo's text doesn't stretch, so no picture showed it."),
    "tap": ("A tap outside a field ends typing", "ui/behaviour.md",
            "end editing once for the whole app: a UITapGestureRecognizer on the window, cancelsTouchesInView = false, recognized beside the others, that calls endEditing(true) unless the touch is in a text field.",
            "an app's name field kept its ring, cursor and keyboard whatever was tapped beside it (1 Dec 2026); the keyboard covered half the step."),
    "ring": ("No background leaks at a ring's edge", "ui/visual-craft.md",
             "draw the ring under the object, as a larger shape in the ground's colour: .padding(2).background(ground, in: Circle()) around the filled view, and drop the stroke.",
             "an app's overlapping avatars were a gradient circle with a 2 pt stroke in the card's colour over it (2 Dec 2026); the gradient's edge showed outside the ring as a coloured hairline, in both themes."),
    "end": ("Every scrolling screen ends the same distance above the tab bar", "ui/visual-craft.md",
            "set the space once for every tab, a shared content margin (one modifier or token every scrolling screen uses), and take this screen's own number out.",
            "an app's five tabs, scrolled to the bottom, ended 23, 26, 30, 8 and 22 pt above the floating tab bar (2 Dec 2026). The owner: \"exactly the things which make the design look cheap\"."),
    "detent": ("A sheet sized to its content scrolls when it is taller than the screen", "ui/behaviour.md",
               "put the content in ScrollView { … }.scrollBounceBehavior(.basedOnSize), measure the view inside it (.onGeometryChange) for the height you give .presentationDetents: it scrolls only when it doesn't fit.",
               "an app's confirmation sheet was a VStack sized with .presentationDetents([.height(height)]) (4 Dec 2026): at Accessibility XXXL it ran off both ends of the screen, and neither button could be reached."),
    "hit": ("A plain-style button takes taps on its whole frame", "ui/visual-craft.md",
            "add .contentShape(Rectangle()) in the label, after its .frame (or the label's own shape: .contentShape(Capsule())); a background that fills the frame works too.",
            "an app's quiet button under a big one was drawn .frame(maxWidth: .infinity, minHeight: 44) in .buttonStyle(.plain) (4 Dec 2026): only its words took taps, and iOS's accessibility audit said \"Hit area is too small\"."),
    "contrast": ("Text meets its contrast, on boards and in the app's code", "ui/visual-craft.md",
                 "darken the ground or the text (lighten it in the dark theme) until each pair meets its ratio, in the constant every view takes it from; large text (24 pt, or 18.66 pt bold) needs 3:1.",
                 "an app's main button drew white 17 pt heavy words on a flap whose upper half was #E8532C (5 Dec 2026): 3.68:1 since its 1.0 release, and check-ui measured contrast on the boards only, never on the app's Swift."),
    "lone": ("A line that breaks stays one block", "ui/visual-craft.md",
             "stretch the chips to share each line: .frame(maxWidth: .infinity) inside each chip's background, before it (the lone one takes its whole line, its words centred), and no .fixedSize() after.",
             "an app's home card broke its streak, points and league chips onto two lines on a narrow phone (5 Dec 2026), the league chip alone at its natural width. The owner: \"the design does not look uniform, as in there is quite a lot of whitespace\"."),
}


def main(argv):
    findings, broken = [], []
    lists = {"--buttons": "", "--catalogs": "", "--baseline": "", "--ratchet": "", "--design": "", "--design-note": "", "--apart": ""}
    while argv[:1] and argv[0] in lists:
        lists[argv[0]], argv = argv[1], argv[2:]
    try:
        catalog = catalog_values(lists["--catalogs"])
    except (OSError, ValueError) as e:
        print(f"check-views could not read a String Catalog, so it can't say the buttons are clean: {e}")
        return 2
    contrast = _contrast.Contrast()
    spec = design_md.Design(lists["--design"]) if lists["--design"] else None
    design = view_design.Ctx(spec, contrast)
    if lists["--apart"]:
        design.apart = {x for x in open(lists["--apart"], encoding="utf-8").read().split("\n") if x}
    buttons, elsewhere, ends = project_calls(lists["--buttons"], contrast, design)
    project = {"buttons": buttons, "elsewhere": elsewhere, "ends": ends, "catalog": catalog, "contrast": contrast, "design": design}
    for path in argv:
        try:
            text = open(path, encoding="utf-8").read()
        except (OSError, UnicodeDecodeError) as e:
            broken.append(f"{path}: {e}")
            continue
        findings += [Finding(path, ln, rule, msg) for ln, rule, msg in sorted(audit(path, text, project))]
    if broken:
        print("check-views could not read these, so it can't say they are clean:")
        for b in broken:
            print(f"  - {b}")
        return 2
    baseline, mode = lists["--baseline"], lists["--ratchet"]
    if mode == "write-baseline":
        ratchet.write_baseline(baseline, findings, "check-views", "SwiftUI views that break a rule (ui/visual-craft.md)", "file")
        return 0
    try:
        allowed = ratchet.read_baseline(baseline)
    except ratchet.OldBaseline as e:
        print(f"check-views can't read {baseline} (\"{e}\"): a line is \"path<TAB>rule<TAB>count\". Fix: run .practices/bin/check-views --write-baseline.")
        return 2
    shown, held, notes = ratchet.ratchet(findings, allowed, set(argv), baseline)
    listed = held if mode == "held" else shown
    if mode != "held":
        ratchet.print_notes(notes)
    for rule, (name, doc, fix, why) in RULES.items():
        mine = [f for f in listed if f.rule == rule]
        if not mine:
            continue
        n = len(mine)
        print(f"[{rule}] {n} finding{'s' if n > 1 else ''}. Rule: {name} (.practices/docs/{doc}).")
        print(f"  Fix: {fix}")
        print(f"  Deliberate? Mark it on the line or the line above: // practices-allow {rule}: <the reason>.")
        print(f"  Why: {why}")
        for path, ln, _, msg in mine:
            print(f"  - {path}:{ln} {msg}")
    n = 0 if mode == "held" else len(shown) + len(notes)
    print(f"\ncheck-views: {len(argv)} file{'s' if len(argv) != 1 else ''}: {n or 'no'} finding{'s' if n != 1 else ''}.")
    ratchet.held_line(held, "check-views", "file", baseline, mode == "held")
    # Silence isn't a pass: the pairs it could read, and those it couldn't.
    print(view_design.summary(design, lists["--design"], lists["--design-note"]))
    print(f"check-views contrast: {contrast.measured} pair{'s' if contrast.measured != 1 else ''} of text and ground measured, {contrast.unread} left unread (a colour, or which text goes on which ground, it can't resolve).")
    return 1 if n else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
