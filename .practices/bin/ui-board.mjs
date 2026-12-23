// What check-ui knows before it renders a board: each rule's name in the
// docs, its fix and what a deliberate exception looks like (every finding
// says how to fix it, common/gates.md); a board's own width; and the probe
// that tells whether a board draws differently in the dark. ui-audit.mjs
// uses it.
import { existsSync, readFileSync } from "node:fs";
import { basename, dirname, join, relative } from "node:path";
import { illustrationReview } from "./ui-artwork.mjs";

// What each rule is for, where it is written, and how to fix it (common/gates.md: every finding says how to fix it).
export const RULE = {
  lifecycle: ["Switches and folds reverse in place", "Press twice during motion, then open and close fully. Keep row actions independent and compare the resting bounds with reduced motion.", "A control that deliberately does not toggle", "ui/behaviour.md"],
  illustration: [...illustrationReview, "-", "ui/design-before-build.md"],
  missing: ["A page is measured with its style, scripts and fonts", "Link it so it loads from here: relatively (app.css), or from the site's root with UI_ROOT=<the folder the site is served from> in .practices/config. Nothing else was measured on this page.", "-", "common/gates.md"],
  align: ["Buttons follow the column", "Start the row where the text starts (main action first, escape last), or fill the column with equal parts; one forward action may sit at the trailing edge.", "A surface the platform draws (a macOS alert)"],
  contain: ["Nothing runs past the surface it is drawn on", "Make the surface wider, let the row wrap, or shorten the words.", "A badge or tooltip that hangs over an edge on purpose"],
  room: ["A word keeps room inside its shape", "Pad the shape (6 px or more each side), let its column grow with its word (minmax(max-content, 1fr)), or shorten the word.", "A highlight drawn tight around its words"],
  clip: ["Nothing is cut off by a box too small for it", "Make the box fit its content, or let the content wrap.", "A list that scrolls, drawn mid-scroll"],
  gap: ["Separate targets keep their distance", "Keep 8 px between separate targets; make a repeated action the whole row.", "A segmented control, a grid of like cells, list rows inside one card"],
  "text-size": ["Nothing anyone reads under 11 px", "Use the 11 px floor of the type scale.", "A glyph inside a shape (an avatar's initials)"],
  ring: ["Tone, not outlines: a meaningful ring is drawn with outline", "Draw the ring with outline (and outline-offset), not box-shadow.", "A hairline the platform itself draws"],
  shadow: ["Depth and texture from a concept: shadows fall away from the light", "Give the shadow a downward offset of at least a quarter of its blur.", "Something the concept says glows (a lamp)"],
  halo: ["Spacing is measured from what you see: 16 px from a visible edge to text", "Move the text or the ringed object until 16 px separate them.", "A checkbox ring beside its own label"],
  inset: ["Spacing is measured from what you see: what covers an edge takes room from the padding", "Add the covered part to the padding on that side (the overlap plus the padding the other sides keep), or move the cover off the text.", "A badge that hangs over a card's corner on purpose"],
  centre: ["Centred means on the axis", "Let the centred block take its column's full width, or centre it in the column.", "-"],
  state: ["A choice changes everything it owns, and like controls keep one look", "Draw the state with outline, colour or a fill; never with padding, a border or a weight that changes size.", "-"],
  load: ["The app loads it by itself", "Load it when the screen opens, show the work (a placeholder that ends), and drop the button; a failure says so and offers a retry.", "The person picks what to load (a file), or the load costs them (roaming data, their own changes overwritten)", "common/it-just-works.md"],
  step: ["A way back is a button you can see", "Give every step after the first a labelled way back in the same place (\"Back\", \"Previous step\"), what was entered kept.", "A step that can't be undone, and says so with its buttons", "ui/visual-craft.md"],
  concentric: ["A rounded shape inside another is concentric", "Make the outer radius the inner one plus the inset between them (around text, at most the padding), and pad it the same on both axes under the corner; when the scale has no such step, change the padding or the inner radius, not the sum.", "A chip whose line height pads it vertically, as the design records", "ui/visual-craft.md"],
  lone: ["A line that breaks stays one block", "Stretch the items to share the line, or let the lone item take the whole line (flex: 1 0 auto in a wrapping row; align-self: stretch in a stack of lines).", "A short line meant to stand apart, such as an add chip after a list", "ui/visual-craft.md"],
  action: ["The action colour marks actions and selection only", "Keep the action colour for what acts and what is selected: set body text in the ink, fill the page and large areas with a neutral, and make every button but the screen's one primary quiet (a tone fill, an outline-free secondary).", "A link inside a sentence that is styled as text, or a promotional page that is one call to action"],
  palette: ["A palette of neutrals and the declared accents", "Use a colour token of DESIGN.md (a tint of one passes); a new accent is the owner's call, added to DESIGN.md's colors: with a Do and a Don't first. Text and pages take DESIGN.md's ink and surface, not pure black or white, unless DESIGN.md holds them as tokens.", "A colour the content brings (a partner's logo, a photo, a flag): mark it data-content"],
  shape: ["One button shape, and one radius per role", "Draw every button in DESIGN.md's rounded.button (a pill at 9999px, or its one radius), and each role (card, control, sheet) in its rounded: token; with none declared, the board's most common shape, then record it in DESIGN.md.", "A control the platform draws (a segmented control, a stepper)"],
  near: ["Edges that almost line up, line up", "Start it where the others in its column start (the same icon size, gap and padding in every row), or move it 8 px or more so it reads as a column of its own.", "An indent meant to read as one, such as a reply under its message", "ui/visual-craft.md"],
  object: ["One object, one drawing", "Draw every appearance from one source: the same drawing, its proportions kept, its corners scaled with it and its lines in the same screen pixels (vector-effect: non-scaling-stroke when it scales).", "An appearance meant to read as another state of the object, such as a crumpled letter", "ui/visual-craft.md"],
  flow: ["A flow's steps keep their places", "Give every screen of the flow one header: the picture, the step's line and the heading at the same place, hung from the top so a longer heading grows down; a step with no way back keeps that row's room.", "A screen of the flow that is meant to look different", "ui/visual-craft.md"],
  island: ["What the system draws is tried where the system draws it", "Draw it within 160 pt, the camera's row included: everything starts 37 pt down or stands beside the 125 pt of the camera.", "-", "mobile/devices.md"],
  outcome: ["Every button names its outcome", "Say what happens: the action's verb and object (\"Remove\"), and for the way out, what stays (\"Keep the app\", \"Keep editing\").", "A surface the platform draws (a macOS alert), in the platform's words"],
  icon: ["A drawn icon set: every main button carries an icon", "Add the family's icon for the button's action.", "An escape button (Cancel), or two answers that must weigh the same"],
  family: ["A drawn icon set: every icon comes from the product's one drawn family", "Draw the icon in the family (grid, weight, caps), keep its picture where people know it, and put it in the board's sprite (data-family).", "A third-party mark, or the maintainer's own icons kept on purpose"],
  "same-look": ["One anatomy per job: like controls keep one look", "Build both from one component, or give the different one its own class and reason.", "-"],
  safe: ["Both safe areas belong to the frame", "Draw both safe areas in the one phone frame; end content the safe area plus 8 px above the bottom; let a dense screen scroll, its main action pinned above the home indicator.", "A screen drawn mid-scroll, cut by its frame"],
  wrap: ["A button label stays on one line", "Shorten the label, give the button its own row, or make it a list row; stacked content sits in a flex column.", "A card-sized target whose text is a paragraph"],
  join: ["A joined line breaks between its parts", "Keep the joined line on one line (white-space: nowrap) where it fits, and give each part its own line, without the separator, where it doesn't; in a sentence that wraps anyway, tie the separator to both words with no-break spaces (&nbsp;·&nbsp;).", "A separator quoted in a sentence, not joining parts"],
  stack: ["Alike buttons stacked become one block", "Make the two one block (one surface, rows rounded only at its ends, a hairline between), or put a word between them (\"or\"), or give the second a different look.", "Two answers a platform alert stacks itself"],
  scale: ["Every spacing and radius is a step of the one scale", "Use the nearest step named, by its token (var(--space-…), var(--radius-…)), on the element and in whatever set it (an em, a percentage, a framework's or the browser's default). Not there? Ask the owner, then add the step to DESIGN.md's front matter first.", "An object's own geometry, such as an icon drawn at 24 px, or a control the platform draws", "ui/design-before-build.md"],
  corner: ["A block's pieces round only its outer corners", "Square the corners on the edge the two pieces share (border-radius: 0 there, or let the block round and clip: overflow hidden on the parent), or move the pieces 8 px apart so they are two things.", "Two separate things that only happen to touch, such as a tooltip against its field"],
  picker: ["The open menu belongs to the product", "Use the product picker, including its open list. Keep board controls outside the mock.", "The product deliberately uses a platform picker", "ui/pickers.md"],
  walk: ["A proposal is tried in use", "Replay the named step. Check its target, the linked selection and which controls should stay still.", "-", "ui/behaviour.md"],
  column: ["List labels share a starting edge", "Reserve the same leading slot for an icon, a letter and an empty slot. Remove automatic margins. Give nested rows their own aria-level.", "Separate columns in the same list"],
  highlight: ["Separate highlights have room", "Inset the fills, leaving daylight between them and space beside a scrollbar. Keep the hit targets generous.", "One joined selection"],
  divider: ["A highlighted row has one edge", "Remove the divider on the highlighted edge, including the adjacent row's border.", "A section boundary"],
  "picker-inset": ["A picker has room at both ends", "Match the outside arrow inset to the label inset and reserve a gap before the arrow.", "An asymmetric optical correction"],
  "icon-tone": ["An enabled action looks enabled", "Remove the muted colour on the SVG or its path. Inherit the enabled label's colour and check contrast on hover.", "Deliberate multicolour artwork"],
  linked: ["Linked views show the same choice", "Set selection and panel visibility from one state. Check aria-controls and the rendered result after switching.", "A separate panel loaded on demand"],
  "focus-ring": ["Focus surrounds the whole search field", "Draw the ring on the wrapper with :focus-within and remove the inner outline only after the wrapper shows focus.", "Independent fields within one search form"],
  names: ["Similar choices stay distinguishable", "Keep the differing suffix visible. Shorten the shared prefix, wrap, or give the names more room.", "Another visible detail distinguishes these choices"],
  disclosure: ["Details open under the row that owns them", "Move the expanded section directly after its trigger, ahead of the next row. Use a named region for a separate inspector.", "A separate inspector shared by several rows", "ui/behaviour.md"],
  diagram: ["A moving mark stays on its route", "Draw round dots in screen coordinates above the paths. Point data-dot at the path the dot follows.", "-", "ui/visual-craft.md"],
  artwork: ["The illustration and its badges paint", "Check the image or mask in the delivered file, the layer order and the ink against its ground. Use inline SVG for an unavailable mask.", "-", "ui/visual-craft.md"],
  menu: ["A time turns on a wheel; a menu holds a handful", "Pick a time with the platform's time picker (a wheel, in minute steps) and a long list on a wheel or a list screen; keep a menu to a few fixed choices.", "A menu of fixed commands that grew past 12 on purpose", "ui/pickers.md"],
  stripe: ["A box has no stripe down one side", "Drop the stripe: say it with the product's own sign (the chip or badge it already uses for that meaning, an icon at the line's start), or tint the whole box.", "A progress bar along a card's edge, or a quotation in a reading page", "ui/visual-craft.md"],
  sheet: ["A sheet's page is inert, and the board says so", "Mark everything drawn before the dialog in its screen aria-hidden=\"true\" (inert in the product); the board's writer can do it in one place.", "A dialog that isn't modal (a popover)"],
  contrast: ["Text passes contrast: 4.5:1, or 3:1 for large text", "Darken (or, in the dark theme, lighten) the text or its ground.", "A disabled control, which also says it is disabled"],
  mark: ["A mark holds at its smallest size", "Measure it where it ships smallest: every stroke 1 px or more, no leftover piece of a cut, the brand element 10 px or taller, and the brand touching the letters or a quarter of a stroke clear of them.", "A mark only ever shown large, a poster or a splash", "ui/identity-pass.md"],
  ink: ["A glyph keeps one ink", "Print the plane or fill as a faint tint of the stroke's colour, or a neutral (white or black at low alpha, the paper).", "A glyph meant to carry two colours (a flag)"],
  fallback: ["Every face draws the product's own language", "Load the face's subset that has the letters (Google Fonts: the latin-ext subset for Czech), or choose a face that has them; check the spacing around marks like ď and ť by eye.", "A sign the face lacks on purpose, drawn by the system (an arrow)", "ui/identity-pass.md"],
  tabular: ["Roles by meaning: times and counts in tabular figures", "Set font-variant-numeric: tabular-nums on it (or its role's class), or give times the interface face, whose figures are tabular.", "A time set as a word, never changing or lined up (a title)", "ui/identity-pass.md"],
  busy: ["A press answers at once: a busy control takes no more presses and says what is happening", "Disable it (disabled, or aria-disabled=\"true\"), its shortcut and menu item too; drop the pointer cursor; name the work in progress form, ending in … (U+2026): \"Opening Enterprise Architect…\".", "A control whose press stops the work (Stop)", "ui/feedback.md"],
  working: ["Work shows it's happening: a busy control moves while it works", "Play the work's own motion inside the control (the product's mark, not a generic spinner), from the press until the result shows.", "A control the board draws busy, whose motion is drawn elsewhere on the screen", "ui/feedback.md"],
  motion: ["Motion with a reason: with reduced motion, nothing loops", "Stop the loop under @media (prefers-reduced-motion: reduce) and rest on a still frame that still makes sense; words in progress form (\"Installing…\") say it's working.", "A loop that is the content itself (a video the person started)"],
  pop: ["A change you can see moves", "Give it a transition from where it was, 150 to 300 ms, eased out: a fade (opacity) and a fold (height, with interpolate-size: allow-keywords, or grid-template-rows 0fr to 1fr) for what comes and goes, @starting-style for what enters, a transition on the tone or size that changes; keep what leaves drawn until its fade ends. With prefers-reduced-motion, a fade or nothing.", "A change that is the content itself (a live value, a caret), or a jump the person asked for", "ui/behaviour.md"],
  squash: ["A resize never shows a squashed frame", "Animate the size and let the content lay out at every frame (or resize without the animation, or crossfade); never scale content to a size it wasn't laid out for.", "A drawing whose squash is its idea (a bouncing ball), with no words in it"],
  allow: ["Every exception has a written reason", "Write data-allow=\"rule: a reason of at least three words\".", "-"],
};


// --- A board's own width: canvas.json beside it, or its viewport meta. 0: none, it renders at UI_WIDTHS.
export function fixedWidth(file) {
  const canvas = join(dirname(file), "canvas.json");
  if (existsSync(canvas)) {
    let boards;
    try { boards = JSON.parse(readFileSync(canvas, "utf8")).boards || {}; } catch (err) { throw new Error(`${canvas} isn't JSON (${err.message}). Fix it, or remove it.`); }
    const b = boards[basename(file)] || boards[relative(dirname(canvas), file)];
    if (b && +b.w > 0) return +b.w;
  }
  const head = readFileSync(file, "utf8").slice(0, 20000);
  const meta = head.match(/<meta\b[^>]*name=["']?viewport["']?[^>]*>/i);
  const w = meta && meta[0].match(/content=["'][^"']*\bwidth\s*=\s*(\d+)/i);
  return w ? +w[1] : 0;
}
// Whether a page fits itself to the screen (<meta name="viewport" content="width=device-width">): a site's
// page or a proposal page, read on phones as well as on a desk.
export function fitsScreen(file) {
  const head = readFileSync(file, "utf8").slice(0, 20000);
  const meta = head.match(/<meta\b[^>]*name=["']?viewport["']?[^>]*>/i);
  return !!meta && /content=["'][^"']*\bwidth\s*=\s*device-width/i.test(meta[0]);
}
// Whether the board draws differently in the dark: a prefers-color-scheme rule, light-dark(), a dark
// color-scheme, or a script that asks. A sheet it can't read (another origin) counts as themed.
export const THEMED = `(() => {
  const has = (rules) => { for (const r of rules) {
    if ((r.media && /prefers-color-scheme/.test(r.media.mediaText)) || (r.conditionText && /prefers-color-scheme/.test(r.conditionText))) return true;
    if (r.cssText && /light-dark\\(|color-scheme:[^;}]*dark/.test(r.cssText)) return true;
    if (r.cssRules && has(r.cssRules)) return true; } return false; };
  for (const sh of document.styleSheets) { if (sh.media && /prefers-color-scheme/.test(sh.media.mediaText)) return true; try { if (has(sh.cssRules)) return true; } catch { return true; } }
  if (document.querySelector("source[media*=prefers-color-scheme], [style*=light-dark], [style*=color-scheme]")) return true;
  return [...document.scripts].some((x) => /prefers-color-scheme/.test(x.textContent));
})()`;
