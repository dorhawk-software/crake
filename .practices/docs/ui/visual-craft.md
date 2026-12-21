# Visual craft

The rules for drawing an interface that looks made, not generated. They
apply to any product and any toolkit. The process that uses them is in
[identity-pass.md](identity-pass.md). Entering dates, times and numbers
is in [pickers.md](pickers.md); asking for consent is in
[consent.md](consent.md); showing work under way and answering a press
is in [feedback.md](feedback.md).

Many of these rules are geometry: a gap, a distance from an edge, an
axis. A person reviewing a scaled-down board cannot see a 2 px gap, and
a script finds it in seconds. So each geometry rule's check is a
measurement, and the reviewers also get 1:1 crops of the dense areas.

The measurements run on their own: `.practices/bin/check-ui` renders
every design board (`UI_BOARDS`, `design/**/*.html` by default) in
headless Chrome, at each width and in light and dark. It runs after every
edit to a board and before the agent's turn ends (claude-hook), before
each commit (pre-commit), and in CI. Its findings go back to the agent,
grouped by rule, each with its fix. A deliberate exception is marked in
the board, `data-allow="rule: the reason"`, and a mark without a reason
is a finding too. Boards that newer rules fail, such as an archived
proposal page, can be held by a ratchet: `check-ui --write-baseline`
writes `.practices/ui-baseline`, a count per board and rule that may only
fall. Every run says how many findings it holds, and `check-ui --held`
lists each one with its fix. What it checks, and what is still a reviewer's, is in
[ENFORCEMENT.md](../ENFORCEMENT.md). A board drawn at a fixed width (a
390 px phone) says so, `<meta name="viewport" content="width=390">` or a
`canvas.json` beside it, and renders at that width only. A board with no
dark rules renders in one theme. The words on the boards are checked too,
for their language's grammar, by `check-copy`
([common/voice.md](../common/voice.md#each-languages-grammar-is-checked)).

Each rule names the incident behind it. Product details are labelled
examples.

## Tone, not outlines

**What.** Separate things with tone, shadow, type and spacing, not with
borders and boxes. Anything at rest gets a step of tone. A line means
focus, and nothing else. Floating surfaces (menus, popovers) carry a
shadow, not a hairline. Lists stay unboxed. Nested cards are always
wrong.

**Why.** The owner warned that putting everything into boxes and borders
is an AI tell, and design review tools flag it. Tern's audit found 1 px
rings on resting tabs, secondary buttons, time pills, per-message actions
and palette chips, and a hairline around every popover. The owner took
the tone-only version of all of them.

**Apply.**
1. Resting control on the page background: fill it one tone step darker
   than the background. On a white sheet: one step darker than white.
2. Selected: a strong fill (ink, or the accent), never a ring.
3. Focus: a 2 px line in the ink or accent colour. This is the only
   ring.
4. Keep a ring only where it carries meaning: an unticked checkbox,
   today's date in a calendar.
5. Floating surface: a two-layer shadow (a tight one plus a soft one), no
   hairline. In the dark theme, also lift its fill one step above the
   ground, so its edge holds where shadows are weak.
6. Before showing a design, count every border. Justify each one that
   remains, or replace it.
7. Draw a ring that carries meaning (today, focus, the selected item)
   with a property no global layer owns: `outline`, not `box-shadow`.
   Scops' depth layer (2026-11-15) set `box-shadow` on every button. It
   erased the ring that marked today in the date picker, and nobody saw
   it until a screenshot.
8. After adding a global layer (depth, shadows, a theme), check every
   meaningful mark it could touch: today's date, focus, the selected
   item.

**The counter-view, weighed and kept.** Most published brand design
systems disagree. Of 134 brand DESIGN.md analyses counted on 4 Dec
2026, 46 separate surfaces with hairlines and 12 by tone alone. The
owner kept this rule (4 Dec 2026): those files describe marketing
sites, where a hairline frames a block of copy, not an app screen
where every box adds noise. A project whose identity is drawn in lines
(a blueprint, a ledger) records that in its DESIGN.md and marks its
rings with their reason.

**Check.** `check-ui` (ring) flags every ring drawn with `box-shadow`.
Search the styles for borders: each one left is a focus ring, a checkbox,
or has a written reason. After a global layer lands, a capture of each
meaningful mark still shows it.

## Every stroke end matches

**What.** Every end of a drawn mark uses the same cap as its family,
usually round, at every zoom. Connecting lines are drawn under the marks,
never over them.

**Why.** On Crake's timeline, a branch had a flat end where it left the
line and a round end at its tick. The line's segment was drawn over the
branch's round cap. The owner zoomed in and caught it: both ends must be
round, "to match the roundness" of the logo.

**Apply.**
1. Set the cap and join once for the whole icon family (for example
   round and round), and use it on every path.
2. Draw connecting lines first and marks on top.
3. Zoom to 400 % on every mark before showing it. Look at each end.

**Check.** A zoomed capture of each mark, with every end the same shape.

## One object, one drawing

**What.** An object that appears in several places is drawn the same way
everywhere: the same proportions, line weight, corner radius and details.
If it moves from one place to another on screen, it must stay the same
thing.

**Why.** Tern's bird carries a letter onto a pile while mail downloads.
The carried letter was the bird's own icon letter: almost square, with a
5 px line. The pile was flat envelopes with a 1.6 px line. Once the
letter landed it looked like a different object. The owner: it "looks
weird, like the brought envelope is designed completely different from
the rest". The fix drew one envelope, in a 3.5 px round line, for both
places.

**Apply.**
1. List every object that appears in more than one place or that moves
   between places.
2. Give each one drawing, in one source file, at one line weight in
   pixels. Choose a weight that sits well next to the marks it travels
   with.
3. When an object scales, keep its line weight in pixels. Do not let the
   line scale with it.
4. Animate the object itself from place to place. Never swap it for a
   different drawing at the hand-off.

**Check.** Put every appearance of the object side by side at its real
size. They read as the same thing. On the boards, mark each appearance
`data-object="<its name>"`: `check-ui` (object) measures each one's line
weight in screen pixels, its proportions and its corner radius for its
size, on one board and across boards, and flags an appearance drawn
otherwise than most.

## A drawing over an object reaches its edges

**What.** Folds, seams, tints and sheens drawn over an object span the
object's whole box, not the room left inside its padding. A line that
runs to a corner ends on the corner.

**Why.** Obálka's envelope draws two folds from its bottom corners. The
drawing sat inside the envelope with a width and height of 100 %. In
React Native those resolve inside the padding. So each fold started 16
to 18 px in from its corner, on every envelope in the app. Tests passed
and the shape looked right at a glance. The owner saw it on a phone: the
creases were "borked".

**Apply.**
1. Put the drawing in its own layer, pinned to all four edges of the
   object (absolute, 0 on every side), outside the content's padding.
2. Size the drawing to that layer. Never size it from the content box.
3. Give the drawing the object's own outline in its coordinates: the
   corners in the path are the object's corners.
4. Check this on every object that carries a drawing, not just the one
   that showed the fault. One shared component fixed three screens.

**Check.** A full-resolution crop of each corner where a line ends. The
line meets the corner, with no gap. A test asserts the drawing's layer
has no padding and sits at 0 on every side.

## A line weight per family

**What.** Marks shown together share a line weight. A mascot drawn at
64 px and the 16 px icons beside it are different families. Each family
has its own weight, chosen on purpose.

**Why.** The envelope incident above. A thin object next to a heavy
mascot reads as a wisp. A heavy object on a thin pile reads as a foreign
body.

**Apply.** Write down each family and its weight: icons (for example
2 px at 24), the mascot, the objects the mascot handles. Check new marks
against the list.

**Check.** The design doc lists the families and their weights.

## A drawn icon set, grown from the idea

**What.** Every icon in the product comes from one drawn family. The
family grows from what the product already draws (its site, its app
icon, its printed material) and from the objects the idea is about. Stock
icons, or a mix of sets, are a placeholder, not a design.

**Why.** A proposal's screens kept the mark rare, as the identity pass
asks, and used system symbols everywhere else. The owner's verdict: "Where
are some icons? That adds identity to the app." With the mark held back,
the icons are the part of the identity the user sees on every screen.

On 2026-11-29 a tool's screens were drawn with its own icon font, two
stock sets mixed, "to keep the identity". The owner called the icons ugly.
The agent offered swaps within the font, then three stock families, all
with this rule already read. The owner: "bruv, design your own icons (:".
The 42 icons were then drawn as one family, with the logo's rounded
corners and the pictures people knew. `check-ui` had passed every version: it asked only
whether a button had an icon, never whose it was.

**Apply.**
1. Facts first: collect the product's existing drawings and note their
   line weight, caps, corners and colour. Keep what identifies them.
2. List every icon the screens need, from the inventory, not from memory.
3. Pick the family's rules: grid (for example 24), weight (for example
   2 px), caps and joins, fill or line, the one colour and when it changes.
   Give the idea's object (the thing the mark carries or hands over) a
   place inside the icons that are about it.
4. Draw at least two families, each over the whole list, and recommend
   one. Show each at its real sizes, in both themes, and in a real screen.
5. Third-party marks (bank, card or store logos) are not redrawn. Use the
   real ones the product already has the right to show, each on its own
   neutral tile, and say where they came from.
6. Use icons generously. Every settings row, list item and main button
   carries one from the family. On Scops (2026-11-14) the owner asked
   for icons everywhere, settings first.
7. Keep one map from action to icon in code, with no default. Its lookup
   fails loudly when a label has no icon, so a new button without one
   breaks the build, not the review. On Scops (2026-11-16) `check-ui`
   found 189 buttons without an icon. Most were quiet text buttons,
   written by hand 16 times in three weights. The fix was one `ghost()`
   component and that map.
8. A single choice is a `role="radiogroup"`, not a row of buttons: chips,
   month and year grids, day grids, quick times, method cards. It is the
   right meaning for a screen reader, and `check-ui` treats the group as
   one control, not as many main buttons without icons.
9. Declare the family on the board: `data-family="NAME"` on its sprite.
   An existing product's pictures can stay while the drawing changes: a
   house stays a house. Swapping one stock set for another isn't a pass.

**Check.** No icon on any screen is a system or stock symbol unless the
design doc says why. Each icon of the family, side by side at 24 and at
48, reads as one hand. The weight is in the families list above. A
list row or button without an icon has a written reason. `check-ui` (icon)
flags every button with words and no icon that draws anything, unless it
is marked `data-allow="icon: …"`. `check-ui` (family) flags an icon font's
glyph, a drawing that names its stock set (`class="lucide …"`), and, on a
board that declares its family, a glyph from anywhere else. **Known gap:**
a stock drawing pasted as bare paths names no set. Reviewers look for it. The options of a segmented control
(`role="tablist"` or `role="radiogroup"`) are no main buttons and aren't
flagged.

## A glyph keeps one ink

**What.** A glyph is printed in one ink. Its second colour, an offset
plane or a fill, is a tint of the stroke's own hue, or a neutral (white,
grey, the paper). Two hues never meet in one small glyph.

**Why.** Obálka's offset glyphs print a pale blue plane under every
stroke. Under a black stroke it reads as print. When the bin on a
neutral "Smazat" button turned red, its blue plane stayed, and the
owner saw at once that the red and blue fought (2026-11-16). On the red
danger button the same bin looked right, because its plane there was
white over red: one hue.

**Apply.**
1. When a glyph takes a colour (danger, success, a link's blue), its
   plane takes a faint tint of that colour, not the family's default.
   Obálka's danger bin: the danger red at 20 % (light) and 26 % (dark).
2. On a filled button the plane is white or black at low alpha, so it
   takes on the button's colour.
3. Give each coloured plane a theme token beside the ink it belongs to,
   so a new colour can't forget its plane.
4. A two-colour drawing that is a mark, not a glyph (the logo, a flag),
   is filled, not stroked, and isn't held to this.

**Check.** At 18 to 48 px, every glyph reads as one colour family.
`check-ui` (ink) flags a glyph of 64 px or less whose stroke and any fill
are two distinct hues (each with chroma of at least 0.12, more than 45°
apart), including symbols drawn through `<use>`. A glyph that is meant
to carry two colours is marked `data-allow="ink: …"`.

## Depth and texture from a concept

**What.** Every surface a person sees has depth and, where the
identity allows, texture: a screen, a board, the app icon. The depth
comes from one concept that belongs to the product. It never comes from
generic shadows or from another product's signature. An app icon's
depth comes from the platform's own material (step 11).

**Why.** The owner found Scops, a baby-sleep app, "very flat, without
detail" (2026-11-14). The first depth round looked alike in all three
directions. The chosen one was Scops' own: the owl's night lamp lights
the screen. The owner rejected split-flap clock tiles, because they are
the signature of Shrike, another Dorhawk product.

Three weeks later Jay's app icon repeated all three (2026-12-07). Its
three options were flat, alike but for the bird's pose, and each sat on
a dark tile like Shrike's. The owner: "way too much like shrike, dark
background and then some bird … our icons look 'the same', need better
touch". This rule then said "a mobile design", so nothing sent the agent
to it for an icon.

**Apply.**
1. Name the concept first, from the product's own story. Scops: the
   owl's lamp. Obálka: sheets of paper with weight.
2. Let the concept decide the light and the layers:
   - which way the light falls;
   - what glows, what is raised and what is pressed in;
   - what overlaps what (the owl sits over the edge of a card).
3. Make controls feel touchable: a raised primary button, a pressed-in
   selected state.
4. Keep texture quiet: a fine grain over the screen, and a material
   detail on the mascot (the owl's feathers).
5. Show two or three depth directions on the same screens. Make them
   differ in at least two of: the idea, the ground, the material, the
   composition. Jay's three icons differed only in the bird's pose, and
   read as one.
6. Never borrow another product's signature element. Compare with the
   references before you show anything.
7. Shadows fall away from the light. Scops' green buttons had a glow
   that blurred 8 px above their top edge. The owner asked whether the
   soft top and sharp bottom were intended. They were not.
8. A glow is not depth. Scops' lit beads had an amber glow with no
   offset (2026-11-16). It gave 32 shadow findings and 20 halo findings,
   and it fogged the label "hotovo 5 min" beside it. Now a lit bead shines
   by its own gradient, with a small shadow that falls down. It still
   reads as lit, and nothing around it is fogged.
9. A bottom sheet casts no shadow upward. Light comes from above, so a
   raised sheet's shadow falls behind it, where nobody sees it. Separate
   the sheet by tone, the scrim and a 1 px top highlight
   (`inset 0 1px 0`). Scops' sheets cast `0 -18px 50px` upward.
10. A ring that means something (focus, the selected item) is an
    `outline`, never a `box-shadow` of `0 0 0 1px`.
11. An app icon takes the platform's own material. On Apple's platforms
    since 26, build its layers for Icon Composer and let its glass, rim
    light and shadow give the depth. Leave them out of the drawing:
    drawn twice, they double. Jay's icon was rebuilt so (2026-12-07),
    its drawn rim highlight and shadows taken out.

**Check.**
- Each depth effect is explained by the concept in one sentence; an
  app icon's glass is the platform's.
- Nothing on screen is recognisable as another product's signature,
  checked against the brief's list of the maker's other products
  ([identity-pass.md](identity-pass.md#identity-first-before-the-first-screen)).
- The directions differ in at least two of idea, ground, material and
  composition.
- No glow or drop shadow reaches above the top edge of something lit
  from above. There it reads as a blurred edge. `check-ui` (shadow)
  flags a zero-offset halo, a shadow that falls up, and one whose offset
  is under a quarter of its blur; a glow the concept explains is marked
  `data-allow="shadow: …"`.
- Text still passes contrast on every raised and pressed surface.

## The system's own sign for the system's own act

**What.** A control that stands for something the operating system does
shows the sign that system uses for it. Unlocking shows Face ID's face on
an iPhone and a fingerprint on Android. Sharing shows each system's share
sign. The sign is drawn in the product's own icon family, not taken from
a stock set.

**Why.** Obálka's lock screen board drew the Face ID face, on an iPhone
mock-up. Built as it was, Android phones that unlock with a fingerprint
showed a face (2026-11-12). The owner's rule: the platform's own sign
reads as native. The first fix took a stock fingerprint, which no longer
matched the board's face; both are now drawn in one frame at one weight
(1068694).

**Apply.**
1. List the controls that stand for a system act: unlock, share, open in
   another app, add to the calendar, the system's settings.
2. For each, draw one glyph per system, in the product's family: the same
   frame, line weight and stroke ends. The system changes what is drawn,
   never how.
3. Choose the glyph in one place, by the platform, with the platform as
   an argument so a test can ask for each.
4. A board drawn for one system shows that system's sign; note the other
   system's on the canvas, so the design holds both.

**Check.** A test renders each such glyph for every platform and expects
different drawings in the same frame. Walk the screen on each platform
and look at the sign.

## The illustration and its badges paint

**What.** Every necessary part contributes visible pixels. Keep familiar
objects still and change what explains the difference.

**Why.** Crake’s notification and tray reserved space for two birds.
Both were invisible on the owner’s Mac. The external masks failed.

**Apply.** Show Fit and Fill with one photo and one frame. Fit leaves
margins. Fill crops the edges. Keep the labels useful without the picture.
Hide the drawing. Does anything get harder to understand? Does the
product lose something people recognise or connect with? Record those
answers separately. Leave out a drawing that does neither job.
Keep the frame fixed; animate the photograph only. Preview the choice
without saving it. Back keeps the draft.
For an adjustable crop, try wheel zoom, a two-finger pinch and the
keyboard. Hold the point under the pointer or fingers still until a
photo edge reaches the frame. Let the person reset the crop.
For a handoff, keep one endpoint still. Show which machine needs attention.
Never draw a closed lock before verification or suggest a preview sent data.
Mark a small but essential part separately, for example
`<circle data-art="warning" cx="16" cy="8" r="4"/>`.

**Check.** `check-ui` (artwork) compares screenshots with and without
each layer in the initial viewport. It checks `data-art` and, inside
mockups, images, CSS masks, SVG images and viewBox drawings at least
20 px on both axes. It skips clipped, hidden and inert content.
Automatic slider checks remove marks together when names and bounds
match and an ancestor uses a clip path. Explicit `paint` steps check
individual targets. Move the slider to each end to check both versions.
Runs on edit, Stop and pre-commit. An omitted element needs a walk
expectation. Open the delivered file in both themes. Cover the words,
then the picture. Ask what changed and who acts next each time.

## A moving mark stays on its route

**What.** Keep the mark round, centred on the path and above every line.

**Why.** In Crake a stretched drawing flattened dots. Later lines
painted across them. Jay’s shifted separator pinched at the shoulders.

**Apply.** Draw paths first. Measure after layout, in screen coordinates.
For a curved gap, share one centre between the arcs. A 4 px cap and a
6 px cutout leave 2 px of the real surface visible, even on hover.

**Check.** `check-ui` (diagram) measures SVG circles marked `data-dot`
and those with `animateMotion`. Use `data-dot="#route"` for a path.
It checks diameter spread, distance to the route and centre hit order
at rendered sizes. It seeks SVG `animateMotion` dots from their actual
start through quarter, half and three-quarter time. At candidate
crossings, it compares the centre pixel with and without the later
line. It repeats after a live resize. The agent hook and pre-commit
run it. Review motion between samples, unresolved event starts, masks
and the painted gap in both themes.

## Neighbouring controls explain their states together

**What.** Keep a common label column and the ink of each action readable.
Give the active row and the row under the pointer distinct edges.
Within one row, show that the disclosure and name belong together.
Highlight the pair quietly and make the exact target clear. Show
children by depth or a branch line, even without colour.
For a text-first list, align its heading with the labels. Let the
highlight extend past both. Inspect the scrollbar at both ends: if
the track looks cut off, try letting the list surface show through.
Check the list again when an overlay thumb disappears. Compare both
outer margins. Reserve clearance inside the existing padding where it
fits, so the rows don't shift as the thumb appears or fades.

**Why.** In Jay, a missing project picture moved the label. An enabled
reply looked disabled because its arrow kept its own muted colour.
Crake drew separators through a rounded highlight. The owner spotted
all three in the 14 Dec 2026 proposals.

**Apply.** Reserve the same space for a picture, an initial and a blank.
Keep the distinguishing end of a shared name visible. Inset the fill
inside the hit area. Remove both separators that touch a highlight.
Try the first, middle and last rows. Keep the selected row while
pointing at its neighbours. Leave room around the mark and the action.
Crake used 10 px vertically, 8 px between fills and 12 px beside the
scrollbar. Choose the spacing steps for the product.

For a picker, compare the label's leading space with the arrow's
trailing space. For search, surround the whole field on focus. Include
the magnifier and Clear. Keep an enabled icon at 3:1 against its fill.
Test the longest title with the action visible, the narrowest size and
the dimmed state. Compare the row and its switch separately.

**Check.** `check-ui` runs on edit, Stop and pre-commit. In semantic
lists or `data-row` siblings, `column` compares three or more peers
at the same depth and width. Name the text with `data-label` when
the last span is not the label. `highlight` and `divider` check
rounded fills, touching rows, scrollbar clearance and horizontal rules.
The pixel check samples up to 24 active semantic rows. It removes
content, then the broad fill, comparing three crops. A focus outline
doesn't count as a separator. A fill on a pseudo-element still counts.
Set [list-specific clearances](../guides/how-it-works.md#try-a-board-in-use)
when the product needs more than 2 px vertically or 1 px between fills.
`names` estimates indistinguishable ellipses in navigation, lists and
toolbars. `picker-inset` measures listbox triggers with a trailing SVG.
It compares painted ink too. `room` checks both ends of a toolbar
button for a mark closer than 4 px to the edge.
`focus-ring` clicks and Tabs into up to six search inputs. It checks
inner outlines and new solid spread shadows inside a drawn wrapper.
It compares the field before and after focus for horizontal strokes
joined by sides inside the wrapper. Review other shapes and Tab order.
`icon-tone` compares a single-colour inline SVG with its button's
ground. It composites translucent fills over solid backgrounds and
includes SVG group, fill and stroke opacity. For filters, menu actions
and declared input states it compares painted pixels with the bare
button. A strongest pixel below 2.5:1 flags a clearly faint mark beside
readable text. The computed colour threshold remains 3:1. Multicolour
drawings need review. `linked` checks selected tabs against their panels.
Review complex artwork, overlay scrollbars, native arrow pixels,
bidirectional text and whether the distinguishing detail is meaningful.

## Measure the ink inside the box

**What.** A mark reads centred, an axis stays continuous and the outer
mask of a layered picture clips the whole scene once.

**Why.** Crake's font × sat low. Clearance round a signal cut holes in
the shared axis. Jay's sky leaked through a dark corner (14 Dec 2026).

**Apply.** Use symmetric strokes with equal gaps. End a mark's clearance
at the axis, then paint the axis last. Clip the complete scene instead
of separately rounding each image layer.

**Check.** `check-ui` (artwork, on edit, Stop and pre-commit) takes
1× and 2× crops. Put `data-centred` on a symbol's intended box,
`data-baseline` on a continuous horizontal line, or `data-mask-once`
on the clipping parent of full-size layers. The first two compare
against the crop without that layer. The third compares corners
against the same composite with square direct children. Review
antialiasing on the shipping display and optical corrections by eye.
For a continuous part-and-total bar, use `data-cap-gap="2"` on the
track and `data-cap` on the right segment. A 4 px cap and a 6 px
cutout share a centre. Vary the ground under the seam. The tip and
both shoulders must reveal the same clearance. A painted stripe fails.

## Compact, not breathy

**What.** Content or the main control starts right under the window's
header. Decoration takes only the room it needs and overlaps the chrome
instead of pushing content down. Boards and proposal pages end where
their content ends.

**Why.** Drafts kept coming out "breathy". One inbox proposal's decorative
flap took about a fifth of the screen before the first control. The owner
has corrected this on three products. These are tools people open to get
something done.

**Apply.**
1. Look at the top 200 px of every screen. Anything there that isn't
   content or a control needs a reason.
2. Use the smaller of two spacing steps when unsure.
3. Measure the content's height and size the board to it.
4. Compare at the shipped window size. Crake’s 140 and 130 px boxes
   grew to 266 and 400 px without explaining more. Put the space
   towards destinations and rates. In a notice, move the action beside
   its cause. Hide optional detail before shrinking the target.

**Check.** No band of empty space above the first content, and none at
the bottom of a board.

## A row is as tall as what it holds

**What.** Spare height goes to one place the design names, never into a
row, a card or a gap between two pieces of content. A sheet is as tall
as its content, up to the screen. A demo's stand-in stretches the way
the real thing does, so its pictures show what a phone shows.

**Why.** On 2026-11-30 an iPhone app's sheet drew its two rows 154 pt
tall each, for one line of text. The system's app-name label
(`Label(token)`) takes all the height it's offered. The demo drew plain
text there, which doesn't, so every picture and audit was of a compact
sheet. The audit also ran on a small phone at a large text size, where
no height is spare. The rule above this one was written and nothing
measured it. The owner found it: "way too much whitespace". With the rows
fixed, the full-height sheet still left about 250 pt empty above its
button.

**Apply.**
1. Fix the height of a view that takes what it's offered, once, where
   it's drawn: `.fixedSize(horizontal: false, vertical: true)`.
2. Measure a sheet's content and give the sheet that height
   (`.presentationDetents([.height(measured)])`). It scrolls only once it
   can't grow. Keep the room of what arrives later, so it doesn't jump.
3. Give a stand-in the real view's layout (`.frame(maxHeight:
   .infinity)`), not only its words.
4. Shoot each screen on the tallest phone, at the standard text size, with
   one row and with several.

**Check.** `check-bands` measures the pictures the UI tests keep. A band
between two pieces of content, over 48 pt, where each row of pixels
repeats the one above, is a finding. A screen meant to be emptier is
listed with its reason. `check-ui-tests` fails an audited app where no
script runs it. `check-views` (stretch) finds a `Label` made from a
Screen Time token whose height nothing fixes; both run in lint,
claude-hook and pre-commit. Whether a stand-in is laid out like the real
view is review.

## Nothing runs past its surface

**What.** Every button, label and line sits inside the surface it is
drawn on: the panel, the card, the window. Nothing is cut off by a box
too small for it. This holds at every width the board is shown at, and
in both themes.

**Why.** The Windows-app runner's folder panel (2026-11-15) got an icon
on "Allow All of Documents", as the icon rule asks. The row grew 3 px
wider than the panel, and "Not now" stuck out past its left edge. The
agent called the board ready. Its own overflow script measured only
height, and its gap check only left to right, so both passed. The owner
saw it in five seconds. The rule was written, under "Pixel by pixel",
but no script measured it.

**Apply.**
1. Let a row of buttons wrap, or make its surface wide enough for the
   longest label in the longest language.
2. After adding anything to a row (an icon, a word), measure the row
   again at every width.
3. A badge or tooltip that hangs over an edge on purpose, or a list
   drawn mid-scroll, is marked in the board with its reason:
   `data-allow="contain: the count badge sits over the corner it numbers"`.
4. A board's CSS clips to rounded corners; GPUI clips to a rectangle. In
   a GPUI app, a child in a rounded corner rounds that corner itself
   ([rust/gpui.md](../rust/gpui.md#rounded-corners-dont-clip)).

**Check.** `.practices/bin/check-ui` measures every element against the
surface it is drawn on, and every clipping box against its content, at
each width and theme. A surface that clips is measured once, by clip, so
one `data-allow="clip: …"` covers a screen drawn mid-scroll. It runs after every edit to a board, before the
agent's turn ends, and before each commit.

## A word keeps room inside its shape

**What.** A word drawn on a filled or edged shape (a chip, a tag, a
button, a card) keeps at least 6 px from the shape's left and right
edges, at every width and in every language. A shape that holds one
word grows with it: side padding, and a column never narrower than the
word (`minmax(max-content, 1fr)`), not `minmax(0, 1fr)`. A page that
fits itself to the screen (`width=device-width`) is measured at a
phone's widths as well as a desk's.

**Why.** A product site's ladder of five chips, equal columns with no
side padding, drew its longest Czech word edge to edge on the owner's
iPhone at 390 px, and 3 px past its chip at 375 (8 Dec 2026). It fitted
in English on a desk. Nothing ran past its surface: the chip stayed in
its row, only the word left the chip, and no gate had laid the site out
at a phone's width.

**Apply.**
1. Give a chip side padding of 6 px or more, from the scale.
2. Let a row of word chips size its columns from the words
   (`minmax(max-content, 1fr)`), and wrap or shrink the type a step
   below the smallest width before the words touch.
3. Measure the longest word of every language at 375 and 390 px.
4. A single glyph (a split-flap digit, an avatar's initial) fills its
   tile by design and isn't measured, and an inline highlight is skipped
   on its own. A block or inline-block highlight drawn tight around its
   words on purpose is marked:
   `data-allow="room: the marker hugs the quoted words"`.

**Check.** `.practices/bin/check-ui` (room) measures each line of text
against the nearest shape it's drawn on (a fill or an edge) and names
the word, the shape, the side and the room left. Left out: a single
glyph, an inline element, covered text and a shape that scrolls. Pages
that fit the screen (`width=device-width`) render at `UI_PHONE_WIDTHS`
(375 and 390 px) as well as `UI_WIDTHS`, so a product's site belongs in
`UI_BOARDS`; what it holds on the day it joins goes into the ratchet
(`check-ui --write-baseline`).

**Known gaps.** Only the left and right edges: a chip's line box carries
the font's own leading, so its top and bottom aren't measured.

## A button label stays on one line

**What.** A button, chip or tab keeps its label on one line
(`white-space: nowrap`). If the label doesn't fit, shorten it, give the
button its own row, or make it a list row. Content meant to stack (a card,
a list row with a subtitle) is a flex column.

**Why.** Adding icons on Scops (2026-11-16) pushed "Připojit se k rodině,
která už Scops má" (join a family that already uses Scops) onto two lines.
"Další dítě" (another child) wrapped beside a hint. Nothing overflowed:
the box just grew, so no check saw it. A one-line control that wraps reads
as broken.

**Apply.**
1. Give every button, chip and tab `white-space: nowrap`.
2. A long label is shortened first: the verb and its object.
3. A label that stays long gets the button its own row, full width at
   phone width, or becomes a list row.
4. A target with two lines on purpose (a title and a subtitle) stacks
   them in a flex column.

**Check.** `check-ui` (wrap) flags a target (a button, a tab, a radio, a
switch, a menu item) whose text runs onto a second line, unless it sits in
a flex column inside the target. A card-sized target whose text is a
paragraph on purpose is marked `data-allow="wrap: …"`.

## A joined line breaks between its parts

**What.** Parts joined on one line by a separator ("this week · 18 in
all", "Day 3 of 7 · limits start after", "Today | 3 apps") never break
at the separator. The line keeps to one line where it fits; where it
doesn't, each part gets a line of its own, without the separator. In a
sentence that wraps anyway, the separator is tied to the words on both
sides with no-break spaces, so the sentence breaks somewhere else.

**Why.** On 25 Nov 2026 an iPhone app's Today showed "2 čisté dny" over
"tento týden ·" and "celkem 18" ("2 clean days", "this week ·", "18 in
all"). The owner asked: "is this alignment OK? Seems weird to be on three
rows". The line was allowed two lines (`.lineLimit(2)`) and broke where
the Czech ran out of width, right after the dot. The dot then ended a
line and joined nothing, and "celkem 18" read as a leftover. The
English fitted, so the screenshots never showed it.

**Apply.**
1. A short joined line (a caption, a status, a chip) keeps to one line:
   `.lineLimit(1)` in SwiftUI, `white-space: nowrap` on the web.
2. Where it may not fit (a longer language, a large text size), offer
   the parts on lines of their own, without the separator:
   `ViewThatFits(in: .horizontal) { joined.lineLimit(1); VStack(alignment:
   .leading) { part1; part2 } }`. Each part is its own string in the
   catalogue.
3. A joined phrase inside a sentence that wraps: write the separator
   with a no-break space on both sides (`\u{00A0}·\u{00A0}`, `&nbsp;·&nbsp;`)
   in the source and in every translation.

**Check.** `check-views` (join) reads the Swift files (`MOTION_FILES`, which
`check-motion` reads too). It finds a `Text` whose own string joins parts
with " · " or " | " beside an ordinary space, with no `.lineLimit(1)` or
horizontal `.fixedSize` in its modifiers. A sum of `Text`s is read to
its end. A dot that isn't a separator is marked
`// practices-allow join: <the reason>`, with a reason of three words or
more. It runs in lint, in claude-hook after an edit and on Stop, and in
pre-commit. `check-ui` (join) measures design boards: a separator whose
line differs from the nearest character before or after it is a
finding; `data-allow="join: …"` marks a quoted one. Not read yet
(ROADMAP.md): a string built elsewhere and shown with `Text(name)`, a
translation that adds a separator the source lacks, and Kotlin and
Compose.

## Alike buttons stacked become one block

**What.** Two buttons that look alike never sit one under the other with
nothing between them. When both answer one question ("close until
when?"), they become one block: one surface, the rows rounded only at
its ends, a hairline between. Otherwise a word sits between them ("or"),
or the second takes a different look, the way a main action and a second
one differ. A run of three or more alike rows is a list, and reads as
one.

**Why.** On 25 Nov 2026 an iPhone app's Focus card showed "Close all
until 04:00" and "Until a date…" as two identical dark bars, 8 pt apart.
The owner: "The buttons zavřít vše do 4 or do data being right under
each other is visually confusing, either there should be a section like
'nebo' between them, or they should be both in a bigger button one block
with rounded corners and separated by some separator". The design board
had drawn them in two colours; the build gave both the card's one button
style, and nothing compared them.

**Apply.**
1. Two answers to one question: one block. In SwiftUI, a `VStack(spacing:
   0)` of the two buttons, the style rounding the first at the top and the
   second at the bottom, and a 1 pt view between them in the style's seam
   colour.
2. Two separate actions: give the lesser one a different look, or put a
   word between ("or"), or move it away.
3. Three or more like actions are a list: rows of one block, or a list
   screen.

**Check.** `check-views` (stack) finds two `Button`s with the same
`.buttonStyle`, the second straight after the first (only closing braces
and `#if` blocks between), outside an `HStack`, `Form`, `List` or
toolbar. `check-ui` (stack) measures boards: two buttons with a surface
of the same look, in one column, less than 24 px apart with nothing drawn
between, not part of a run of three. Marked `practices-allow stack:` or
`data-allow="stack: …"` with a reason. Whether three alike rows are a
list or a muddle is review.

## A block's pieces round only its outer corners

**What.** Two surfaces that touch along a whole edge are pieces of one
block. Each piece is square where it meets the next. Only the block's
outer corners are round. A rounded corner on a shared edge leaves a notch
in the block's side.

**Why.** On 30 Nov 2026 a desktop app's "New tunnel" board showed the
chosen protocol's row with a fold under it, 2 px apart. The row was
square. The fold kept its own 8 px radius on all four corners. The owner:
"the Choose the protocol itself has a rounded edge which does not connect
to the OpenVPN above, this is a design problem, i dont know how this
slipped the automated checks and audit". The fold was one component drawn
two ways: alone, and as a block's last row. `check-ui` measured contrast,
gaps and sizes, and nothing looked at where two surfaces meet.

**Apply.**
1. Let the block round and clip: `border-radius` and `overflow: hidden`
   on the parent, `border-radius: 0` on every piece.
2. Or let each piece round only its free corners: the first at the top,
   the last at the bottom.
3. A component used both alone and inside a block takes its radius from
   where it sits, never a fixed one.
4. Two separate things sit 8 px apart or more, each with its own corners.
5. In GPUI, where a parent's clip is square, the first and last piece
   round the block's corners themselves (rust/gpui.md, "Rounded corners
   don't clip").

**Check.** `check-ui` (corner) measures boards at every width: two
painted boxes with the same span, under 4 px apart, one square on the
edge they share and the other rounded there by 3 px or more. Two tiles
both rounded where they meet (a grid of day cells) aren't read. Marked `data-allow="corner: …"` with a
reason, for two separate things that only happen to touch. Code (SwiftUI,
GPUI, Compose) isn't read: review, and the screenshot comparison.

## A rounded shape inside another is concentric

**What.** A rounded shape around a padding follows the shape inside it:
outer radius = inner radius + padding, within a point. Around text,
whose corner is square, the radius is at most the padding. A card's
padding is the same on all sides, unless the design records why not.

**Why.** On 2 Dec 2026 a designer the owner knows reviewed Shrike's App
Store screenshots. One card had a 28 pt corner over 14 pt of padding
(`.padding(14)`, then a card modifier with `radius: 28`). The curve came closer
to the text in the top-left corner than the edges did. So the vertical
and the horizontal padding read as different, though both were 14. The
scale's own board radius was the concentric one: 4 + 14 = 18.

**Apply.**
1. Take the inner shape's radius (a flap's 4, or 0 for text) and add the
   padding: that is the outer radius.
2. Make the sum a step of the scale. If it isn't, change the padding or
   the inner radius, not the sum.
3. Pad a card the same on all four sides. A chip whose line height pads
   it vertically records that in the design, and is marked.
4. A container the system rounds (a List's cell) sets the outer radius:
   work the padding back from it.

**Check.** `check-scale` (concentric) follows a SwiftUI view's chain: the
paddings before a rounded `.background`, `.overlay`, `.clipShape`,
`.cornerRadius` or a project modifier's `radius:`, and the rounded
shape before those paddings, if any. With an inner shape, outer must be
inner + padding within 1 pt. Without one, the radius minus the padding
must be at most 1, or a radius step of the scale (an inner shape there
may be out of sight). Different paddings on the two axes under a corner
are a finding. Named values are followed to their declaration. Marked
`practices-allow concentric: <the reason>`. On the boards, `check-ui`
(concentric) reads every rounded box that paints its edge, at every
width: under each corner, the nearest painted shape inside it, or the
content's own text and pictures, wherever their corner falls under the
curve. Outer must be inner + inset within 1 px; around content, at most
the inset plus 1; the box's own paddings on the two axes within 1 px.
A box that clips what lies flush with its edge, a pill and the island
pass; marked `data-allow="concentric: <the reason>"`. An inner shape in
another view and a value known only at run time: review, at the
screenshot gate.

## One button shape, and one radius per role

**What.** Buttons have one shape, recorded once in `DESIGN.md`: pills,
or rectangles of one radius, never both. Every other role (a field, a
card, a sheet) has its own one radius, a `rounded:` token named for it.

**Why.** Of the 134 brand DESIGN.md analyses the owner counted on 4 Dec
2026, 52 draw pill buttons and 36 rectangles, and both say never mix
them. One radius per role came up 88 and 32 times. On 2 Dec 2026 a
designer reviewed an iOS app whose `DESIGN.md` agreed three radii; its
code drew about 30. On 5 Dec 2026 this check found its one capsule
button among its rectangular ones.

**Apply.**
1. Record `rounded.button` (`9999px` for pills), then `control`,
   `card`, `sheet` and any other role the product has.
2. Build every button from one ButtonStyle or component.
3. A tile of several views that acts is a card: it takes `card`.
4. A control the platform draws keeps the platform's shape.

**Check.** `check-views` (shape) reads every ButtonStyle's shape (the
first `.clipShape`, `in:` or `.background` shape in its body) and every
`Button` whose label is one `Text` or `Label`: a capsule is a pill, a
rounded rectangle its largest corner. Each is held to `rounded.button`,
or, with none, to the project's most common shape, a ButtonStyle
counted once per use. Sheets' `.presentationCornerRadius` is held to
`rounded.sheet`, or to the other sheets. `check-ui` (shape) measures
every painted button on a board (not a piece of a block, or a
segmented control's) against `rounded.button`, or the board's most
common shape. An element of a role `DESIGN.md` names (a class or
`data-role` of that name; fields for `control`, dialogs for `sheet`)
is held to its radius. Both run in claude-hook and pre-commit,
`check-views` in lint too. Marked `practices-allow shape:` or
`data-allow="shape: …"`. Not read yet ([ROADMAP.md](../ROADMAP.md)):
SwiftUI cards and fields (no role is written in the code), a circle
(an icon button), a button whose label holds several views, Kotlin and
Compose.

## No background leaks at a ring's edge

**What.** A ring that cuts an object out of its ground (the ground's
colour around an avatar in an overlapping stack) is drawn under the
object. It is a larger shape in the ground's colour behind it. It is
never a stroke over a filled shape of the same size. A visible rim, in
a colour meant to be seen, is fine.

**Why.** On 2 Dec 2026 Shrike's pact card drew each avatar as
`.background(gradient, in: Circle())` with
`.overlay(Circle().strokeBorder(ground, lineWidth: 2))`.
The gradient's anti-aliased edge showed outside the ring as a coloured
hairline, in both themes, at full resolution. The stroke and the fill
shared one edge, and the fill won a fraction of a pixel.

**Apply.**
1. Pad the object by the ring's width, then fill the ground's colour in
   the same shape behind it: `.padding(2).background(ground, in: Circle())`.
2. Drop the stroke. Nothing of the fill reaches the ring's outer edge.
3. On the web: a wrapper with the ground's background and padding, not
   a border or box-shadow over the image.

**Check.** `check-views` (ring) finds, in Swift, a `.background` that
fills a shape, followed in the same chain by an `.overlay` stroking the
same shape (`strokeBorder` or `stroke`) in a ground colour: a name with
ground, background, page, canvas or backdrop in it. Marked
`practices-allow ring: <the reason>`. A ground colour with another name,
and CSS rings: review, at full-resolution zoom.

## A box has no stripe down one side

**What.** A box never wears a thick stripe down one edge, the accent of a
generic callout. What the stripe would say, the product says with its own
sign: the chip or badge it already uses for that meaning, an icon at the
line's start, or the whole box's tone. A hairline that separates rows is
not a stripe.

**Why.** On 25 Nov 2026 an iPhone app's lock confirmation drew its
warning as a grey box with a 4 pt orange stripe down its left edge. The
design board had drawn it that way, and nobody critiqued the drawing. The
owner, on the device: "Seems kinda ai sloppy and on top of that it
contains rounding visual bug". The stripe was a second shape laid over
the box, with corners of its own, and two curves met at its left edge. It
looked like no other part of the app, whose sign for "closed by you" is
the board's red chip. The warning now wears that chip.

**Apply.**
1. Ask what the stripe means. If the product has a sign for it (a chip,
   a badge, an icon), use that sign.
2. If not, tint the whole box, or let the words carry it, the first ones
   in bold.
3. A progress bar along a card's edge is a drawing of progress, not an
   accent: mark it.

**Check.** `check-views` (stripe) finds an `.overlay` or `.background`
aligned to one edge (`.leading`, `.trailing`, `.top`, `.bottom`) that
draws a shape 2 to 6 pt thick along it. `check-ui` (stripe) finds a box
with a ground of its own and a border 2 px or more on one side only, or
an inset shadow that draws one. Marked `practices-allow stripe:` or
`data-allow="stripe: …"` with a reason. A stripe drawn as a sibling view
in an `HStack`, or as a gradient, is review.

## Buttons follow the column

**What.** A row of buttons lines up with the text above it. In a column
that starts at the leading edge (the left, in left-to-right text):
- several buttons start at that edge too, or fill the column's whole
  width as equal parts, so the row reads as deliberate;
- one forward action (Continue, Next) may sit at the trailing edge,
  because readers of left-to-right text take the right side as "go on";
- a single button never stretches across a wide surface. On a phone
  (480 px or narrower), a full-width main button is the platform's own
  pattern and stays.

In a centred column, the buttons are centred too.

**Why.** The Windows-app runner's folder panel (2026-11-15) set its
title, its text and its footnote at the left edge, and only the row of
three buttons at the right. The owner: everything is aligned left, "and
then buttons, and only the buttons, row is aligned to the right, like
what?" The macOS step beside it, one Continue at the right under left
text, read as right: that side means "continue". Always stretching is no
answer either: one button across a whole panel looks odd.

**Apply.**
1. Look at the column's edge first: where do the title and the text
   start? The row starts there.
2. Several actions: start them at the leading edge, the main action
   first and the escape (Cancel, Not now) last, or give them equal
   columns across the full width.
3. One action that moves on: the trailing edge is fine. One action of
   another kind: the leading edge.
4. The platform's own surfaces (a macOS alert, a system sheet) are drawn
   as the platform draws them, and marked
   `data-allow="align: drawn as macOS draws its alert"`.

**Check.** `check-ui` (align) finds each row of buttons and the column it
sits in. In a leading-aligned column, it flags a row of several buttons
that doesn't start at the column's edge (unless it fills the column), a
lone button that is neither at an edge nor at phone width, and a lone
button stretched across a surface wider than 480 px. In a centred column
(`text-align: center`, or a flex column that centres its items), it flags
a row off the centre. A row that is a surface of its own (a bottom bar
with a fill) or is placed by hand (`position: absolute`) is its buttons'
column: they follow its padding.

## A line that breaks stays one block

**What.** A row of chips, counters or buttons that doesn't fit breaks
onto a second line with the same edges as the first. The items stretch
to share each line's width: in equal shares, or the lone item takes the
whole line. One item never sits at one side of its line with the rest
of the line empty.

**Why.** On 5 Dec 2026 an iPhone app's home card showed three chips in a
row: a streak counter, a points counter and a league name. At five-digit
points the row no longer fit a narrow phone. The agent's proposal moved
the league chip alone onto a second line, at the left, at its natural
width. The owner rejected it on sight: "when [it] moves to the second
row, the design does not look uniform, as in there is quite a lot of
whitespace". The same lone chip had shipped since 1.0 at large text
sizes. The owner then asked for "a check/rule in practices too - no
wasted/non uniform space, which would catch the initial problem before
my manual critique".

**Apply.**
1. Keep one line where it fits. Where it doesn't, draw the second line
   on purpose: decide which items go where, and how wide each is.
2. SwiftUI: the two counters share line 1 in equal halves, each
   `.frame(maxWidth: .infinity)` inside its background. The lone chip
   spans line 2, `.frame(maxWidth: .infinity)` before its background,
   its words centred. `ViewThatFits(in: .horizontal)` picks one line or
   two.
3. CSS: a wrapping row's items grow (`flex: 1 0 auto`); in a stack of
   lines, the lone item stretches (`align-self: stretch`).
4. Look at the longest value the code accepts, at the largest text
   size, on the narrowest phone: that is where the row breaks.

**Check.** `check-views` (lone) reads SwiftUI: a `VStack` (a
`ViewThatFits` fallback or a branch is one too) holding an `HStack` of
two or more chips beside a single chip. The single chip is a finding at
its natural width: `.fixedSize()`, or no `.frame(maxWidth: .infinity)`
before its `.background`. So are the row's chips at theirs, when the
single one spans the line. A chip is a view with a `.background`, inline
or in a property or function of the same file. A row's item made in
another file is taken for a chip, and its width isn't judged. `check-ui`
(lone) measures boards at every width. It reads a group of painted items
of about one height on two lines or more: a wrapping flex row, or a
stack of rows and single items. A line under two thirds of the content
width, beside one spanning nine tenths or more, is a finding. Both run
in claude-hook and pre-commit, check-views in lint too. Marked
`practices-allow lone:` or `data-allow="lone: …"` with a reason. Not read
yet ([ROADMAP.md](../ROADMAP.md)): a row's items drawn in another file, a
lone `Button` in a bordered style, a stack built with `if` or `ForEach`,
Kotlin and Compose.

## Every button names its outcome

**What.** Each button says what happens when it's pressed, in the words
of the outcome, not of the operation. The way out of a question names
what stays: "Keep the app" beside "Remove", "Keep editing" beside
"Discard", "Keep copying" beside "Stop copying". Never a bare "Cancel",
"OK", "Yes", "No", "Confirm" or "Submit": each could mean either answer.

**Why.** The Windows-app runner asked whether to remove an app, with
"Remove" and "Cancel" (2026-11-15). The owner: "Remove" says what
will happen, but "Cancel" could just as well mean cancel the app you're
removing. The operation is a cancel; what matters to the person is the
outcome, and that the app stays.

**Apply.**
1. Read the question, then each button alone, as an answer to it. A
   button that only makes sense once you know which side it's on is
   wrong.
2. The action: its verb and object ("Remove", "Save and remove",
   "Empty Trash").
3. The way out: what is kept or goes on ("Keep the app", "Keep
   editing", "Not now" when the question comes back later).
4. A surface the platform draws (a macOS alert, a system sheet) keeps
   the platform's words, marked
   `data-allow="outcome: drawn as macOS draws its alert"`.

**Check.** `check-ui` (outcome) flags every button whose whole label is
a word that names no outcome: Cancel, OK, Okay, Yes, No, Confirm,
Submit, Accept, Decline, Proceed, Abort, Dismiss, and in Czech Zrušit,
Storno, Ano, Ne, Potvrdit, Přijmout, Odmítnout, Přerušit. The words are
language data, each language's `vagueButtons` in `copy-rules/<lang>.mjs`
(Spanish: Aceptar, Cancelar, Sí, No…), read for the language the button
is in. The label is the accessible name when there is one: in a weekday
picker, "Ne" with `aria-label="Neděle"` is Sunday, not "no" (Scops,
2026-11-16).

## Separate targets keep their distance

**What.** Two separate tappable things are at least 8 px apart, edge to
edge. Three cases are exceptions, because they read as one control:
- a segmented control;
- a grid of like cells (calendar days);
- list rows inside one card, divided by lines.

A row of separate actions is not an exception. It becomes a list: the
whole row is the target, with "Edit ›" as its label.

**Why.** Scops' name step (2026-11-15) stacked three "Upravit" (Edit)
tiles 2 px apart. The owner: they look crammed together. It had been
there since round 1. The automated audit checked size, contrast and
overflow, but never the gap between targets. The reviewers saw boards
scaled to a third, where 2 px is invisible. The depth layer made it
worse: it turned flat chips into raised tiles, and raised tiles need air.

**Apply.**
1. Keep at least 8 px between separate targets. Give raised buttons
   more.
2. For a repeated action on rows, make the row the button: a divider
   between rows, the action as quiet text at the end.
3. After any global style change (depth, shadows), measure the spacing
   again.

**Check.** `check-ui` (gap) measures the edge-to-edge gap between every
pair of targets, across and down. Against controls outside a scrolling
list, only the visible portion of a row counts. Within the list,
offscreen neighbours are still compared. It flags anything under 8 px, except
the three cases above, marked `data-allow="gap: …"`. A segmented
control that says so by its role (`role="tablist"` or
`role="radiogroup"`) needs no mark, nor does a group of toggles that
each say whether they're pressed (`role="group"`, every option
`aria-pressed`: a weekday picker). The targets of a page behind an open
sheet aren't measured: it is `aria-hidden` or `inert`
([below](#a-sheets-page-is-inert-and-the-board-says-so)). The reviewers
get 1:1 crops of dense areas, not only scaled-down sheets.

## A plain-style button takes taps on its whole frame

**What.** A button drawn larger than its words takes a tap anywhere it
is drawn. A plain or borderless button takes taps only on what its label
draws, so a label framed larger is given a content shape.

**Why.** On 4 Dec 2026 an iPhone app's quiet button under its big one
was drawn `.frame(maxWidth: .infinity, minHeight: 44)` with
`.buttonStyle(.plain)`. The 44 pt row took taps on its words only. iOS's
accessibility audit said "Hit area is too small" for two such buttons,
and had since at least 28 Nov. The row looked like a target and wasn't.

**Apply.**
1. SwiftUI: `.contentShape(Rectangle())` in the label, after its
   `.frame`; or the shape it is drawn in, `.contentShape(Capsule())`.
2. A background that fills the frame takes taps too; a frame around
   words alone doesn't.
3. Run the accessibility audit on the screen: it reports a hit area
   smaller than what is drawn.

**Check.** `check-views` (hit) finds, in Swift, a `Button` in
`.buttonStyle(.plain)` or `.borderless` whose label, or the button
itself, has a `.frame` with a width, a height, a minimum or an infinite
maximum. It passes one with a `.background` or `.contentShape` after
that frame, or a `.contentShape` on the button. A label that is a shape,
a colour or a resizable image passes. It runs in lint, claude-hook and
pre-commit. Marked `practices-allow hit: <the reason>`. A style set on a
container around the buttons, a label of several views, and other
platforms: review, with the platform's accessibility audit.

## Spacing is measured from what you see

**What.** Spacing is measured to the visible edge of an object: a glow,
a halo, a shadow, a disc behind a mascot. It is not measured to the
bounding box. When a global layer makes an object look bigger, every
spacing around it is checked again.

**Why.** Scops added a lamp disc behind its owl (2026-11-15). It reached
the top of the owl's drawing, where there used to be empty space. On 22
screens the disc came within 3 to 13 px of the text above. The owner saw
it on the first night: the gap above the halo looked smaller than
anywhere else. One change caused it, not 22 separate mistakes.

The same holds the other way round: what lies over a surface's edge
takes room from its padding. Obálka tucked its letter 10 px under the
envelope it comes out of (2026-11-16). The letter kept its padding of
14, so only 4 to 6 px showed above the subject against 14 below the
last line. The owner: "the message title seems to be kinda hidden under
the blue top bar".

**Apply.**
1. Build room for effects into the object itself. Scops' owl has room
   above the disc in its own viewBox, so every screen gained the gap at
   once.
2. Keep at least 16 px between a visible edge and the nearest text.
3. When something covers a surface's edge, pad that side by the overlap
   plus the padding the other sides keep: Obálka's letter has 24 at the
   top, the 10 under the envelope and 14.

**Check.** `check-ui` (halo) measures every ring of 2 px or more and
every glow to the ink of the nearest text that isn't its own. The ink,
not the line box: the line box holds the font's whole descent, and digits
have none. Scops' lamp digits "03:48" read as 1.9 px into a glow whose
visible gap was 18 px (2026-11-16). `check-ui` (inset) measures, on every
filled surface with text, each filled box painted over one of its edges:
from that box's edge to the nearest text must be at least the surface's
smallest padding on its other sides. The painted extent of drawings (a
disc behind a mascot) is still a project's own script
([ENFORCEMENT.md](../ENFORCEMENT.md)).

## Edges that almost line up, line up

**What.** In one container, things that start at almost the same place
start at the same place. Two starts 1 to 4 px apart on neighbouring
rows read as a mistake: line them up, or move one 8 px or more so it
reads as a column of its own.

**Why.** On 4 Dec 2026 a check run over Shrike's lock-board proposal
found the Threads row's name 2 px right of Instagram's and YouTube's.
Its icon tile had a border and drew 2 px wider than the other icons, so
the name column stepped sideways. Every other check passed; side by
side the column looked loose. The owner had asked for the check the day
before ("edges that almost line up: 1–4 px apart in one container") and
chose this as its incident.

**Apply.**
1. Give every row of a list the same icon size, gap and padding. A
   border goes inside the icon's box (box-sizing: border-box), never
   around it.
2. Start a heading, its rows and the note under them on one edge.
3. An indent that means something (a reply under its message) is 8 px
   or more, so it reads as meant.

**Check.** `check-ui` (near), at every width: in one container (the
nearest box with a ground, a shadow or a border all round, a phone
frame, or the page), the first line of each block of text and each
picture. Starts on different rows within 64 px of each other that are
1 to 4 px apart are findings; the start most of the container's rows
share is the column's. Right-aligned blocks are read by their ends;
centred text isn't read. Marked `data-allow="near: <the reason>"`.

## Centred means on the axis

**What.** A centred line of text sits on the centre axis of its column.
Centred lines inside a box that hugs one side are not centred. In a
column where everything else is left-aligned, a lone centred line is
wrong too: it follows the column.

**Why.** On Scops' first-night screen (2026-11-15), "Děláte to z
lásky…" ("You do this out of love…") had centred lines in a narrower box
hugging the left edge. It looked "as if it wanted to be in the middle,
but somehow isn't". Everything else on that screen was left-aligned.

**Apply.**
1. A centred block takes its column's full width, or is centred in it.
2. In a left-aligned column, align every line to the left.

**Check.** `check-ui` (centre) flags centred text blocks whose box is
more than 3 px off the column's axis. It skips labels inside targets,
whose icon offsets them on purpose.

## Rank what the screen says

**What.** Text that carries different facts is split and ranked, not run
together. What a person looks for leads. What can wait goes quieter,
shorter, or behind a tap. Nothing is dropped: the full fact stays one tap
away, and a screen reader always hears it whole.

**Why.** On Obálka, a data-box service sends a self-employed sender as one
string: "Jan Novák - podnikající fyzická osoba". The envelope printed it
as one heading. The legal form was as loud as the name and took three
lines of a 120 px block. The owner asked for the name first, and a rule:
too much at once confuses, so detail comes when it is needed, and what
shows when is chosen with care (obalka 556e19e).

**Apply.**
1. For each text, list the facts in it: a name, a legal form, an ID, a
   date, a place.
2. Rank them by what the reader is looking for on this screen. A list row
   needs the name. A detail may need the ID.
3. Give the first fact the strong role. Put the rest on a quieter line, in
   a smaller role and a softer colour.
4. Shorten what readers know by its short form ("PFO", not "podnikající
   fyzická osoba"). A tap, a tooltip or a long press shows it in full.
5. Never drop a fact to save room. The screen reader's label says it in
   full, and one tap or one level deeper shows it.
6. Rank by what tells things apart, not by habit. Obálka's address keeps
   the town bold and the street quiet: the town tells three Jan Nováks
   apart.
7. Decide what shows where, and when, on purpose. Write the ranking down
   in the design doc, with the reason.

**Check.** No text block mixes facts at one weight. For each quieter or
shortened fact, show where the full one is: the tap, the next screen, the
spoken label.

## Quieter is never less readable at a glance

**What.** A restyle keeps every sign that lets a person read the screen
without reading its words: the mark, the colour and the weight that tell
True from False, plugged in from not, one kind from another. A value from
a fixed set is drawn as one, never as free text.

**Why.** On 2026-11-29 a tool's settings were drawn so evenly that True
and False looked alike. The owner asked for them apart. A quieter version two
rounds later took the marks out again, as decoration. The owner: "i dont
like that the glance value has been lost again". The same screens drew
"Smart card" and "Without restrictions", two values of fixed sets, like
words someone had typed.

**Apply.**
1. Before a restyle, list each state and each fixed-set value on the
   screen, and the signs that carry it today: mark, colour, weight, place.
2. Each keeps at least two signs, one of them not colour.
3. Take out colour that carries nothing first: strips, rings, tints,
   second main buttons.
4. After it, go down the list and find each sign again.
5. A fixed set has one drawing for all its values (a tag, a mark and a
   word), and free text never wears it.

**Check.** The list, before and after, stands beside the proposal. Squint,
or blur the picture: states that differ still look different.

## A shortcut view says it is a shortcut

**What.** A view that shows only part of a range names the part ("next
two weeks") and offers the whole ("Full month ›").

**Why.** Scops (2026-11-15) offered a one-off event's next 14 days as two
rows. The owner asked whether it grows on tap. Nothing said there was
more.

**Apply.** Give every partial view a title that names its part, and an
action that opens the whole.

**Check.** For every list, strip or grid that shows part of a range, the
screen names the part and links the whole.

## A number says what it counts

**What.** A bare number reads as the value of the nearest label. So
every number on screen says what it counts ("Takes 2.1 GB", "3 fixes"),
and never sits right after a label or control it doesn't belong to.
Put the number with its own subject, or give it its own noun.

**Why.** The Windows-app runner's window footer (2026-11-13) read
"Technical log 2.1 GB". The 2.1 GB was the app's size on disk, but it
sat after the log link, so it read as a 2.1 GB log. The owner: "this
kinda seems as if the technical log was 2.1 GB large, which is a
nonsense, obviously". Two reviewers and the designer had passed it,
because each knew what the number meant.

**Apply.**
1. For every number on screen, cover what you know and read only its
   neighbours: what does it count?
2. Give it a noun or a verb when the neighbour is wrong: "Takes 2.1 GB",
   "640 MB in all", "3 fixes".
3. Keep actions apart from facts: a link or a button looks like one, and
   a fact is not glued to it. A divider or space between unrelated items.

**Check.** Read each number aloud with the word before it. The sentence
is true.

## A column of numbers is one column

**What.** Numbers stacked in a column are one column. The header's
number and the rows' numbers share the trailing edge and the digit
size. Every row's number says its unit, or the header names the unit
for the whole column, once and explicitly.

**Why.** On 2 Dec 2026 a designer the owner knows reviewed Shrike's
board. Its header drew the digits full size, followed by a unit word
("DAYS"). The rows drew theirs at 85 % size, at the trailing edge. So
the header's digits sat left of the column below, and only the header
said what the numbers counted.

**Apply.**
1. One digit size and one trailing edge for the header and every row.
2. A unit word goes in its own column, after the digits of every row, or
   once in the column's header: never after one row only.
3. Use tabular figures, so the digits line up within the column too.

**Check.** Review, at the screenshot gate: a straight edge laid along
the column's digits touches each row's last digit, and every number's
unit can be named. A board measurement (`check-ui`) is a ROADMAP task.

## One reading only

**What.** Every word, number and control on a screen has one meaning. A
limit says what it limits and what happens when it runs out.

**Why.** After a failed nap, Scops (2026-11-14) told the parent: "try
again, at most 20 minutes". The owner could not tell if the 20 minutes
meant playtime or the second attempt, and had to ask. That is the cost:
a tired parent at 14:30 has no one to ask.

**Apply.**
1. Read each line as a newcomer. Write down every meaning it can have.
   More than one: rewrite it.
2. A number names its subject and its consequence: "if he isn't asleep
   in 20 minutes, end the attempt", not "at most 20 minutes".
3. A counter says what it counts against: "12 min, of the 45 he has to
   fall asleep", not "12 min of 45".
4. A setting reads as a sentence: "If he isn't asleep, end after
   45 min", not "Longest: 45 min".
5. Fix the wording everywhere it appears: the guide, the button, the
   counter and the setting.

**Check.** Show each screen to someone who hasn't seen it. They explain
every number and limit in their own words, with no follow-up question.

## A screen says what it is about

**What.**
- Every screen names its subject in its own visible words: what it is
  for, and what it asks of the person.
- A word that points ("one of them", "it", "jeden z nich", "una de
  ellas") has its noun on the same screen.
- A permission primer names the permission it asks for.
- Every shipped language is judged, the source language first.

**Why.** On 8 Dec 2026 a tester read an iPhone app's Czech onboarding.
Two screens didn't say what they were about.

A goals screen asked "What do you want the time for?" over eight tiles
(People, Sleep, Focus, Reading…). Under them: "Pick up to 3. When you
reach for a closed app, the app asks about one of them, and what to do
right now." Czech said "jeden z nich", Spanish "una de ellas". Nothing on
the screen called the tiles goals, so "one of them" pointed at nothing.
The tester called it a wrong translation, and clunky. The fault was in
the English source too.

The notification primer before iOS's prompt was titled "Only when it
counts" ("Jen když na tom záleží"). Then: "A few a day at most, each
about your limits or your run…", over four example banners. The word
"notifications" was on no line of it. The tester needed half a minute to
see what the screen asked for.

[consent.md](consent.md#explain-before-the-permission-prompt-and-ask-once)
already asked for the reason before a prompt. Its Check left "whether the
reason is clear" to review, and no review caught either screen. The
owner, 8 Dec 2026: "these remarks need to be incorporated into practices
kit - that meaning has to alway be clear, it obviously is not and was not
checked, a check and rule should be added". The tester added, the same
day: words and meaning missing in English too are a problem, not a
translation issue. The owner chose a rule, two machine checks and a
recorded cold read.

**Apply.**
1. Put each screen's subject in its title or first line: "Notifications,
   only when it counts", not "Only when it counts".
2. Give every pointer its noun on the same screen, in the same string
   where you can: "Pick up to 3 goals. … one of them". Or write the noun
   instead: "one of your goals".
3. A primer names its permission in its title or body, in every
   language: "notifications", "upozornění", "notificaciones".
4. Judge the source language first. A translation can't bring back a
   noun the source never had.
5. Capture every screen in every shipped language into the folder
   `COLD_READ_SHOTS` names, a folder per language (`en/`, `cs/`), kept in
   git. A screen is its text: the UI test saves its hierarchy (on iOS,
   `XCUIApplication`'s `debugDescription`) beside the screenshot, and
   `screen-text` turns it into one line per thing on the screen, its kind
   and its words ("button: Continue"). A screen with no text is its
   screenshot. Keep the screenshots where `COLD_READ_PICTURES` names,
   inside git or out.
6. Run `.practices/bin/cold-read`. It has each screen with no current
   record read cold by one call of the `claude` CLI that holds nothing of
   the project: `--safe-mode`, no tools, an empty folder, the brief below
   as the system prompt and the screen as the message. A text the reader
   finds unclear, or one with an unlabelled image, is read again from its
   picture, and the record is the picture's read, with the text's unclear
   verdict, when it had one, at the head of its Guesses. A person who hasn't seen the app
   may read a screen instead, given the same.
7. The script writes the record. An unclear verdict is fixed on the
   screen, captured again and read again. A verdict is never edited to
   "clear".

A text costs about 750 tokens a read and a picture about 4,700, measured
on 8 Dec 2026 with sonnet; an agent started for each screen cost about
20,000 before it read anything. A text's hash changes only when its words
do, so a new colour reopens no record. The owner, 8 Dec 2026, on reading
pictures: "i feel like screenshotting everything will take a million
years and consume a billion of tokens".

The brief for a screen's text:

```text
You see the text of one app screen, and nothing else: no code, no other screens, no explanation.
Each line is one thing on the screen, top to bottom: its kind (text, button, image, switch, field, tab) and its words.
Read it in its own language; don't translate it first.
In one line: what is this screen for, and what does it ask of you?
List every word that points ("it", "them", "one of them", "this", "here") and what it points at on this screen; write "nothing" when you can't find it.
Name anything you had to guess: a word, a number or a control whose meaning isn't on the screen.
Verdict: "clear" if you'd know what the screen is for and what to do, else "unclear: <what is missing>".
```

The brief for a picture, given with the image and nothing else:

```text
You see one screenshot of an app's screen, and nothing else: no code, no other screens, no explanation.
Read it in its own language; don't translate it first.
In one line: what is this screen for, and what does it ask of you?
List every word that points ("it", "them", "one of them", "this", "here") and what it points at on this screen; write "nothing" when you can't find it.
Name anything you had to guess: a word, a number or a control whose meaning isn't on the screen.
Verdict: "clear" if you'd know what the screen is for and what to do, else "unclear: <what is missing>".
```

Both ask for the reply in English, as four lines: Answer, Pointers,
Guesses, Verdict (Guesses may be left out). A reply missing Answer,
Pointers or Verdict fails that screen's read, and its record stays as
it was.

The record goes at the screen's own path under `COLD_READ_RECORDS`
(`docs/cold-reads/`), ending in `.md`: `cs/goals.txt` is
`docs/cold-reads/cs/goals.md`. One file per screen: each reader writes
one file, a changed screen reopens one file, and the gate finds a record
from its screen's path, with no index to keep.

```markdown
# Cold read: cs/goals.txt

- Hash: 3f2a9c0d1e4b5a6c
- Date: 2026-12-08
- Reader: the claude CLI (sonnet), given only the screen's text and the brief
- Answer: I pick up to three things I want more time for, and the app asks about one when I open a closed app.
- Pointers: "jeden z nich" points at nothing on the screen
- Guesses: what the eight tiles are
- Verdict: unclear: "jeden z nich" has no noun, and nothing calls the tiles goals
```

Guesses is the one optional line: what the reader had to guess, the
brief's fifth line. The hash is the first 16 hex digits of the screen's SHA-256 (its text's, or its picture's);
`check-cold-read` gives it in its finding. `Pointers: none` when there
are none.

**Check.**
- `check-copy` (pointer, pointer-cs, pointer-es) fails a pointer whose
  noun isn't earlier in the same string: "one of them", "each of them",
  "jeden z nich", "una de ellas" and their close variants. A number or
  placeholder with a word after it counts as the noun ("3 goals", "%lld
  apps"). So do a plural after a determiner ("your goals"), a plural
  that starts a sentence, a list, and a word for a group. A deliberate
  one is marked `practices-allow copy: <the reason>`, in a string
  catalog's entry comment too.
- `check-permission-words` (primer) fails a view that asks the OS for a
  permission and names it in none of its copy. It checks every language
  the string catalogs ship: "notifications", "upozornění",
  "notificaciones", and the other permissions it knows.
  `PERMISSION_NOUNS` adds words; a view that asks but isn't the primer is
  marked `practices-allow permission: <the reason>`.
- `check-cold-read` fails a screen with no record, a record missing a
  line, a record whose hash isn't the screen's, an unclear verdict, and
  a record whose screen is gone. Each finding says how to fix it,
  `.practices/bin/cold-read` first. A screen with a text is read from
  the text; its picture beside it is left alone. With `COLD_READ_SHOTS`
  empty it is off and says so, and `bin/install` lists it as off in a
  project with a UI.

All three run in lint, claude-hook (edits, Stop) and pre-commit, and in
CI through lint. `cold-read` calls the model, so it runs only when you
run it. Whether a reader's answer is right, and whether the reader saw
only the screen, is review: the record names the reader and the date, so
the owner can ask.

**Known gaps:** a pointer whose noun is in another string (the title, a
tile) is a finding; mark it, or name the noun again. A bare "it" or
"them" isn't looked for: too many have their noun nearby. A string that
starts in lower case is taken as wrapped prose and isn't read. A primer
whose noun comes from a variable, or lives in another file than the
request, isn't seen, so the view fails: copy in Android's strings.xml or
an i18n JSON isn't read; mark the request `practices-allow permission:
<reason>`. A file with several screens passes when any of them names
it. A change to a string catalog alone doesn't re-run the primer check
in pre-commit or claude-hook, only in a full lint. check-cold-read
doesn't check that every shipped language has a folder, or that every
screen is captured. A screenshot written again with the same pixels but
other bytes asks for a new read: capture with a fixed status bar and
data. A text read sees no picture: meaning carried only by art (which
tile is which, an icon VoiceOver can't name) is judged only when the
text read is in doubt and a picture is there. screen-text reads iOS's
XCUITest hierarchy only; another platform writes its screen's text in
the same form by its own means.

## A counting mark keeps one scale

**What.** A mark that counts something (one tick is one minute) has one
scale everywhere. When the marks don't fit, show fewer, never denser.

**Why.** Scops (2026-11-14) draws minutes as ticks, and later as beads.
Squeezing them to fit made the same mark mean something different on
each screen.

**Apply.**
1. Write down each counting mark and its unit in the design doc.
2. When a count doesn't fit, show the last marks and a number for the
   rest. Never shrink the marks.

**Check.** Every appearance of a counting mark, side by side, has the
same size and spacing per unit.

## Decoration never half-hides what you read or click

**What.** A row, a label or a control is either whole or clearly
leaving (a fade at a scroll edge, the way the system does it). It is
never cut by an illustration in front of it, and text never sits on a
drawing's mid-tones. A playful overlap reads as a rendering fault.

**Why.** The Windows-app runner's sidebar (2026-11-13) let app rows
scroll behind the nest's front rim, "like eggs settling in". It was the
owner's own idea and read well in words; drawn, the owner called it
"horrible": "Drop an installer" was barely visible on the nest's ochre,
and the half-tucked app icon looked "like almost being clipped". Two
reviewers had passed it.

**Apply.**
1. Where content scrolls under a drawn shape, end the list above the
   shape instead, with the platform's own fade.
2. Put text on a flat surface of the window, not on an illustration; if
   it must sit on one, give it its own solid plate and check 4.5:1.
3. Before recommending an idea that came as words, draw it at the real
   size, mid-scroll and at rest, and judge the picture, not the idea.

**Check.** Screenshot the scroll at several offsets. No frame shows a
row partly covered by a drawing. `check-ui` (contrast) measures every
label against the exact pixels behind it, drawings and gradients
included, and skips text that something opaque covers
([below](#text-meets-its-contrast-on-boards-and-in-the-apps-code)).

## Text meets its contrast, on boards and in the app's code

**What.** Text meets WCAG 2.x contrast against what it is drawn on, in
each theme: 4.5:1, or 3:1 for large text (24 pt, or 18.66 pt bold). It
is measured on the design boards, and again in the app's code, where
the colours are named constants.

**Why.** An iPhone app's main button drew white 17 pt heavy words on a
flap whose upper half was #E8532C: 3.68:1, from its 1.0 release until
5 Dec 2026. `check-ui` measured contrast on the boards only, never on
the app's Swift. iOS's accessibility audit flagged every flap, whatever
its colour, so its finding there had been excused. The fix was #D73E17,
4.57:1.

**Apply.**
1. Name each colour once, both themes in one place:
   `Color(light: 0x…, dark: 0x…)`.
2. Measure each text colour against each ground it can sit on: both
   halves of a two-tone fill, each stop of a gradient, the pressed state.
3. Fix the constant, not the view, so every place that uses it follows.
4. Large is 24 pt, or 18.66 pt bold. iOS's `.headline` (17 pt) is
   never large; `.title3` (20 pt) and `.title2` (22 pt) are large only
   when bold.

**Check.** `check-ui` (contrast) measures every text on the boards
against the pixels behind it, drawings and gradients included.
`check-views` (contrast) reads the Swift. It resolves colour constants
written as `Color(hex:)`, `Color(light:dark:)`, `Color(red:green:blue:)`,
a `UIColor` closure per theme, `.white` and `.black`. It pairs a text's
`.foregroundStyle` with its chain's first `.background`: each `.fill`,
each gradient stop, both sides of `a ? b : c`. A ButtonStyle is read
with its defaults, and again for each way the project makes it. Every
run prints how many pairs it measured and how many it left unread. It
runs in lint, claude-hook and pre-commit. Marked
`practices-allow contrast: <the reason>`. Asset-catalog and system
colours, a colour with `.opacity`, a ground drawn by a parent view, and
Kotlin and Compose aren't read ([ROADMAP.md](../ROADMAP.md)).

## The action colour marks actions and selection only

**What.** The action colour, `primary` in `DESIGN.md`, marks what acts
and what is selected: buttons, links, the selected item. It is never
body text and never a large fill. A screen has one primary action: one
button filled with it.

**Why.** On 4 Dec 2026 the owner counted the do's and don'ts of 134
published brand DESIGN.md analyses. 105 brands keep the action colour
for actions, and 52 ask for one primary action a screen. An accent that
also colours headings and banners leaves nothing to say "tap here". The
owner chose the rule that day.

**Apply.**
1. Name the action colour `primary` in `DESIGN.md`; its dark theme's
   value is `primary-dark`. In SwiftUI it is the app's tint.
2. Set reading text in the ink. A word that acts is a link or a button.
3. Fill pages, headers and cards with neutrals.
4. One filled primary button a screen. Every other button is quiet: a
   tone fill, or the plain style.
5. A selected chip or tab may take the action colour: selection is the
   other thing it means.

**Check.** `check-views` (action) reads SwiftUI. It finds text (`Text`,
`Label`) whose `.foregroundStyle` is the action colour, outside a
`Button`, `Link`, `NavigationLink`, `Menu`, `Toggle`, `Picker` or a
ButtonStyle. The action colour is the system tint (`.tint`,
`.accentColor`) or a constant whose colour is a `primary` token. A
colour chosen by a condition (`on ? .tint : .secondary`) is selection,
and passes. It finds the action colour filling a screen
(`.ignoresSafeArea()`, `.containerBackground`, `.presentationBackground`,
`.toolbarBackground`). It finds two primary buttons in one stack:
`.borderedProminent`, `.glassProminent`, or a project ButtonStyle whose
default fill is the action colour. Branches of an `if` and cases of a
`switch` count apart; rows of a `ForEach` aren't counted. `check-ui`
(action) measures the product's screens on boards at every render
(each `data-frame`, or else each outermost `.phone` or `.device`; the
page around them isn't read, as for the palette below): text in the
action colour outside a target, a label or a selected item; an element
filled with it over an eighth of its screen; a second filled target in
one screen. Both run in claude-hook and
pre-commit, `check-views` in lint too. Marked
`practices-allow action: <reason>` or `data-allow="action: <reason>"`.
Not read yet ([ROADMAP.md](../ROADMAP.md)): a card in the action colour
sized by its content, two primaries in two views of one screen, a
board that marks no screen, Kotlin and Compose.

## A palette of neutrals and the declared accents

**What.** A screen's colours are neutrals and the accents `DESIGN.md`
declares. The content brings any other colour: a photo, an avatar, a
partner's logo. Text and pages are never pure black or pure white,
unless `DESIGN.md` holds that colour as a token, with its reason in a
Do and a Don't.

**Why.** Of the 134 brand DESIGN.md analyses the owner counted on 4 Dec
2026, 57 budget their palette this way, and 32 forbid pure black or
white for text and page. A colour written once in a view escapes any
palette. On 5 Dec 2026 an iOS app's `DESIGN.md` held 12 colours, while
its code declared 101 colour constants and wrote more in its views.

**Apply.**
1. Declare each accent in `colors:`, with a Do and a Don't.
2. Draw with the tokens by name. A tint of a token (its colour at a
   lower opacity) is the token.
3. A grey has no hue and passes this rule; a constant is still held to
   `DESIGN.md` by `check-design`.
4. Text takes the ink token, the page the surface token. Pure white on
   the primary button is fine once `DESIGN.md` holds it (`on-primary`).
5. Content brings its own colours. A picture drawn in code (a mascot,
   a flag, the mark) is content, and so is code only a debug build
   compiles (marketing art). On a board, mark content `data-content`;
   an app's icon or a logo is content by its class.
6. A part with a palette of its own, such as the website, is named in
   `.practices/config` as `PALETTE_EXCLUDE` (git pathspecs, each with
   its reason in a comment), as `SCALE_EXCLUDE` names one for the scale.

**Check.** `check-views` (palette), with `DESIGN.md` colours, reads
each colour written in a view (`Color(hex:)`, `Color(light:dark:)`,
`Color(red:green:blue:)`; a type's constants are `check-design`'s). One
with a hue that no token holds is a finding. So is text set in a
literal `.white` or `.black`, and a page of one (`.ignoresSafeArea()`,
a container, presentation or toolbar background), when `DESIGN.md`
holds no such token. Left out, and counted on every run: a picture (a
type that draws with `Canvas`, `Path` or shapes more often than it sets
text, and holds no control; a `Shape`; a `Canvas`), code inside
`#if DEBUG`, and the files `PALETTE_EXCLUDE` names. `check-ui` (palette)
measures the product's screens on boards: each `data-frame`, or, on a
board that marks none, each outermost `.phone` or `.device`. The page
around them (a proposal's labels and notes) isn't read, and every run
counts the boards that mark no screen. Inside a screen: every text,
fill and border colour with a hue no token holds (one finding per
colour per board), pure black or white text, and a pure screen ground.
Images, SVG, `role="img"`, `.logo`, `.app-icon`, an `.icon` with a
brand's class beside it, and `data-content` are content. Without
`DESIGN.md` colours both are left out, and say so. Both run in claude-hook and pre-commit, `check-views` in lint too.
Marked `practices-allow palette:` or `data-allow="palette: …"`. Not
read yet ([ROADMAP.md](../ROADMAP.md)): text set in a constant (its
colour is `check-design`'s), icons' colours, CSS gradients, Kotlin and
Compose.

On 5 Dec 2026, on an iOS app, the first version of these checks found
144 palette findings in SwiftUI and 74 on boards. In SwiftUI, 90 were
pictures (marketing art behind `#if DEBUG`, the mascot, the flags). On
the boards, all 74 were a proposal's own labels or real apps' icons.
The owner chose "cut the noise, then release" that day: 41 and 29 remain,
each a colour the app's screens draw and `DESIGN.md` doesn't hold.

## Nothing anyone reads under 11 px

**What.** Text that carries information is at least 11 px: dates, tags,
counts, key hints. Monospace is for data and measurements, not for
decoration.

**Why.** An automated scan of tern's canvas found about twenty labels at
9.5 to 10.5 px, among them date headers, row dates, status tags and key
hints. Uppercase monospace at that size blurs on a 1x screen, and those
labels carry real information.

**Apply.** Set an 11 px floor in the type scale. Smaller sizes may only
draw glyphs that sit inside a shape, like an avatar's initials.

**Check.** `check-ui` (text-size) flags every text run under 11 px at the
size it is drawn: SVG text through its transform, and HTML type through
any `transform: scale()` around it (a scaled preview). A glyph inside a shape is marked
`data-allow="text-size: …"`.

## One anatomy per job

**What.** Each job has one component with one anatomy. Every toast looks
the same. Every secondary button looks the same. Variation lives in the
words, not the shape.

**Why.** Tern had two toasts: an ink pill for "done", and a white card
with a progress bar for "sending". Same job, two looks. The owner picked
the ink pill for all toasts; the sending one counts down in words.

**Apply.**
1. For each component, list every place it is used.
2. If two places use different anatomies for the same job, pick one and
   redraw the other.
3. Write the anatomy down: parts, order, sizes, the action's place.
4. Name each component in the markup with a class: `b-main`, `b-sub`,
   `b-ghost`, `b-chip`, `b-day`, `b-day-adj`, `b-val`, `b-row`. A variant
   that is meant to differ (a muted day of the next month) gets its own
   class, and the design doc gives its reason. The design doc's list of
   components and the classes are the same list.

**Why the classes.** `check-ui` (same-look) compares like with like:
the same tag, classes and role. Scops' buttons had inline styles and no
classes (2026-11-16), so every button on a screen was compared with
every other: the main button, the child switcher, a calendar day, a
chip. That gave 71 findings, mostly noise around a few real ones: "Utišil
se" in 800 weight beside "Jít za ním hned" in 700, in one row; inputs 56
px high with 18 px type on one screen and 52 and 16 on the next.

**Check.** The design doc lists each component's anatomy, and the canvas
shows no second version. `check-ui` (same-look) flags like targets (the
same tag, classes and role) of different height, type, radius or padding.
A button with no words (an icon button) is a kind of its own, compared
by height, radius and padding only. When the like targets have no class,
the finding asks for the component's name first.

## A choice changes everything it owns

**What.** When a choice changes, everything that belongs to it changes
too: the fill, the text, the icon colours and any field filled from it.
One kind of control has one look, before and after a click.

**Why.** In the Scops prototype (2026-11-15), picking "Guests" swapped
the button fills, but the icons kept their old colours. A light icon sat
on a light chip, and the Name field still said "Swimming". The owner saw
it as a contrast bug. In the year and month picker, the year buttons
came out flat after a click while the months kept their depth. The
prototype wrote the colour back in a form the depth layer no longer
recognised. The years were also a different size (48 by 17 px, not 52
by 16). The owner asked why two similar things looked different. There
was no reason.

**Apply.**
1. Colour icons inside toggles with `currentColor`, and the accent with
   a variable the toggle sets.
2. List every field a choice fills, and update each one on change.
3. Build like controls from one component: the years and months in a
   picker are the same button.
4. In a prototype, click every option in every group. Compare the
   clicked prototype with the board, not only the untouched one.

**Check.** A test clicks each option. It checks the contrast of its
icon, the value of each dependent field, and that its size and style
match its siblings'. On boards, `check-ui` (state) flags a focus, hover,
active or pressed state that moves or resizes what's inside it.
`check-ui` also tests `icon-tone` for a muted SVG beside readable text.
Use a [walk](../guides/how-it-works.md#try-a-board-in-use) with
`rapid` to return to A before B settles. Assert picture, explanation
and submitted action separately in both motion modes.
Save the picture with `snapshot`, then use `matchesSnapshot` on return.
A late repaint can be wrong while the caption and receipt are right.
The check compares dimensions and RGB channels with a tolerance of
16 levels per channel. Keep the crop free of clocks and blinking carets.

## Show it in real context

**What.** Proposals are drawn inside the real frame: the real window
header (with the system's own window buttons on macOS), a phone's real
status bar, the real neighbours, real copy, both themes, and the longest
shipped language. The real neighbours are the owner's: what sits beside
it where they will use it.

**Why.** On a phone app, the owner asked for real status-bar icons before
choosing, to judge the spacing. On tern, a flow drawn as loose cards
looked like "another app". In the app it already sat in the right frame,
and the drawing misled the review. Jay's icons were shown beside two
apps the agent picked, both dark. The owner judged them in their own
Dock, among icons with depth and gloss, and rejected all three.

**Apply.**
1. Copy the frame from the live design or the app. Never redraw it from
   memory.
2. A new product has no live design yet. Take the frame from the
   platform's own design kit (Apple's design resources, Material's
   kit), and say which one on the board. Scops' status bars were drawn
   from memory (2026-11-14), because nothing else was at hand.
3. For a phone, the frames include the status bar and Dynamic Island,
   the lock screen with a Live Activity, and Android's status bar with
   an ongoing notification.
4. Show a pseudo-locale for the longest strings.
5. Ask the owner for a picture of where it will live: their Dock or
   home screen for an icon, their desktop for a window. Show the
   options there, beside what they actually run.

**Check.** Every proposal shows its frame and both themes. The board
names where its frame came from, and an icon's board shows the owner's
own neighbours.

## The longest value the code accepts

**What.** Each board with someone's data is also drawn with the longest
values the code lets in. The limits are read from its validation, not
guessed.

**Why.** On 2026-11-29 a row of four cards fitted every sample. The owner,
looking at it: "I feel like this is a risk of not fitting onto the single
row if more text is present". The server took a label and a description of
512 characters and a serial of 64. The row's fixed widths held only at
about 1440 px. Later, a long
certificate subject squeezed a title to nothing on another board, and only
an independent review found it: that board had no long case. The
longest language ([Show it in real context](#show-it-in-real-context))
covers the product's words, not the person's.

**Apply.**
1. For each value on the board, find its limit in the code: a validation
   attribute, a column's length, a schema. Write it on the board.
2. Draw the board again with every value at its limit, without a space to
   break at, at the narrowest width it renders.
3. Say which value gives way first, and where the full one is read.
4. Draw the empty and the duplicate cases too: no label, two with the same.

**Check.** The long board is among the boards, so `check-ui` measures it
(contain, clip, gap). A reviewer reads its limits against the code.

## Both safe areas belong to the frame

**What.** The phone frame reserves the system's areas at the top and at
the bottom, in one shared place:
- top: the status bar and the Dynamic Island;
- bottom: the home indicator, 34 px on an iPhone.

Content and buttons end above the bottom area, with at least 8 px to
spare. A screen too dense to fit scrolls, with its main action pinned
above the home indicator. It is never squeezed into the reserved area.

**Why.** The owner noticed that Scops' "Pokračovat k volbě metody"
(Continue to the method) sat almost on the bottom edge (2026-11-15). A
search found 21 of 85 screens with a button 16 to 28 px from the bottom,
inside the home indicator's area. There were three causes:
1. **The frame was half done.** The generator drew the top safe area in
   one shared place. The bottom one was drawn only inside the tab bar.
   Screens without a tab bar had no home indicator, and each chose its
   own bottom padding (14 to 28 px).
2. **The boards don't scroll.** A fixed 844 px board pushes the designer
   to make everything fit. Dense screens were squeezed instead of
   scrolling.
3. **The checks looked at the wrong edge.** The audit caught overflow
   outside the board, not intrusion into the system's areas. The
   reviewers saw scaled-down sheets without a home indicator.

**Apply.**
1. One frame component draws both safe areas on every phone board. It
   always draws the home indicator, tab bar or not.
2. Its layout reserves the bottom area: the content's bottom padding is
   the safe area plus at least 8 px.
3. If content doesn't fit, it scrolls. The main action is pinned above
   the safe area, with a short fade over the scrolling content.
4. Bottom sheets add the safe area to their bottom padding too.

**Check.** `check-ui` (safe) measures every target in a phone frame,
marked `data-frame="phone"`. It flags anything that ends less than 34 + 8
px above the frame's bottom, or that starts under the status bar (54 px).
A tab bar (`nav` or `role="tablist"`) sits on the safe area itself, so it
needs the 34 px only. What scrolls inside the frame may pass under the
home indicator. A frame that draws no home indicator (marked
`data-home-indicator`) is a finding. So is a board drawn at a phone's
width (480 px or less) with no frame marked. Other sizes go on the
frame: `data-safe-top="24" data-safe-bottom="48"`.

## Every scrolling screen ends the same distance above the tab bar

**What.** Scrolled to the bottom, every tab's last content ends the same
distance above a floating tab bar. That space is set in one place, a
shared content margin every scrolling screen uses, never per screen.

**Why.** On 2 Dec 2026 the owner scrolled Shrike's five tabs to the
bottom. The last content sat about 23, 26, 30, 8 and 22 pt above the
bar; on one tab the text nearly touched it. The owner: "Exactly the
things which make the design look cheap." Each screen had chosen its own
bottom padding.

**Apply.**
1. One modifier or token sets the space under every tab's scroll: a
   shared `.contentMargins(.bottom, …)` or `.safeAreaPadding` from the
   tab container, or a named step.
2. Take every screen's own bottom padding and spacer out.
3. Measure it on each tab, scrolled to the end, before calling it done.

**Check.** `check-views` (end) finds, in Swift, a `ScrollView` or a
`List { … }` whose content ends with `.padding(.bottom, N)`, or a
`Spacer()` or `Color.clear` with `.frame(height: N)`, or that is given a
bottom margin, all as numbers. A name passes. Marked
`practices-allow end: <the reason>`. The distance itself is a
screenshot gate still to build (ROADMAP.md): on each tab, scrolled to
the bottom, the gap from the last content to the bar.

## A sheet's page is inert, and the board says so

**What.** While a sheet or dialog is open, the page behind it takes no
taps and no screen reader reads it: it is `inert` in the product. A board
that draws an open `role="dialog"` says the same, with
`aria-hidden="true"` on everything drawn before the dialog in its screen.

**Why.** Scops' screens with an open sheet produced dozens of "targets
overlap" findings (2026-11-16). They were buttons of the page behind the
scrim. A real app makes that page inert; the boards didn't say so, so a
check couldn't tell the page from the sheet. Marking them `inert` on the
boards brought false contrast findings instead (1.9:1 under the scrim):
Chrome's hit test skips inert elements, so the scrim inside the page no
longer covered its text. `check-ui` now skips both.

**Apply.**
1. In the product, set `inert` on the page while a sheet is open, and
   clear it when the sheet closes.
2. On a board, mark everything drawn before the dialog in its screen
   `aria-hidden="true"`. Do it in one place: the board writer (Scops'
   `finish()`), never by hand per screen.
3. A dialog that isn't modal (a popover over a live page) is marked
   `data-allow="sheet: …"`.

**Check.** `check-ui` (sheet) flags an open dialog (`role="dialog"`,
`role="alertdialog"`, `<dialog open>`) while a target drawn before it in
its screen (its `data-frame`, or its parent) is still live. The targets
and text of an `aria-hidden` or `inert` page aren't measured.

## Words in the product's voice

**What.** Screens speak in the product's own voice. Dialogs use little
text and a button that names and does the action. Serious moments get
calm words, not jokes. Who speaks (the app, never "we", except a
companion's inclusive "we") is in [common/voice.md](../common/voice.md).

**Why.** Tern's first-run lines carry its idea ("Bring your mail home.",
"Only you hold the key."). Its inbox zero carried a meme, which a review
flagged as wrong next to a bank statement. The owner chose "All home.
Nothing waits on you."

**Apply.**
1. Write buttons as verbs with their object: "Empty Trash", not "OK".
2. Keep body text to one or two short lines.
3. Read every line aloud next to the most serious message the product
   handles. If it jars, rewrite it.
4. Translate it, and check the translation for the same tone.
5. In languages with gender and case, use full forms that agree, never
   a neutral shortcut. Write "She woke up and is crying", not "Waking".
6. Decline names. Guess the forms ("Elišce" from "Eliška"), and let the
   user correct them.
7. The user's own gender sets past tenses and adjectives. Czech: "jste
   ho uložila / uložil / uložili" (you put him down).

**Why the full forms.** The practices knew "the longest language", but
not inflection. On Scops (2026-11-14) the owner asked for the harder
full forms on purpose: they read as care.

**Check.** No "OK" or "Yes" buttons (`check-ui` outcome, see
[Every button names its outcome](#every-button-names-its-outcome)). No
jokes on screens that can show sensitive content. Every screen that
mentions a person is on the board in every gender. The grammar between
words that a script can decide ("V 10:20", "ve středu") is
`check-copy`'s, per language
([common/voice.md](../common/voice.md#each-languages-grammar-is-checked)).

## Answer the next question where it arises

**What.** When a step can fail or leave the user unsure, the screen
where it happens says what to do next. Not an FAQ, not a help page.

**Why.** After a failed nap in Scops (2026-11-15), the owner had to ask
what to do when the baby is sleepy again ten minutes later. The owner:
"not in an FAQ, but right where they act". The fix put three steps on
the "didn't fall asleep" screen. Ten minutes later, the app asks "Is he
sleepy again?".

**Apply.**
1. For every action, write the question the user will ask right after
   it.
2. Answer it on that screen, in two or three steps, with the next action
   as a button.
3. If the answer depends on time ("in ten minutes"), the app comes back
   and asks. The user doesn't have to remember.

**Check.** Walk each flow and ask "what now?" after every action. The
screen answers it.

## A flow's steps keep their places

**What.** Screens that follow each other with the same design, where
only the content changes, put their shared parts at the same place on
each: the picture, "Step 2 of 5" and the heading. Going back and on,
nothing jumps.

**Why.** On 2 Dec 2026 an app's five onboarding steps had the owl,
"Step N of 5" and the question at five heights, 54 to 120 px down. The
owner, going back and on: "it jumps up and down". Each screen matched
its own board; the boards never matched each other. The text sat on the
picture's bottom, so a two-line question lifted it, and the first step
had no way back, so its row's room was missing.

**Apply.**
1. One header for the flow, built once: hang it from the top, so a longer
   heading grows down, never up.
2. A step without a part the others have (the first step's way back)
   keeps that part's room.
3. The same sizes on every step: the picture, the heading's type.
4. A UI test walks the steps and compares the three places on each.

**Check.** `check-ui` (flow) reads every board that says "Step N of M"
(the language's `stepWords`) or is marked `data-flow="<name>"`. On each,
the step's line, the first heading and the labelled picture beside it
must start where most of the flow's screens have them. A hook's run on
a few boards compares them with the others as last measured, kept by
their content. A screen meant to differ is marked
`data-allow="flow: <the reason>"`. Whether the app matches is
board-match's and the UI test's.

## A way back is a button you can see

**What.** Every way back, and every way out of a screen, is a visible
control with words or a known sign. A gesture (a swipe from the edge, a
shake, a pull) may add a shortcut to it. It is never the only way. In a
flow of steps, every step after the first has it, and what was entered
stays.

**Why.** On 29 Nov 2026 an iPhone app's changed setting opened two
onboarding screens again. Their only way back was a swipe from the left
edge, and VoiceOver's escape. The owner: "Zpět button must be there, the
design cannot hide its intent and must be understandable even by non
power users". A person who doesn't know the gesture is stuck, and
nothing on the screen says so.

On 1 Dec 2026 the same app's first run had five steps and no way back at
all. Its later flow had the header, and the first run was never compared
with it. The owner, on the last step of a beta: "No way back to revise
events".

**Apply.**
1. Draw the way back on the board, in its place: the same one on every
   screen of the flow.
2. In a flow of steps, give every step after the first the same header.
   A test turns back from the last step to the first and finds what was
   entered.
3. Keep the swipe and the escape as shortcuts. They call the same
   function as the button.
4. A screen that closes by itself, or whose only way on is a decision
   the app needs, says so with its buttons. Mark the line of a gesture
   that needs no button: `// practices-allow back: <the reason>`.

**Check.** `check-views` (back) reads the Swift files (`MOTION_FILES`).
It finds a gesture that reads `startLocation.x <` and calls a function
no `Button` in the project calls. A marked line needs a reason of three
words or more. It runs in lint, in claude-hook after an edit and on
Stop, and in pre-commit.

`check-ui` (step) reads the boards. One that says "Step 2 of 5", in its
language's words (`stepWords` in copy-rules), needs a button or link
whose name starts as a way back does (`backWords`). A step under a dialog
is inert and isn't read. A step that can't be undone is marked
`data-allow="step: <the reason>"`. Not read yet (ROADMAP.md): a sheet's drag
down, VoiceOver's escape alone, Kotlin and Compose, and the web. Whether
the button is easy to see is review.

## Motion with a reason

**What.** A motion tells a small story tied to the product's idea, plays
at the moment it is about, then rests. Every motion has a reduced-motion
form.

**Why.** Tern's bird pecks pebbles at the shore on an empty list, and
carries a letter like a fish while mail downloads. Both are tied to its
idea, so they read as serious and specific. A generic spinner would
have said nothing.

**Apply.**
1. Use the product's own mark or objects instead of a generic spinner
   wherever it waits. Every wait over about a second shows it, and a
   pressed control shows it too ([feedback.md](feedback.md)).
2. Play one-off moments once. Loop only while work is actually
   happening.
3. Give every motion a still frame for reduced motion that still makes
   sense.

A resize is motion too: its frames never show squashed words
([below](#a-resize-never-shows-a-squashed-frame)).

**Check.** `check-ui` (motion) renders every board with reduced motion,
and flags any animation that still loops there. A loop that is the
content itself is marked `data-allow="motion: …"`. Every other check
measures the same reduced-motion render. Whether every screen still
reads correctly with reduced motion, and whether a motion tells the
product's story, is review.

## A selection switches at once

**What.** Choosing a bar, a row or a tab changes the highlight in the
same frame. The old choice goes dark and the new one lights at once.
Nothing fades between them. A highlight that slides from the old place
to the new one is the only exception, and it moves as one piece.

**Why.** On 25 Nov 2026 the owner tapped one bar after another on an
iPhone app's two-week chart. It flickered: for a moment the old and the
new bar were both lit. The code set the selected day inside
`withAnimation(.snappy)`, and each bar's colour followed the selection.
So the two bars faded across each other. Apple's own Screen Time chart
switches at once.

**Apply.**
1. Set the selection without animation. Animate what moves because of
   it, such as a scroll to the chosen row, on its own.
2. Numbers that change with the selection may roll
   (`.contentTransition(.numericText())`), as long as the bars don't fade.
3. A highlight that slides on purpose (a capsule under the chosen tab)
   is one shape that moves. Mark that line with
   `// practices-allow motion: <the reason>`.

On a board, declare `slide` with the selector matching **all** fills.
`check-ui` requires one visible element at the sampled times and a
position between the endpoints with motion on. It compares the
painted fill with the pixels underneath at start, middle and end.
It counts connected regions, ignoring tiny flecks below 2% of the ink.
Use `steady` for the fixed button and `still` for its pixels through
cleanup. Keep the labels outside the moving layer.

For example, switch from Folder to Scratch in Jay. Submit immediately:
the value must already be Scratch. Slide one background under fixed
labels while the form folds below them. The switch stays under the
pointer. Jay used 220 ms for the slide and 240 ms for the fold, both
with `cubic-bezier(.2,.8,.2,1)`. Compare with an instant switch at
working speed. With reduced motion, skip travel.

For separate rows, switch selection instantly and ease only the hover.
Point at the next row. Can someone tell which row is selected? Jay
left 8 px between them. Check with the pointer still there after release.

**Check.** `check-motion` reads the Swift files (`MOTION_FILES`). It
finds a selection state set inside `withAnimation`, or followed by
`.animation(_:value:)`. A selection state is a name like `selected…`,
`selection…`, `highlighted…`, `…Selection` or `…Selected`;
`MOTION_SELECTION` adds the app's own. A marked line needs a reason of
three words or more. It runs in lint, in claude-hook after an edit and
on Stop, and in pre-commit. Kotlin, Compose and the web aren't read yet
(ROADMAP.md). Whether a highlight under another name cross-fades is
review.

## A resize never shows a squashed frame

**What.** When a window or a panel changes size, its content is laid out
at the new size for every frame it shows. No frame shows content scaled
to a size it wasn't laid out for: words never stretch or squash, even
for a tenth of a second.

**Why.** Gentes' Settings window shrinks to fit each tab. The owner,
2026-11-18: "I noticed i opened Gerntes settings and went to the Privacy
tab (which is not as tall as the first tab), and the contents were
squashed before they re-rendered and text was looking good again, as if
something was rendered first at 150 px (an exampple), the squashed to
like 80 px and then re-rendered at 80 px to be nice". Then: "make this
last re-rendering issue another rule and check pls". The window changed
size in code, and macOS scaled the last picture it had into the new
bounds until the app drew again, a frame or two later. Gentes f5c8854
pins that picture to the window's top left while it resizes: cropped,
never scaled.

**Apply.**
1. Resize without the system's frame animation, or lay the content out
   at every frame of it.
2. Follow what the platform does with tabs. macOS Settings windows
   animate their height between tabs, with the content laid out at every
   frame; a fixed-size window is the other way.
3. Animate a panel's size (its height, a clip, a crossfade), never a
   scale of its content. A scale that keeps the shape (a popover
   appearing) is fine.
4. Record the resize frame by frame (a screen recording, or animations
   slowed down) and look at each frame. The words keep one size
   throughout.

**Check.** `check-ui` (squash) flags an element holding words that is
drawn scaled out of its shape (`scaleY(.7)`), and one that plays a
`@keyframes` rule that would scale it so, under any media. A drawing
whose squash is its idea, with no words in it, isn't measured. The app's
own resize is review: record it and look at every frame.
