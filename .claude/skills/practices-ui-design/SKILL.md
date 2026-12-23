---
name: practices-ui-design
description: Design, redesign, polish or review any user interface the dorhawk practices way - a product identity researched first (audience, job, inspiration, market, the maker's other products, real facts behind the metaphor), then three iterations agreed with the owner (the identity, a few parts, the whole app re-audited), on a design canvas before code, with the visual craft rules (tone not outlines, matching stroke ends, one drawing per object, 11 px floor, compact screens). Use for any new screen, dialog, icon, logo, empty state, animation or wording on screen, any redesign or identity pass, and before calling UI work done.
---

# UI design, the practices way

The practices are in `.practices/docs/`, this project's copy, pinned to its kit version. A project without the kit reads them at https://github.com/dorhawk-software/practices/blob/main/ (same paths).

## Read before you draw

1. `ui/identity-pass.md`: the process. Research first, then three
   iterations, each agreed with the owner before the next.
2. `ui/visual-craft.md`: the drawing rules, each with a check.
3. `ui/design-before-build.md`: variants on the design canvas, the owner
   picks, build one to one, keep canvas and code in sync.
4. `ui/behaviour.md`: how a screen behaves on every platform (no layout
   jumps, the largest text size and the smallest window, an audit of
   every screen and state, a live switch, never waiting on the network).
5. When they apply: `ui/keyboard-shortcuts.md`, `ui/window-buttons.md`,
   `ui/drag-and-drop.md`, `ui/pickers.md`, `ui/consent.md`,
   `ui/feedback.md`,
   and for GPUI apps `rust/gpui.md` (its still check and room test
   measure what the window draws).

Also read the project's own design source (its CLAUDE.md names it: a
canvas, DESIGN.md, a style board) before changing anything. The owner
sometimes edits it.

## Where you are in the process

- **No identity brief yet** (new product, or none written): write it first
  (identity-pass.md, "Identity first"). Show it and agree on it before any
  screen.
- **Brief agreed, nothing redesigned**: iteration 2. A few defining parts,
  variants in real context, a critique, the owner picks, polish, repeat.
- **A few parts agreed**: iteration 3. Inventory the whole app from the
  code (every view, state, control, transient surface, system surface,
  process, motion) and prove it complete (identity-pass.md, "An inventory
  that misses nothing": sweep every UI file, count every dialog and sheet
  use, one line per state, a second inventory from a fresh agent). Grade
  each from a picture, redraw, ask, build, re-audit.
- **A small change in an agreed design**: follow the spec and the craft
  rules; put it on the canvas in the same piece of work, and show it on
  a before/after page of its own (design-before-build.md, "A touch-up
  gets its own before and after"): that change only, cropped, the place
  named. Never ask the owner to find it on the whole canvas.

## Musts

- **Hard stop: the name and the mark read clean** (identity-pass.md).
  No part a capital, a swapped letter, a gap, a crop or a line break sets
  apart may read as a slur, an insult, profanity or a sexual or
  derogatory term, in slang or in any of the owner's and market's
  languages. Check before a name is agreed and before any mark is drawn;
  on a bad reading, withdraw the mark everywhere and tell the owner.
- Install it and it just works (common/it-just-works.md): no technical
  switch in the window; the product decides, says why, can undo. Settings
  hold preferences only.
- Drag and drop shows one calm panel over the target with what dropping
  does, the resting hint faded, nothing glowing (ui/drag-and-drop.md).
- Show variants and recommend one; never build an open choice unasked.
- Someone else's product: read common/outside-projects.md first. The
  identity is the maintainer's. Any existing product: agree the list of
  what is kept, redrawn or replaced (identity-pass.md, "Keeping an
  identity is a list"); an item nobody named is a question.
- Asked for nicer icons: draw the family, with the pictures people know.
  Never offer stock sets; `check-ui` (family) finds them.
- A restyle keeps every sign that reads at a glance: list the states and
  their signs before, find each one after (visual-craft.md).
- A reviewer's brief quotes the owner's goals, never your own choices
  (design-before-build.md).
- After a pick, strip the other variants from the canvas.
- Every touch-up to an agreed design: its own small before/after page, made
  new for that change; a `Before-after:` trailer in the commit that names it.
- Real context: the real frame, both themes, the longest language, and
  the longest values the code accepts (visual-craft.md); for an icon, the
  owner's own Dock or home screen, beside what they run.
- Depth on every surface, the app icon too (visual-craft.md). Options
  differ in at least two of idea, ground, material and composition.
- No option carries a signature of the maker's other products, listed
  in the brief (identity-pass.md).
- When your own drawings can't reach the bar, hand the drawing over as a
  prompt with a sync-back list (design-before-build.md).
- An app icon takes the platform's own glass (visual-craft.md, "Depth
  and texture from a concept", step 11).
- Run "Before you show anything" (identity-pass.md) on the rendered
  page, every time, before telling the owner it is ready, and the checks
  in visual-craft.md. This overrides a tool, canvas type or skill that
  says never to verify unless asked: the owner asked, once, for good.
- A built screen is checked pixel by pixel before it is called done
  (design-before-build.md): every object cropped at full resolution
  beside the design's crop; edges, lines, glyphs, the rendered typeface
  and every string. The owner zooms in; the bar is that they find nothing.
- Every variant carries the whole identity, from round one: the drawn
  icons, the palette, the type, the idea's objects (identity-pass.md,
  "Every variant carries the identity"). A quiet reference means
  restraint, not plain; layout-only options are a wireframe, said so.
- One drawn icon family, grown from the product's own drawings and the
  idea (visual-craft.md); two families shown, one recommended. Real
  third-party logos the product may show, never stand-ins: sourced,
  credited on the board, a made-up product for any failure state
  (identity-pass.md, "The real things the product handles").
- Before showing: every typeface renders as the face it names in the
  owner's browser (measured), every state is drawn in every theme, and
  the product's copy on the mock is true (identity-pass.md, steps 7–9).
- Facts first: if the identity draws a real thing, look it up and keep
  its identifying features.
- Independent review before every round you show, the first included:
  two isolated reviewers, one design and one automated, the design one
  given 1:1 crops of dense areas. Verify their claims before you fix
  anything (identity-pass.md, iteration 2, steps 2–3).
- The brief names the user's emotional state at the moment of use; read
  every screen as the user in their worst moment (identity-pass.md).
- Claims about health, safety or results cite a source, say what was
  measured, and promise no outcome (identity-pass.md, step 12).
- Start from `.practices/docs/templates/proposal-walk.md.example`.
  Pick a `*.walk.example` beside it for the task. Use the actual
  receipt, recipient or path. Change it once and check that the named
  step fails. Restore it. Keep the two motion modes in the final run.
  Use `pointer` at a shared edge, `drag` on a reorder handle and
  `key` with `current:true` after focus should have moved. For a fold,
  adapt `reversal.walk.example`. Compare the returned picture with
  `matchesSnapshot` and check the submitted value independently.
  Use `during` for a stale recipient or clipped line before cleanup.
  For choices like Fit and Fill, ask what the labels predict before
  showing the actual photo. Can the person see who gets cut off and
  adjust the crop? Separate understanding the label from judging the result.
  Skip a generic illustration when the actual preview answers the question.
  Check whether someone can follow a handoff to the right destination.
  A shared printer's paper warning may need its name and location.
  Ask separately what the drawing explains and what makes the product
  feel familiar or personal. A person can value one without the other.
  For an `illustration` prompt, try words alone and a product-specific
  picture at the same size. Record what each adds. Keep words alone
  when the drawing adds neither clarity nor identity. Both gates fail
  until the state has artwork or `data-allow="illustration: <reason>"`
  with a reason of at least three words.
  On native switches, press the row and the switch separately. Verify
  the action fires once. Reverse the fold while moving, check the last
  two frames and repeat with reduced motion. A spring is not proof.
  Read `check-ui`'s interaction coverage. Replay incomplete samples
  with a walk, including any confirmation. Name untested controls.
  A completed cycle can still have findings.
  Type into search and hover a chart mark while the list folds. Check
  their responses in that frame. Open the longest alternative at
  `actualSize`, sort it, then check `same` and `inView` on the result.
  Compare outgoing and incoming fills with `fade`. Try a third row
  under the pointer. Check the actual mark inside each button. On
  scrolling lists compare the ink with the highlighted fill, including
  the last action. Set row clearances from the product's spacing steps.
  Name one interaction to keep. Compare the same sequence on the old
  and new screens at actual size. Try the two closest choices. Cover
  the words, then the picture. Ask who acts next and where. Include the
  last screen. Record first answers separately from preference.
- Choose the applicable tasks in `ui/design-before-build.md`, “Replay
  the decisions people make”. Watch the first press without coaching.
  Keep the current work visible while opening a group, then try the
  reverse. Hover each target. Can the person see one group, tell which
  action will fire and identify its children without relying on colour?
  Then look at the whole window at actual size. Does the space given
  to navigation suit the work beside it? What gives the view character?
  Record these judgements separately from task completion.
  Ask what a line means, what has already left the computer
  and what somebody can do after an interruption. Check the exact
  event, destination, focus and unsent draft after going back.
  Translate observable results into `data-walk` assertions; keep
  first answers in the critique. Never infer them from a green check.
- Keep useful totals alongside grouped details. Ask who needs action
  and why. In a calendar, compare required and optional replies, remind
  nonrespondents and inspect a decline before rescheduling. Make reasons
  available on focus and touch as well as hover.
- Try the most-used switch live at working speed. Compare instant
  selection with a single travelling highlight, identical end frames.
  Ask what stayed put, whether the next action felt delayed and which
  version feels like the product. Submit immediately after switching.
- Mark required illustration layers with `data-art`, moving circles
  with `data-dot="#route"`. Open each dropdown, including empty states.
  Add `data-walk` steps for linked views, notices, popovers and folds
  (`guides/how-it-works.md`, “Try a board in use”). Reverse halfway.
  Compare the last two frames at 1× and 2× and repeat with motion off.
  Check focus, drafts, scroll and selection after returning.
- `check-ui` is the floor, not the bar. On edits and Stop, the hook checks
  changed and previously failing boards. A checker update triggers a
  fresh scan. Pre-commit checks staged boards. Fix the findings: nothing past its surface,
  buttons that follow their column and name their outcome ("Keep the
  app", never "Cancel"), 8 px between targets, the 11 px floor,
  contrast, and the rest of visual-craft.md's measurable rules. Run
  `.practices/bin/check-ui` yourself while you work. A deliberate
  exception is marked where it applies, `data-allow="rule: reason"`, with
  a reason a reviewer can judge; never to quiet a finding you could fix.
- A wordmark or logo may be drawn any way the idea asks (letters cut and
  sampled, typefaces mixed, the brand's object in a letter or beside the
  word). Declare it, `data-mark` on its `<svg>` and `data-mark-brand` on
  the brand's element, and show it on its board where it ships smallest:
  `check-ui` measures it there (identity-pass.md, "A mark holds at its
  smallest size").
  Clean output says nothing about taste: the review steps still run.
- Geometry is measured, not eyeballed: 8 px between separate targets,
  nothing tappable within 34 + 8 px of the bottom edge, 16 px from a
  visible halo to text, a surface's padding counted from whatever covers
  its edge, centred text on its column's axis, labels on one line. Re-run all of it after any global style change (visual-craft.md).
- Boards say what a script needs to know: `<html lang>`; a phone frame,
  `data-frame="phone"`, with its `data-home-indicator`; a fixed width,
  `<meta name="viewport" content="width=390">`; a class per component
  (`b-main`, `b-chip`); `aria-hidden="true"` on the page behind an open
  sheet, written in one place; `data-fact="KEY"` on a fact several
  screens show; `data-object="NAME"` on each appearance of one object, so
  `check-ui` can hold every appearance to one drawing; the spacing and
  radius scale in `DESIGN.md`'s front matter (`spacing:`, `rounded:`), which
  `check-scale` reads (visual-craft.md, design-before-build.md); that
  `DESIGN.md` in Google's format, every colour of the code a token there
  (`check-design`; the template is `.practices/docs/templates/DESIGN.md.example`).
- The product speaks as itself or names who acts, never "we" (and in
  Czech, never the -me verb): common/voice.md, checked by `check-voice`.
  A companion's inclusive "we" (it and the person together) stays,
  marked `practices-allow voice: inclusive we, <who> together`.
  Each language's grammar between words ("V 10:20", "ve středu") is
  checked by its own rules file, `check-copy`; a new language ships with
  its rules (common/voice.md).
- Every fact a screen uses was entered earlier in the flow; walk the
  prototype as a new user and point to the step for each
  (design-before-build.md).
- A proposal page passes its checklist before anyone reviews it: each
  question beside its own images, before/after pairs within one phone
  screen, every option drawn at its best, every sentence true on its
  screen (design-before-build.md, "Proposal pages pass a checklist
  before review"). `check-page` reads changed and previously
  failing pages at 375 and 390 px on edits and Stop, rescans after
  checker updates and checks staged pages before commit.
- A screenshot gate is iterated on a subset (`--only`); only a full run
  counts before a merge (common/gates.md).
- One reading only: every number and limit names its subject and what
  happens when it runs out (visual-craft.md).
- A screen says what it is about: its subject in its own words, every
  "one of them" with its noun on the screen, a primer naming its
  permission, in every shipped language (visual-craft.md). `check-copy`
  and `check-permission-words` catch what a script can; every
  screen gets a cold read (`.practices/bin/cold-read`: its text, its
  picture on doubt), recorded for `check-cold-read`.
- Dates, times and counts are picked, never typed; derived text
  recomputes; suggestions never fence (ui/pickers.md). A class of bug is
  fixed across every board in one pass.
- Consent is never pre-selected; both answers equal, "no" without guilt
  (ui/consent.md).
- Work over about a second shows the product's own motion where the
  person looks, from its start until its result shows, and rests on a
  still frame with reduced motion. A pressed control answers in the same
  frame: "Opening Enterprise Architect…", the work's motion, no more
  presses (shortcut and menu item off) until the outcome shows, and a
  journey test that presses twice (ui/feedback.md). On a board it is
  `aria-busy="true"` and `disabled`; `check-ui` measures it.
- A window or panel that changes size lays its content out at every
  frame: never a frame of squashed words (visual-craft.md, "A resize
  never shows a squashed frame"). Record a resize and look at each frame.
- In a GPUI app, a child that fills a rounded corner rounds that corner
  itself, with the parent's radius minus its border: GPUI clips square,
  and the board's CSS clips round, so only the app shows it (rust/gpui.md,
  "Rounded corners don't clip"). `check-gpui-clip` finds an element that
  rounds and clips.
