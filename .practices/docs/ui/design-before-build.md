# Design before build

New UI is designed before it is built. It goes on the design (a canvas or
a proposals page) first, with variants when the choice is open. It is built
only after the choice is made, and the build matches the design one to one.
The design is kept current with the app afterwards.

## Proposals with options, then build "as chosen"

**What.** A UI change starts as a proposal: one page showing the options
(A, B, …) in place, with a recommendation. The person who owns the product
picks one. The build commit says "as chosen", and the rejected directions
are recorded with why.

**Why.** Building first and asking after wastes whole rounds of work.
Crake keeps its proposals as HTML pages in `design/proposals/` (62 files).
For example, the proposal
[d1ccaa1](https://github.com/dorhawk-software/crake/commit/d1ccaa1)
became the build
[1a726d0](https://github.com/dorhawk-software/crake/commit/1a726d0),
"as chosen". Tern does the same on a shared design canvas: variants side
by side, built after the pick. Either form works. What matters is that the
choice happens before the code.

**Apply.**
1. Draw the options where they will live, next to their real neighbours.
2. Recommend one, and say why.
3. Ask, then build the chosen one.
4. Record rejected directions in the design doc (Crake: `design/DESIGN.md`)
   in the same commit, so they aren't proposed again.

**Check.** A UI commit points at its proposal or canvas page. The design
doc lists what was rejected.

## The owner answers one question at a time

**What.** Open questions go to the owner in the agent's question dialog
([agent working rules](../common/agent-working-rules.md), "Feedback is
asked in a questionnaire"), a few per round, one per step. Each step stands alone: the page's link,
the board's name, the options in plain words, the recommendation first.
The page with the boards is for looking; the answers come from the dialog.

**Why.** On 2026-11-21 two Scops proposal pages held 22 numbered
questions. The owner asked: "can we do a questionnaire of the gazzilions
questinons and we will do them one by one?" In the dialog all 22 were
answered in six short rounds. Later a step named its board but not the
page's link. The dialog covers the chat that held the link, and the owner
wrote: "where is the link to the design? i cannot find it anywhere".

**Apply.**
1. Number the questions on the page, so each step can name its place.
2. Ask in the dialog, up to four steps a round, grouped by topic.
3. Each step carries the page's link and the board's name, two to four
   options, and "(Recommended)" on the first.
4. A question with one proposal ("OK as proposed?") still offers two
   answers: as proposed, or what should differ.
5. Save each answer to a file as it arrives, so a restart loses nothing.
   Quote the owner's free-text answers word for word in the decision
   record.

**Check.** Review: the questions live in the agent's dialog, which no
script sees. The proposal page's numbered questions are what a script
could count.

## The design holds only agreed designs

**What.** After a pick, the losing variants and their labels come off the
canvas or are marked rejected. The canvas then shows what the app should
look like, nothing else.

**Why.** A canvas full of old options misleads the next reader, person or
agent, about what was decided. Tern strips variants after every pick.

**Apply.** In the same session as the pick, delete the other variants, or
move them to a "rejected" page with their reasons.

**Check.** Every screen on the canvas matches a built screen or an
approved, unbuilt one.

## Keep the design in sync with the code

**What.** Every UI change made in code also goes onto the design, and the
other way round. Once a change is built, its mockup is replaced by a
capture of the app.

**Why.** Crake's design audit had to put two windows back to their
approved screens after they drifted
([6b26f7b](https://github.com/dorhawk-software/crake/commit/6b26f7b)). A
"before/after" built from an older mockup once looked older than the
"before", and confused the review.

**Apply.** Treat the design file as part of the change: same session, and
the same commit where it lives in the repo.

**Check.** In review of a UI commit: is the design updated?

## A project with a UI has a DESIGN.md

**What.** A project with a UI keeps a `DESIGN.md` (or `design/` or
`docs/DESIGN.md`) whose front matter declares its design in Google's
DESIGN.md format: `name:`, and `colors:`, `typography:`, `spacing:` and
`rounded:` maps holding the tokens the code uses. Without one, nothing
can be committed. It can't be turned off in a project with a UI.

**Why.** On 5 Dec 2026 an iOS app darkened its big button's orange for
contrast. Its `DESIGN.md` had never listed that orange: the design source
and the code had drifted, and no check could see it. The owner, 5 Dec
2026: "once people upgrade to latest practices, absence of design.md is a
fail and the project must define it".

**Apply.**
1. Write it from the product as it is: every colour, type style, spacing
   and radius the code uses, by the name the code gives it, with the
   owner. The format is in `.practices/docs/templates/DESIGN.md.example`;
   never copy its values.
2. Below the front matter, the prose: what each token is for, a Do and a
   Don't, and the known gaps.
3. A change to a colour, a type style, a spacing or a radius changes
   `DESIGN.md` in the same commit.

**Check.** `check-design` finds the project's UI (Swift that imports
SwiftUI, UIKit or AppKit; Kotlin with Jetpack Compose; `.jsx`, `.tsx`,
`.vue`, `.svelte`, HTML and CSS; the design boards) and fails when there
is no `DESIGN.md`, or its front matter lacks one of those keys or leaves
it empty; in a commit, also when git doesn't hold the file. Every run
says how many UI files it found, or "no UI found (…): DESIGN.md not
required". It runs in lint, on every claude-hook call and Stop, and on
every commit. No switch turns it off and no baseline holds it;
`DESIGN_EXCLUDE` leaves out paths that aren't the product's UI. Whether
the tokens match the code: the next practice's `format` and `drift`.

## A touch-up gets its own before and after

**What.** A change to a design that is already agreed gets its own small
page: that one change only, before beside after, cropped to the object
that changed. It names where to find it, on the canvas and in the app.
The page is made new for each change, never a reused overview.

**Why.** Obálka's design has 24 boards and about 70 phone screens. A
touch-up there (a postmark's waves that ran through its date) was
published as a new version of the whole canvas. The owner, 2026-11-16:
"otherwise it is very difficult to see in 70 screens where to look and
what has changed". The same fix on its own page, the app and the board
each as a before/after pair, was accepted at a glance.

**Apply.**
1. Before you change the board, keep a copy of it. In git, the last
   commit is the copy.
2. Render the board before and after at the same size and device pixel
   ratio, and crop both to the same box around the changed object. Do
   the same for the app's capture, where it is built.
3. One page: before on the left, after on the right, the place named
   above each pair (the board's title or a word to search for, the
   screen's path in the app), and the values that changed in one line.
   Both themes when the change differs between them.
4. Publish it beside the design and link it in the message that asks
   the owner to look. Several touch-ups get several pages.

**Check.** A commit that changes an existing board in `UI_BOARDS` carries
a `Before-after:` trailer naming the page (a path in the repository or an
https link). A change that doesn't alter the look says
`Before-after: none, <why, three words or more>`. `check-commit-msg`
refuses the commit otherwise (the commit-msg hook). A design kept outside
the repository, on a canvas, isn't seen by it: there, the reviewer asks
for the page. Whether the page shows that one change only is judgement.

## Read the design's source, never a picture

**What.** Values for a build (colours, spacing, sizes, radii, copy) come from the design's source: its code, its tokens, its inspector. A screenshot is only for checking the result.

**Why.** Obálka's owner, 2026-07-14: never derive the design from a picture. A port read from renders had "reinterpreted" the design in many places: a card's fill, a subtitle's missing field, an accent colour.

**Apply.** Open the design file's source and copy its literals. When the design tool has an API or a file the agent can read, use that.

**Check.** Every value in the change can be found in the design's source.

## When the agent can't edit the design: a prompt and a sync-back list

**What.** If the design tool is one the agent can't or mustn't edit, design changes go to the owner as a ready-to-paste prompt, with a status ("sent", "returned <date>", "what came back"). Differences the build had to make are listed for the design to take back. The same goes when the agent's own drawings can't reach the bar, as when the bar is material and depth.

**Why.** Obálka's design lives in a tool the owner edits; the agent fixes the code to match and hands design changes over as prompts. Its sync-back lists kept the design and the app from drifting apart. Jay's app icon went through a round of the agent's own SVG, which the owner found flat and "the same" (2026-12-07). The owner asked for a handoff instead. The prompt went to another model, which drew by script. It returned four layered studies, and the owner picked one.

**Apply.** A `design-prompts.md` and a `design-sync-back.md` beside the feature record. A prompt for an outside tool names the owner's goals in their words, the facts to keep and what to avoid (the siblings' signatures). It gives the format (layers, sizes) and lists the pictures to attach. What comes back is read before it is used, checked against the facts and the hard stop, and shown in place like any proposal. Here, "keep the design in sync" means: the design is updated in the same piece of work, by whoever may edit it.

**Check.** Every open sync-back item has a prompt sent for it.

## Match one to one, verified by screenshot

**What.** The build matches the design's spacing, sizes, colours and copy.
It is checked by capturing the app and putting it next to the design
before anyone is shown the result.

**Why.** "Looks about right" drifts. A demo mode that shows the design's
sample data makes exact comparison possible (Crake's `CRAKE_DEMO`, tern's
`TERN_FAKE` and `TERN_SHOW`). See [testing.md](../common/testing.md).

Eyes accept a line drawn twice as wide. Obálka's compose stamp has a
1 pt translucent frame; Android drew it 6 px wide on a 2.625x screen,
where an opaque one is 3. Side by side it looked right; measured, it
was not ([530f8da](https://github.com/dorhawk-software/obalka/commit/530f8da)).

**Apply.** Open the app in demo mode and capture the window. Compare it
side by side with the design, and fix the differences before showing it.
Capture sparingly: screen-portal captures flash the user's screen, so read
a window's own pixels where you can.

Then measure. Render the board at the device's pixel ratio and read rows
of pixels across the same parts of both: line weights, insets, heights.
Any image tool that dumps a row of pixels will do (ffmpeg's `crop` to
`rawvideo`, for one).

Then make the comparing a gate. Scops' screenshot match renders each
board and shoots each built screen at the same size, then compares them
object by object, on every commit. A gate that slow needs the rules in
[gates.md](../common/gates.md) to stay usable: iterate on a subset, gate
on the whole; cache by content; time every phase. Its shots follow
[the rule below](#a-screenshot-gate-launches-the-app-once).

**Check.** The handoff includes the side-by-side capture and the measured
line weights and insets of each new object.

## Pixel by pixel: the owner's eye is the bar

**What.** Before a built screen is called done, every object on it is
checked at the device's full resolution, cropped beside the same crop of
the design. The bar is that the owner finds nothing. Matching the layout
is not enough: edges, lines, glyphs, the typeface and every string are
checked one by one.

**Why.** On 2026-11-13 Obálka's owner found five faults on screens the
agent had walked, captured and called matching:

- an envelope's creases poked past its rounded corners;
- a 4 px blue rim showed above a flap that should reach the top edge;
- the search header drew a hairline its board does not draw;
- the search field had an outline and no glyph, where the board drew a
  glyph and no outline;
- every text field showed the system's Roboto, not the product's face.

Each one was visible in a capture the agent had already looked at, but
only shrunk to 800 px. The owner asked for "extreme attention to detail"
and "pixel perfection" from then on (2026-11-13). All five were fixed in
one commit, each with a test
([561d039](https://github.com/dorhawk-software/obalka/commit/561d039)).

The design can be wrong too: the board had the same crease overshoot. The
code was fixed and the board went on the sync-back list.

A fix can overshoot as well. The first one took the hairline off every
header, because the agent read the shared header class and not the
inline style each board sets on it; every board but the search's draws
the line. It went back the next day, with a test for each side
([a37862e](https://github.com/dorhawk-software/obalka/commit/a37862e)).
Check a fix against every design that shows the part, not only the one
where the fault was found.

**Apply.**
1. Capture at the device's full resolution. Crop each object to its own
   picture at 1:1 or larger. Never judge from a thumbnail.
2. Crop the same object from the design, rendered at the device's pixel
   ratio, and put the two side by side.
3. Check each object against this list:
   - **Edges.** Nothing runs past a rounded corner or a clip. A fill
     that should reach an edge reaches it, with no rim of what is under it.
   - **Lines.** Each hairline, outline and divider is in the design. Each
     one the design draws is there.
   - **Glyphs.** Each icon in the design is there, from the same family,
     in the same ink.
   - **Type.** The face that actually renders, letter by letter. Fields,
     placeholders and buttons fall back to the system font when no face
     is set.
   - **Words.** Each string appears once, in the design's wording and
     punctuation.
   - **Both themes**, and the longest language.
4. A walk that forces a state with a temporary code swap can show things
   the app never does. Say so before showing that capture, and restore
   the swap.
5. A fault in the design itself is fixed in the code and goes on the
   sync-back list ([above](#when-the-agent-cant-edit-the-design-a-prompt-and-a-sync-back-list)).
6. Each fault the owner finds becomes a test that fails without the fix
   ([testing.md](../common/testing.md), "A guard test per incident,
   proven able to fail"). A new kind of fault becomes an item in step 3.
7. Measure text line by line: each line's ink width and left edge, not
   only the paragraph's box. Type tuned to the design's ink (a weight
   and a tracking per style) sets each line's tracking from the width
   the browser gives that line.

A paragraph's box hides a line. Scops' pixel match measured each text's
box. A note's first line came out 1.0 pt narrower than the board's and
passed, because its second line was the widest. On 2026-11-21 a new
board's sentence had its narrow line widest: 1.3 pt short, a finding.
The cause was the type tuning: one tracking per text style, fitted over
all its strings. A line with another mix of letters missed by up to a
point. Tracking set per line, from the line's own browser width, made
all 29 boards match.

**Check.** The handoff names each object checked at 1:1 against its
design crop. The commit counts the owner's catches. The goal is zero.

## A screenshot gate launches the app once

**What.** A gate that shoots many screens of an app launches it once.
Each later screen is switched in place, under a debug-only flag, and
rebuilt as a launch would build it. A shot waits for the app's own ready
mark, never a fixed sleep. A guard compares a switched screen with a
launched one, and is proven able to fail.

**Why.** Scops, an iOS app, shot each screen with a fresh launch and a
2 s sleep. Over 59 shots a shot took 7.47 s: the launch 4.28 s, waiting
for a button 1.06 s, the sleep 2.00 s, the screenshot 0.09 s
(2026-11-23). The owner: "Yes, keep all 51, make shots fast". Switched in
place, a shot takes 1.26 s. A full run after a code change fell from
8.8 min to about 3 min.

**Apply.**
1. The switch lives in debug builds only, behind a launch flag. Scops
   posts a Darwin notification per scenario.
2. It rebuilds what a launch builds: the model emptied and seeded again,
   and a new identity for the root view, so no view keeps its own state.
3. Each scenario's screen publishes a ready element once it is up
   (`ready-<scenario>`, on the cover while one is shown). The test waits
   for it, then fails naming the scenario (15 s there).
4. It then takes screenshots until two in a row agree, with a limit
   that fails loudly. A capture taken mid-draw differs from the next.
5. Before shooting, the test checks the device's text size and
   appearance, and fails naming both. A wrong setting is then one
   failure, not a finding on every screen.
6. The guard: for pairs that leave state of different kinds behind (a
   view's own state, a cover, the model's), shoot B launched, and A
   launched then switched to B. Compare them below the status bar.
7. Allow 2 levels a channel, no more. Surfaces blurred in a Canvas
   dither differently from run to run, and between a fresh process and
   a used one. State left behind differs by hundreds of levels.

**Check.** The guard runs with every set of shots, and was broken once:
with the switch keeping the view tree, it failed with 1,386,033 pixels
off, worst 236 levels. Of 59 switched screens, 9 matched their launched
shots exactly, 44 within 1 level and 6 within 2. The match's findings
were the same either way: none. `check-shots` compares a live switch
with a fresh start the same way, without the tolerance
([behaviour.md](behaviour.md#a-live-switch-draws-what-a-fresh-start-draws)).

## Every spacing and radius is a step of the one scale

**What.** Every spacing, padding and radius comes from the project's
scale. The scale is declared in one place: the front matter of
`DESIGN.md`, its `spacing:` and `rounded:` maps. The code's tokens carry
the same steps by name. A value the scale lacks is a question for the
owner: add the step, or move to the nearest one. Never put the value
where the check doesn't look.

**Why.** On 2 Dec 2026 a designer the owner knows reviewed Shrike's App
Store screenshots. Its `DESIGN.md` agreed radii of 4, 6 and 18 pt and
five spacings. The Swift drew about 30 radii and 35 paddings. His point:
a design system rests on a few scales that complement each other.
Without them, nobody, an agent included, can judge one padding against
another. The rule existed, said "the lint", and nothing read Swift.
Earlier, Obálka's empty-inbox board spaced its envelope 56 and 34; the
first build hid both in a theme file the spacing lint skipped. Hidden
values are how a scale stops being one.

**Apply.**
1. Declare the steps once, in `DESIGN.md`'s front matter:
   `spacing: { row-inner: "10pt", board-inset: "14pt" }` (one per line).
2. Give each step a name in code (`Spacing.boardInset`,
   `var(--space-board-inset)`), and use the name.
3. A board or a build needs a value the scale lacks: list it with its
   nearest steps, and ask the owner once.
4. Record the answer where it lives: a new step in `DESIGN.md` and the
   tokens, or the board moved to the step.
5. An object's own geometry (an icon drawn at 24 pt) isn't spacing: mark
   it with its reason.

**Check.** `check-scale` reads Swift and CSS (`SCALE_FILES`) against the
scale in `DESIGN.md` (`SCALE_FILE`). It flags a number written as a
padding, a stack's spacing, an `EdgeInsets`, a corner radius or a
project modifier's `radius:`. In CSS: padding, margin, gap and
border-radius in px. A name passes; a name declared with a number
(`static let cardPadding: CGFloat = 18`, `--space-card: 18px`) is read
at its declaration. Zero and a pill's radius (999 or more) pass. It runs
in lint, claude-hook after edits and at Stop, and pre-commit. A project
with many findings holds them in a ratchet
(`check-scale --write-baseline`, `.practices/scale-baseline`), a count
per file and rule that only falls. Every run says how many it holds per
rule, and `check-scale --held` lists them. Marked `practices-allow scale: <the reason>`. `check-ui` (scale)
measures the boards: every margin, padding, gap and radius the browser
computed, at every width. It catches what the source doesn't show: an
em or a percentage, an inherited value, a framework's or the browser's
default. Zero, an auto margin and a pill pass. A board with a phone
frame (`data-frame`) is measured inside the frame only. Marked
`data-allow="scale: <the reason>"`; `SCALE_OFF` leaves both checks
out. Kotlin, Compose, GPUI and JS style objects aren't read yet
(ROADMAP.md).

## DESIGN.md is in Google's format, and holds every colour the code draws

**What.** The design system lives in one `DESIGN.md`, written in
[Google's DESIGN.md format](https://github.com/google-labs-code/design.md):
the tokens in its front matter (`colors:`, `typography:`, `rounded:`,
`spacing:`), the prose in `## ` sections in the format's order. The kit
adds two parts: a Do line and a Don't line naming each colour token, and a
`## Known gaps` section. Every colour the code declares is a token there,
in both themes, and every token is drawn somewhere.

**Why.** On 5 Dec 2026 an iOS app darkened its main button's upper half
for contrast. Its `DESIGN.md` had never listed the button's orange at
all. The design source and the code had drifted apart, and no check
noticed: the scale was checked, the colours weren't. The format is
Google's because agents and design tools read it, and its tokens win
where the prose disagrees. The Do's and Don'ts per colour come from the
owner's count of 134 published brand DESIGN.md analyses (4 Dec 2026):
a colour without them is a value nobody knows how to use. On an iOS
app on 5 Dec 2026, asking them of every token found 31 lines missing,
18 of them for type, spacing and radii; the owner kept the colours'.

**Apply.**
1. Take the format from the template,
   `.practices/docs/templates/DESIGN.md.example`, and the values from the
   code (see "A project with a UI has a DESIGN.md"). Name the action
   colour `primary`; give a dark theme's value its own token
   (`primary-dark`).
2. Name the radii by role: `button`, `control`, `card`, `sheet`; a pill
   is `9999px`. Native apps may write `pt` or `dp` where Google writes
   `px`.
3. Every colour token gets a `**Do**` and a `**Don't**` line naming it
   in backticks: `` `primary` ``. A type size, a spacing or a radius may
   have them too; only a colour must (the owner, 5 Dec 2026: a colour is
   misused in ways a spacing isn't).
4. A new colour in code is a new token first, with its two lines. A
   colour nothing draws any more leaves the file.
5. Say what isn't settled under `## Known gaps`, or write "None.".

**Check.** `check-design` (rules `format` and `drift`), once `DESIGN.md`
is there and declares the design, reads it (`DESIGN_FILE`, `SCALE_FILE`)
and the Swift and CSS `check-scale` reads, less the parts with a palette
of their own that `PALETTE_EXCLUDE` names (a website; each with its
reason, and every run counts them). Of Google's
format it checks: the front matter and `name:`, the format's keys only
(a typo is named), colours that parse, `rounded:` and `spacing:` values
that are dimensions, `{group.token}` references that resolve, a
`primary` colour, the sections in order and none twice, and a value
starting with an unquoted `#` (YAML reads it as a comment). It doesn't
check typography and motion values, components' properties, external
`@` references, or contrast between a component's colours (`check-views`
and `check-ui` measure contrast where it's drawn). Drift: each Swift
colour constant, resolved as `check-views` contrast resolves it
(`Color(hex:)`, `Color(light:dark:)`, RGB literals, a `UIColor` closure
per theme), and each CSS custom property or SCSS variable holding a
colour, must be a token's colour, in both themes; a translucent colour
(a shadow's `rgba(0, 0, 0, .2)`) and a value of several colours (a
gradient) aren't palette colours, and `light-dark()` is two themes. A
token no constant, literal, `.white` or `.black` draws is a finding
too, once the code's colours are all read: while any is an asset's,
whether each token is drawn isn't checked, and the run says so. The
front matter is read as the YAML the format writes: nested maps, block
scalars (`description: |`), flow maps and lists
(`colors: {primary: "#2B4C7E"}`), `{group.token}` references, a BOM or
CRLF lines; one it can't follow exits 2, never a pass. With no
`## Do's and Don'ts` section yet, each colour token is its own finding,
so a ratchet only falls as the lines are written. `check-views` and
`check-ui` read the same file through the same reader (`design_md.py`),
but not `DESIGN_FILE` yet: they say so when it names another file. An asset-catalog
colour, a system colour and a colour with `.opacity` aren't read; every
run counts them. It runs in lint, on every claude-hook call and Stop,
and on every commit. An app adopting it holds today's format and drift
findings in a ratchet (`check-design --write-baseline`,
`.practices/design-baseline`); a missing `DESIGN.md`, or one whose front
matter doesn't declare the design, is never held. Marked
`practices-allow format:` or `drift:` with a reason, in a comment on the
line or the one above. Nothing turns it off.

## Review a proposal in its place, with fresh eyes

**What.** Before a proposal is shown, it gets an independent critique (in
Crake, two isolated assessments plus a confirmation pass after the fixes).
The proposal is also answered against six questions about where it will
live:
1. Who needs it, and how often? Debug tools go out of everyday view.
2. What sits next to it? Two actions that answer the same question
   confuse.
3. What moves when its state changes? A label that changes width shifts
   its neighbours.
4. How does the user see that it's working? Progress needs its own look
   and motion.
5. Does the product already have a sign for this? Reuse it rather than a
   generic spinner.
6. What personal data could it carry? Say plainly what is in it, and let
   the user read it first.

Every option, the recommended one above all, is also read against the
spec's text. An option that contradicts the spec says so, and says how
the spec would change.

**Why.** The assessments checked proposals against the design rules, not
against their surroundings. The product owner then had to point out each
of these six for one feature (2026-10-19). The critique also caught real
faults before they reached anyone: a clipped mark, and type too small to
read.

On 2026-11-21 a Scops review page recommended a restart button where the
spec puts the restart in settings. Another board drew it at 12:10; the
spec allows it "in the evening only". The agent's own pass missed both.
The independent reviewer, given the spec's sections, quoted the lines.

**Apply.** Put the six questions into every review prompt, and answer
them yourself first. Give the reviewer the spec's sections the proposal
touches, and ask it to quote the line each option follows or changes.
Show before and after side by side.

Record one thing to keep. Show it resting, pointed at, keyboard focused
and released at the shipped size. Replay the same actions on both versions.
Ask what got worse. Crake lost a useful graph when the tray got shorter.
Try opening details during a connection and leaving them open through failure.

Ask “Which two options are easiest to confuse? Show me the difference.”
Predict the result before saving. For similar names, quiet their shared
prefix. Show what distinguishes each choice, including why a hidden path
matched. Previewing a result must leave the return journey intact.

Compare drawings with their labels covered. Ask which question each answers.
Then cover the picture. Can someone still act? At a handoff ask
“Who acts next, and where?” Record the first answers before discussing taste.
Put a single next action beside the event. Give equally valid answers equal
weight. Try no notification, a dismissal and a late success.

**Check.** The proposal page or message answers the six questions, and
quotes the spec line any option changes. Each mock records its
critique ([below](#every-mock-is-critiqued-before-its-shown-and-again-after-it-changes)).

`check-ui` and `check-page` also flag illustration opportunities on
edits, Stop and pre-commit. They recognise common English headings
and short messages in visible regions, even without mock markers.
They look for empty states, onboarding, handoffs, confirmations and errors.
A small icon alone does not answer the question. A nearby picture
at least 40 px on both axes usually does. This is a review prompt:
it cannot tell whether the picture helps or lends the product character.
The finding fails both gates. Compare both versions. If words alone
work better, record why in at least three words on
the state: `data-allow="illustration: a second picture obscures recovery"`.
Review other languages, custom drawings and later interactions by hand.

## Replay the decisions people make

**What.** Start with the same data, window and task on the shipped
screen and the proposal. Record a person's first press and first answer
before explaining anything. Keep the results separate from preference.

**Why.** Crake lost its useful history graph while shrinking the tray.
Jay's simplified list lost the boundaries between folders. Both resting
screens looked plausible (owner reviews, 14 Dec 2026).

**Apply.** Take the relevant tasks from this list. Use the
[proposal walk](../templates/proposal-walk.md.example) for the answers.

1. **Keep one interaction.** Capture rest, pointer, keyboard focus and
   release. On a chart, try the first and last marks. Outline the signal,
   not the generous target. Keep the time legible without covering data
   or moving the hosts. Open Details while connecting. Fail the connection
   without closing Details. Compare both insets as the notice grows.
   Ask what got worse. Keep a shallower graph when its history helps.
2. **Detail.** Finish “I open this view to …”. Hide it. Which question,
   decision or action gets harder? After an interruption, find the two
   sessions sharing files and the changes. For a calendar, find who
   hasn't replied and how to reach them. Compare zero, one and many
   items. Retain the shapes, groups and orientation people relied on.
3. **Routes.** List the direct destinations and returns. Count new
   detours through menus. Ask “Show me inside without leaving your work.
   Now open the overview without expanding it.” Try touch and keyboard.
   A group with no overview needs only a disclosure. Try six similar
   names without colour. How many still fit? Compare the same action's
   sign and hover in different views. Test the switch separately.
4. **Discovery.** Try a match, no answer and an unrecognised reply.
   Show a detected answer once, beside its override. Keep retry close.
   Search by app, earlier name and file type. Preview requirements.
   Show why two matches differ. Verify what the implementation can
   detect separately from what it supports.
5. **Preview.** Ask “Which two options are easiest to confuse? Show me
   the difference.” Predict before committing. A sorted list may be its
   own preview. Ask “When would you use this, and where does the result
   go?” Place an occasional summary beside the reason to use it. Name
   what gets copied and where to paste it.
6. **Drawing.** Ask “What does this line mean? What happens first?”
   Replace an invented dependency with headings naming the relationship.
   Cover the paragraphs on neighbouring explanations. Keep shared
   objects recognisable but draw paths differently from recipients.
   Compare public and internal sites, not slow and internal. Show
   waiting and reply times on the paths. Hide the picture and repeat.
   Separate testing, receiving a reply and choosing a route. Ask
   “What has already left this computer?” Show redaction on the page.
7. **Handoff.** Pause at browser, code, waiting and failure, then repeat
   with motion off. Who acts next, where? Keep one endpoint fixed. Draw
   the digits, not a guessed device. Don't promise trust before checking.
   Draw directly on the surface. Keep completed, waiting and future
   steps distinct without extra rules. Keep a failed step beside its
   reason. Compare a smaller illustration if the action moves out of reach.
8. **Requests.** Interrupt a sentence. Compare a quiet count with a
   focused question. Show the requester, evidence and consequence.
   Let the person inspect contradictory evidence. Can they identify
   the exact project, file and request? Carry the attention sign and
   tone from the list to its action. Check both themes without relying
   on colour. Allow a reply or Later. Show the destination on success.
   Keep the draft and stay on failure. Let the person request the next
   decision, then finish the interrupted sentence.
9. **Shared work.** Switch tasks, identify the checkout and open the
   editor. Which controls belong together? Try one line first. Record
   what another line buys and costs. Compare inset and flush surfaces
   with the gutter, corners and first line visible. Name both sessions,
   Current and Switch to. Explain shared edits separately. Use the
   installed editor's name and icon, the reason and exact folder.
   Identify sample data. Try Copy path beside Open with the longest
   name and Copied. Wrap cleanly. What does the popover cover?
10. **Limits.** Move from a plan to its Weekly row, then to the identically
    named row under another plan. Repeat by keyboard. Ask which plan an
    edit affects before reading the heading. Put details under their
    owner. Try removing the last limit and opening the empty picker.
    Separate the provider reading, estimated share and local warning.
    Ask what the next send does after a reset with no fresh reading.
    Unknown isn't zero. A warning isn't a ban.
11. **History and order.** Which attempt failed and what happened next?
    Count the rows opened. Compare refusal and timeout without the chart.
    Filter the list, change days and pick a hidden mark. Keep an
    explanation and reveal action. Check a decision since undone.
    Give each destination a recognisable shape, owner and separate
    controls for order, details and availability. Show the winner and
    both times. Can someone predict which job prints next?
12. **Notice.** Show it over real work at actual size. What happened?
    Where would you press? Compare expiry with reconnection. Keep the
    single next step beside its cause. Pair each equally valid answer
    with its name and drawing, even when wrapping. Keep Not now distinct.
    Which part of the picture changes the decision? Reveal the full
    paths without moving the action. Compare how much work remains visible.

**Check.** `check-page` (reviewed) returns relevant tasks for an
unreviewed or changed mock on edit, Stop and pre-commit. `check-ui`
replays the [observable assertions](../guides/how-it-works.md#try-a-board-in-use).
Only a person can answer what was understood, missed or preferred.

## A review's brief holds the owner's goals, not the author's choices

**What.** A reviewer is told what the owner asked for, in the owner's
words, what can't change and who it is for. The author's own decisions
aren't in the brief as goals. They are what is being reviewed.

**Why.** On 2026-11-29 a design reviewer's brief listed "IcoMoon icons"
among the identity to keep. That was the author's choice, not the owner's.
The reviewer, asked for anything that looked wrong or generic, had no
reason to doubt them. The owner called them ugly within minutes.

**Apply.**
1. Quote the owner for each goal. A line you can't quote is a choice of
   yours: leave it out.
2. Give the rules' files and the boards, never your reasons for a drawing.
3. Say what to report, not what you expect to hear.

**Check.** Each goal in the brief has the owner's words or a spec line
behind it.

## Every mock is critiqued before it's shown, and again after it changes

**What.** Every screen mock on a proposal or review page is critiqued in
its place before anyone else sees it: impeccable's critique, or an
independent reviewer given the spec's sections and the six questions
above. What the critique finds is fixed. The mock then records who
reviewed it, when, and a hash of the mock as reviewed, the bytes of the
pictures it shows included. A mock edited after its review, or a picture
in it redrawn, is critiqued again: its hash no longer matches. A page with
no screen mock says why.

**Why.** On 25 Nov 2026 an iPhone app's lock confirmation was built from
a proposal whose words and place the owner had agreed, while its drawing
(a grey box with a stripe down its left edge) was never critiqued by
anyone. The owner, on the device: "Was the cesta není zpět block audited
against design and impeccable? Seems kinda ai sloppy and on top of that
it contains rounding visual bug... If it has been audited why does it not
fit the style of the rest of the app? If it has not been audited, why?"
It hadn't been: the review rule above had no check, and the step was
skipped.

On 7 Dec 2026 an app icon's dark look was redrawn on a darker ground after
its review. The pictures kept their names, so the mock's markup and its
hash stayed the same. The old review would have passed. Only a second
review, which the agent chose to ask for, found that the bird's back now
vanished into the ground (contrast 1.2).

**Apply.**
1. Mark each screen mock: `data-mock="<its name>"` on the element that
   draws the screen.
2. Have it critiqued (impeccable's critique of the mock in its place, or
   an independent reviewer), and fix what it finds.
3. Run `check-page`: the finding gives the mock's hash. Record the
   review: `data-reviewed="<reviewer> <YYYY-MM-DD> <hash>"`.
4. Change the mock later, or redraw a picture it shows. `check-page`
   then says it changed since its review: critique it again, and record
   the new hash.

**Check.** `check-page` (reviewed): every `[data-mock]` carries a
`data-reviewed` record whose hash matches the mock as it is. The hash
takes in the bytes of each `<img>`, SVG `<image>` and background image in
it. A page with no `[data-mock]` says why on `<body>`
(`data-allow="reviewed: <the reason>"`, three words or more).

**Known gap:** a record can be written without a review. It names the
reviewer and the date, so the owner can ask for the critique. A mock
drawn without `data-mock` is not seen. Another site's picture is hashed
by its address, not its bytes. Pictures drawn by `::before` or
`::after`, `mask-image`, `content: url()`, an outside `<use>` sprite or a
video's `poster` are not read.

## Proposal pages pass a checklist before review

**What.** Before a reviewer or the owner sees a proposal page, its
author goes through a checklist and fixes what it finds. `check-page`
runs the part a script can. The review is then for judgement.

**Why.** Scops' proposal pages went through three review rounds before
the owner saw them (2026-11-20 to 23). Each round found what a list or a
script could have: an option's letter alone at a line's end ("C /
rozhodne"), a table that scrolled sideways at 375 px, an A about
2,100 px from its B, a 10.4 MB page. The owner chose a checklist the
author meets first (2026-11-23): the loop "greatly reduces the ability
to iterate and move the design forward".

**Apply.** Run `check-page` on the page, then `check-ui` and
`check-copy`. Then go through the list:
- **Layout, as the owner reads it on a phone.**
  - Each question sits beside its own images: the question, its boards
    and the recommendation in one numbered section.
  - Each before/after pair fits one 812 px screen at 375 px: crop to the
    band that changes, and put the pair side by side.
  - Crops are cut at an explicit offset, at the device's 2x, and drawn
    at most at half their pixel width, each linked to its whole board.
    The page stays around 1 MB (WebP). macOS' `sips -c` crops around the
    centre whatever offset it is given: crop a decoded PNG instead.
  - No one-letter word ends a line where the language ties it, an
    option's letter included; nothing scrolls sideways at 375 or 390 px.
  - `<!doctype html>` first, and `<meta charset="utf-8">`.
- **Options, a fair choice.**
  - Every option is drawn, at its best. The owner can't judge a sheet
    nobody drew.
  - Rivals sit over the same screen and state, the option's letter in
    the caption.
  - Each "before" is the alternative being decided.
- **Content, true and per the spec.**
  - Every sentence is true on each screen it would show on.
  - Each row's label promises what it records: name the event it writes.
  - A recommendation follows the spec, or says what it changes
    ([above](#review-a-proposal-in-its-place-with-fresh-eyes)).
- **Each language's rules.** Every form the copy can take (gender, case,
  the person addressed), any number of people or items, and the
  product's own names and words, as its copy rules say
  ([voice.md](../common/voice.md#each-languages-grammar-is-checked)).
- **Order.** Ask which rows a screen offers before how its words name
  them. Each question says which earlier answers it depends on.

**Check.** `check-page` reads each page in `UI_PAGES` (by default
`design/proposals/` and `design/changes/`) at each width in
`PAGE_WIDTHS` (375 and 390 px): `sideways`, `one-letter-end` (in a
language whose copy rules tie one-letter words), `image-width`,
`image-pixels`, `doctype`, `charset`, `lang`. It runs from claude-hook
after edits and on Stop, and from pre-commit. The rest of the list is
the author's, and the reviewer's.

## Every fact a screen uses was entered earlier

**What.** When a screen relies on data ("start Wednesday, after
swimming"), the flow that reaches it contains the step where the person
gave that data, or where the app got it, with consent. A fact two screens
show comes from one source, so they never disagree.

**Why.** Scops' onboarding step "Kdy začít" (when to start) recommended
"Wednesday evening, after swimming", from the week's events (2026-11-16).
But onboarding never asked for events: they lived only in the Týden
(week) tab. Every board was right on its own; the flow wasn't. The same
screen said "three days with no morning events after Wednesday", while
Týden had a vaccination on Friday at 9:15: two screens disagreeing about
one fact.

**Apply.**
1. For each screen, list the facts it shows or decides from. Beside each
   one, write the step that supplies it: the person's input, the phone's
   calendar, a default.
2. Walk the flow in the prototype as a new user. A fact with no earlier
   step means a missing screen, not a copy fix.
3. The demo data is one story. A fact shown on two screens (an event, a
   time, a name) comes from one source in the generator, never typed
   twice. Mark it where it is shown, `data-fact="swim-time"`.
4. A step that collects data used later may be skipped ("Teď nic pevného
   nemáme", nothing fixed yet). The later screen then has a designed
   state for no data.

**Check.** `check-copy` (fact) compares every element marked
`data-fact="KEY"` across all the boards, per language: one fact, one
wording. A board changed alone is still compared with all the others.
Whether a step supplies each fact is the click-through walk: for each
screen that recommends something, the reviewer asks "where did this come
from?" and points to the step.

## Every control records an event or only navigates

**What.** Each button or choice on a board either records an event the
spec's event table lists, or only moves to another screen. A choice that
changes what happens next and records nothing is a finding.

**Why.** An event-sourced app rebuilds its state from what was recorded,
and only recorded events reach a second device. Scops' audit of
2026-11-21 found choices that recorded nothing: keeping the evening at
20:50, declining a phase offer, adding a waking nobody tapped. Each was
forgotten on restart, and the other parent's phone never learned it.

**Apply.**
1. Give each control on a board its event, or mark it as navigation.
2. A choice with no event in the spec is a question for the owner:
   which event records it.
3. The spec's event table names the buttons that write each event.

**Check.** todo: a check reads every button on the boards and matches its
label to the spec's event table or a navigation mark; a button left over
fails.

## Cross each new event with each state before asking

**What.** Before the first question of a round, cross each new event or
control with each state it can happen in. Every pair the spec doesn't
answer is a question in that same round.

**Why.** Scops' audit of 2026-11-21 asked the owner 22 questions. Writing
the answers into the spec found 8 more, those answers found 4, and those
found 3. Each was a pair nobody had crossed: undoing a pause during a
wait, then during a visit, then during an extra visit. Four rounds of the
owner's time went on what one table would have shown.

**Apply.**
1. List the states (screens or engine modes) and the new events, as a
   table.
2. In each cell write what the spec says happens, or "undefined".
3. Ask about every undefined cell in the round, grouped by event.
   Recommend the answer of the nearest decided cell.
4. A reference engine fails loudly on an undefined pair, naming it,
   instead of guessing ([not-now.md](../common/not-now.md), "Fail loudly
   instead of a silent stub").

**Check.** todo: in a project with a reference engine, a test enumerates
every state and event pair and fails on one the engine doesn't define.
Whether the questions cover the table is review.
