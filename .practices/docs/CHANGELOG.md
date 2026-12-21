# Changelog

What changed for the projects that use the practices. Written by hand,
newest first, in the kinds common/changelog.md describes.

## 1.40.0 (2026-12-15)

### New

- **Try switches, checkboxes and folds beyond the press sample.**
  `check-ui` reverses a press halfway, then goes both ways in normal
  and reduced motion. It reports completed cycles, omissions and
  controls that need a separate walk.
- **Review text-only states before adding a picture.** Boards and
  proposal pages ask what a drawing could explain or make distinctive.
  To keep words alone, record why in at least three words on the state.
- **Look inside GPUI folds.** The motion check now catches more
  conditional rows and disclosure arrows that swap instead of turning.

### Fixed

- **Measure picker spacing on one hover frame.** A moving background
  could make the arrow appear to overlap a correctly spaced label.
- **Read the visible half of comparison sliders.** Automatic checks
  group marks with identical names and bounds under a clipping layer.
  Explicit paint checks still test individual targets.

## 1.39.0 (2026-12-15)

### New

- **The checker tries the controls people actually use.** It checks
  linked tabs, overlapping row highlights, label columns, search
  outlines, picker spacing and muted icons. The agent sees relevant
  review tasks when a proposal needs a fresh critique.
- **Proposals can prove what happens after an interruption.** Replay
  a switch, a draft, keyboard input or a clipboard failure with motion
  on and off. Sixteen [installed examples](guides/how-it-works.md#installed-scenarios)
  show how to assert the exact destination and visible result.
- **Try the edges and reverse a fold in progress.** Boards can replay
  pointer presses, drags and keyboard input, compare a returning picture
  and check what gets submitted before motion ends.
- **A drawing can fail even when its box is right.** Mark a centre,
  axis, mask or curved gap for pixel checks at 1× and 2×. Moving SVG
  dots get checked along their path, at crossings and after resize.
- **Look inside the control.** The checker compares painted row fills,
  search rings, button icons and picker arrows. Walks can catch a
  split highlight or a stale answer before a fold finishes.
- **An update checks existing screens again.** The next edit or Stop
  brings new findings to the agent even when the app hasn't changed.
- **Known jumps reach the agent.** `check-motion` reads unresolved
  changes in `docs/design/motion.toml` and suggests the intended motion.
  It also flags abrupt GPUI hover styles, Compose branches and CSS state changes.
- **Boards get tried in use.** `check-ui` samples pointer hovers and flags
  system dropdowns and details that open beneath the wrong row. Boards can declare
  [steps to replay](guides/how-it-works.md#try-a-board-in-use) and mark
  the path a diagram dot follows.
- **An empty picture can fail the check.** `check-ui` compares visible
  artwork with the pixels underneath. Mark an essential badge with
  `data-art` to check it separately.

### Fixed

- **Scrolled-away rows no longer collide with the toolbar.** The gap
  check still catches overlaps where a row remains partly visible.
- **Mixed colours count towards contrast.** The checker now reads
  `color-mix()` instead of measuring against the layer underneath.
- **A closing panel can stop accepting input while still visible.**
  Making it inert no longer counts as disappearing in a frame. A
  replacement row that paints the same pixels can pass too.
- **A checkbox that jumps when a row finishes opening can fail the check.**
  The agent sees which control moved, by how much and after which press.
  The checker also tries desktop disclosures unavailable in the phone preview.
- **Board presses now run with the animation clock ticking.** A row’s
  background disappearing abruptly when a fold finishes can fail the gate.

## 1.38.0 (2026-12-14)

### New

- **Every version is semver** (`common/releases.md`). A version is
  MAJOR.MINOR.PATCH in every place it is written: the tag, the
  changelog, the release commit, every manifest and the store's record.
  Never "1.0": App Store Connect named an iOS app's first version that
  by itself, while its tags said 0.1.0.
- **`check-version`** reads every version a project writes: Cargo.toml,
  pyproject.toml, package.json, plugin.json, Expo's app.json,
  `MARKETING_VERSION` (an Xcode project, an .xcconfig), XcodeGen's
  project.yml, any `*Info.plist`, Gradle's `versionName`, pubspec.yaml
  and the changelog's headings. Each must be X.Y.Z, a pre-release as
  `X.Y.Z-rc.1`, a build only as `+N`, and the files in `VERSION_FILES`
  must agree. `VERSION_EXCLUDE` and `practices-allow version:` leave out
  what isn't the product's. It runs in lint and on every commit; `--list` shows each
  version with where. After this update a two-part version fails every
  commit until it has three numbers.
- **A release commit and its tag say X.Y.Z.** A release commit is one
  whose changelog gains one version's section, newer than the rest
  (Unreleased turned into it, or added below a kept `## [Unreleased]`;
  not "## 0.1" rewritten as "## 0.1.0"), or whose subject is
  `VERSION_PRODUCT` and a version. The commit-msg hook, and CI on each
  pushed commit, refuse its subject unless it is `<Product> X.Y.Z`;
  "Update Node 20" isn't a release, and a merge isn't judged. A new pre-push hook refuses a tag that names a
  version ("1.0", "v1.0", "V1.0.0") unless it is `vX.Y.Z`, `vX.Y.Z+N` or
  a major alias `vN`.
  It comes with the update: git already reads the kit's hooks folder.
- **The store's version record says the tag's version**
  (`mobile/releases.md`). Before the upload, the release renames App
  Store Connect's version in preparation to the tag's X.Y.Z, with the
  API call to do it.

### Changed

- A native project's placeholder version is `0.0.0`, not Xcode's "1.0"
  (`mobile/releases.md`). adopt-practices lists every version and fixes
  the two-part ones.

## 1.37.0 (2026-12-14)

### New

- **A change moves only what it names** (`ui/behaviour.md`, "No layout
  jumps"; `rust/gpui.md`, "A still check beside the pop watcher"). In a
  GPUI app the window tests record every probe's bounds. They fail when
  a change moves a part its motion line doesn't list in `also`.
- **Room is measured in the window** (`rust/gpui.md`). A window test
  keeps every control in the header 8 px above and below it. On macOS
  it starts past the window buttons.

## 1.36.0 (2026-12-11)

### New

- **A change you can see moves** (`ui/behaviour.md`). What appears,
  leaves or changes its look when a state flips takes a short, eased
  animation; nothing swaps in one frame.
  - `check-motion` (pop) reads Rust with GPUI, SwiftUI, React Native and
    React: a style switched on a state (`.bg(if lifted …)`,
    `flag ? a : b`), a view or element shown on a flag with nothing
    animating it. A tween's value, a selection, a press, the theme and
    the platform's settings pass; `practices-allow pop: <reason>` marks
    an instant change on purpose.
  - Each finding says how to animate it in its own stack.
  - `check-motion` now reads `.rs` files too (`MOTION_OTHER_FILES`);
    only those with a `gpui::` path are read for pop. Its other rules don't
    read Rust.
  - `check-ui` (pop) catches what code can't show: on each board, with
    motion allowed, it presses each control and compares every element
    before the press, two frames after it and once it settles. Something
    already final two frames in, with nothing animating it, popped. A
    selection, a field and a link away aren't pressed;
    `data-allow="pop: <reason>"` marks a deliberate one.
  - `rust/gpui.md`, "A pop watcher in debug builds": probes on the parts
    that come and go, and a watcher that logs each change landing in one
    frame. In its first walk it found 7 real pops in a GPUI app.
  - From a GPUI app whose owner found five such changes by eye in one
    day (11 Dec 2026).

- **Cold reads from a screen's text, for about a sixth of the tokens**
  (`ui/visual-craft.md`, "A screen says what it is about").
  - `screen-text` turns an XCUITest hierarchy into the screen's text:
    one line per thing on the screen, its kind and its words.
  - `cold-read` has each screen with no current record read by one bare
    `claude -p` call: `--safe-mode`, no tools, an empty folder, only the
    brief and the screen. It reads the text first and the picture only
    when the text is in doubt, and writes the record.
  - Measured on 8 Dec 2026: about 750 tokens for a text read, 4,700 for
    a picture, against about 20,000 for an agent per screen before it
    read anything.
  - `check-cold-read` reads a screen's text in its picture's place, and
    hashes the text, so a new colour reopens no record.
  - New settings: `COLD_READ_PICTURES`, `COLD_READ_MODEL`,
    `COLD_READ_CLAUDE`.
- **A word keeps room inside its shape** (`ui/visual-craft.md`). A
  product site's chips drew a long Czech word edge to edge on a phone,
  and no gate had laid the site out at a phone's width.
  - `check-ui` (room): each line of text keeps 6 px from the left and
    right edges of the fill or edge it's drawn on. A single glyph, an
    inline element, covered text and a shape that scrolls are left out;
    `data-allow="room: …"` marks a deliberate one.
  - A page that fits the screen (`width=device-width`) renders at
    `UI_PHONE_WIDTHS` (375 and 390 px, a new setting) as well as
    `UI_WIDTHS`. Projects with responsive pages in `UI_BOARDS` get two
    more renders per page, and may get new findings: hold them with
    `check-ui --write-baseline`.
  - A product's site belongs in `UI_BOARDS`.

## 1.35.0 (2026-12-08)

### New

- **A screen says what it is about** (`ui/visual-craft.md`). Every screen
  names its subject in its own words: what it is for, and what it asks.
  A word that points ("one of them") has its noun on the same screen, a
  permission primer names its permission, and every shipped language is
  judged, the source first. A tester found two onboarding screens that
  said neither, in English as much as in Czech.
- **A pointer has its noun** (`check-copy`, `pointer`, `pointer-cs`,
  `pointer-es`). "One of them", "jeden z nich", "una de ellas" and their
  close variants fail when nothing earlier in the same string names what
  they point at: "Pick up to 3. … one of them" fails, "Pick up to 3
  goals. … one of them" passes. A deliberate one is marked
  `practices-allow copy: <the reason>`, in a string catalog's entry
  comment too. After this update, such a line fails until it names its
  noun or is marked; `check-copy --write-baseline` holds today's.
- **A primer names its permission** (`check-permission-words`, primer).
  A view that asks the OS for a permission says "notifications",
  "upozornění", "notificaciones" (or the location, the camera, Screen
  Time…) in its own copy, in every language the string catalogs ship. A
  request inside Swift's `#if DEBUG`, or on the same line as
  `if (BuildConfig.DEBUG)` or `if (__DEV__)`, is left out, and a view
  that asks but isn't the primer is marked `practices-allow permission:
  <the reason>`. After this update a view that asks and whose copy lives
  outside the code or a string catalog (strings.xml, an i18n JSON) fails
  until it is marked.
- **A cold read of every screen** (`check-cold-read`). Each screenshot
  under `COLD_READ_SHOTS` (a folder per language) has a record under
  `COLD_READ_RECORDS`: a fresh reader's one-line answer, the words that
  point and what they point at, and a verdict. The gate fails a
  screenshot with no record, a picture changed since its read, an
  unclear verdict and a record missing a line, each with its fix. The
  reader's brief is in the rule. Off, and saying so, until
  `COLD_READ_SHOTS` is set; `bin/install` lists it as off in a project
  with a UI. There is no baseline: have every screenshot read and
  recorded before setting it.

### Changed

- **Whether a primer's reason is clear is checked** (`ui/consent.md`,
  "Explain before the permission prompt"). It was left to review; now
  the primer check and the cold reads answer it.

## 1.34.0 (2026-12-07)

### Changed

- **A redrawn picture counts as a changed mock** (`ui/design-before-build.md`,
  "Every mock is critiqued before it's shown, and again after it
  changes"). `check-page` (reviewed) now hashes the bytes of each `<img>`,
  SVG `<image>` and background image in a mock. A picture redrawn under
  the same name says the mock changed since its review. Another site's
  picture counts by its address, so the hash doesn't change offline. A
  mock with no pictures keeps its hash. After this update, a mock that
  shows pictures says once that it changed since its review. Have it
  critiqued again. If its pictures are as reviewed, record the new hash
  the finding gives.
- **Depth on every surface, the app icon too** (`ui/visual-craft.md`,
  "Depth and texture from a concept"). It said "a mobile design". Depth
  directions now differ in at least two of idea, ground, material and
  composition. An app icon takes the platform's own glass: its layers
  built for Icon Composer, the glass and shadow left out of the drawing.
- **Real context is the owner's own surroundings** (`ui/visual-craft.md`,
  "Show it in real context"). Ask for a picture of their Dock, home
  screen or desktop, and show the options beside what they run.
- **The brief lists the maker's other products** (`ui/identity-pass.md`,
  "Identity first"): a seventh heading, Siblings, with each one's
  signature. "Before you show anything" holds every option against it,
  and each recommendation against what the owner rejected before.
- **A prompt for a tool that draws better** (`ui/design-before-build.md`,
  "When the agent can't edit the design"). When the agent's own drawings
  can't reach the bar, the drawing goes out as a prompt with a sync-back
  list.

## 1.33.0 (2026-12-05)

### New

- **Motion starts fast and lands soft** (`ui/behaviour.md`). `check-motion`
  (ease) finds a linear curve on interface motion: SwiftUI's `.linear` in
  `withAnimation` or `.animation`, UIKit's `.curveLinear`, Compose's
  `LinearEasing`, React Native's `Easing.linear`, and a CSS transition or
  animation timed `linear`. It now reads Kotlin, TypeScript, JavaScript and
  CSS too (`MOTION_OTHER_FILES`; tests, `node_modules` and built files
  left out). Ease out or spring instead. A repeated animation (a spinner)
  passes, its spec written in the loop or in a name the file passes to it; continuous motion that doesn't repeat is marked
  `practices-allow continuous: <what runs>`. After this update, a linear
  curve fails `ease` until it eases or is marked;
  `check-motion --write-baseline` holds today's.
- **Nothing enters from scale 0** (`ui/behaviour.md`). `check-motion`
  (enter) finds a view that enters from under 0.9 of its size: SwiftUI's
  `.transition(.scale)` (which starts at 0) or `.scale(scale: 0.8)`, a
  `.scaleEffect(shown ? 1 : 0)`, Compose's `scaleIn()` (0 too), Reanimated's
  `ZoomIn`, a CSS `scale()` in a keyframe's `from` or in
  `@starting-style`, and a CSS rule that rests at a uniform `scale(0)`
  under a transition (keyframes that loop and a `scaleX(0)` underline
  pass). Start at about 0.97 with a fade. After this update,
  such an entry fails `enter` until it changes or is marked
  `practices-allow enter: <reason>`; `check-motion --write-baseline` holds
  today's.
- **Interface transitions stay under about 300 ms** (`ui/behaviour.md`).
  `check-motion` (duration) finds a written duration over 300 ms:
  SwiftUI's `.easeOut(duration: 0.5)` and its other timed curves, UIKit's
  `withDuration:`, Compose's `tween(500)` and `keyframes`, React Native's
  `Animated.timing` and `withTiming`, and a CSS transition's or
  animation's duration (not its delay). Springs and repeated motion pass.
  After this update, such a transition fails `duration` until it is
  shortened or marked `practices-allow duration: <reason>` (continuous
  motion: `practices-allow continuous`); `check-motion --write-baseline`
  holds today's.
- **A press answers in the same frame** (`ui/behaviour.md`). `check-motion`
  (press) finds a pressed look that waits or eases in slowly: in a SwiftUI
  button style, an `.animation(_:value: configuration.isPressed)` with a
  `.delay` or a curve over 150 ms (an `.easeInOut` with no duration is
  0.35 s); in Compose, an `animate*AsState` from `collectIsPressedAsState()`
  with a tween over 150 ms or a `delayMillis`. After this update, such a
  press fails `press` until it answers at once or is marked
  `practices-allow press: <reason>`; `check-motion --write-baseline` holds
  today's.

### Changed

- **`check-motion` holds an app's findings from before a rule** (`common/gates.md`,
  "A ratchet for a rule you can't meet yet"). `check-motion --write-baseline`
  writes today's findings per file and rule to `.practices/motion-baseline`
  (`MOTION_BASELINE`). A count may only fall: one more fails and lists them
  all, one fewer asks you to lower it. Every run says how many findings it
  holds, and `--held` lists each with its fix. The ratchet itself fails
  nothing that passed before; the new motion rules above do, until held.
- **lint's step for `check-motion` is called "motion"**, not "selections":
  it runs every motion rule, so its findings read "motion failed:".

## 1.32.0 (2026-12-05)

### New

- **DESIGN.md is in Google's format, and holds every colour the code
  draws** (`ui/design-before-build.md`). `check-design` reads `DESIGN.md`
  as Google's DESIGN.md format writes it (front matter, its keys, colours,
  dimensions, references, a `primary` colour, the sections in order), and
  asks for a Do and a Don't line naming each colour token and a
  `## Known gaps` section. Every colour constant in the Swift and CSS
  must be a token's colour, in both themes, and every token must be
  drawn. A part with a palette of its own, such as a website, is named in
  `PALETTE_EXCLUDE` with its reason, and left out. Start from
  `.practices/docs/templates/DESIGN.md.example`. After this update, every
  `DESIGN.md` that 1.31.1 accepted also fails `format` until it names a
  `primary` ("has no primary") and gives each colour token a Do and a
  Don't line (one finding per colour token, a `## Do's and Don'ts`
  section or not), and fails `drift` until it holds every colour the code
  declares; `check-design --write-baseline` holds today's, and the count
  only falls as lines are written.
- **The action colour marks actions and selection only**
  (`ui/visual-craft.md`). `check-views` and `check-ui` (action) find
  text in the action colour (`DESIGN.md`'s `primary`, or the app's tint)
  outside a button, a link or a selection, the action colour filling a
  screen, and two primary buttons side by side. On boards they read the
  product's screens only (`data-frame`, or a `.phone` or `.device`
  frame), not a proposal's page around them. After this update, such
  a view or a board fails `action` until it changes or is marked
  `practices-allow action: <reason>`; `check-views --write-baseline` and
  `check-ui --write-baseline` hold today's. `check-views` and `check-ui`
  don't read `DESIGN_FILE` yet: they read `SCALE_FILE`, or `DESIGN.md`,
  `design/DESIGN.md`, `docs/DESIGN.md`, and say so when `DESIGN_FILE`
  names another file.
- **A palette of neutrals and the declared accents**
  (`ui/visual-craft.md`). With `DESIGN.md` colours, `check-views` and
  `check-ui` (palette) find a colour with a hue that no token holds, and
  pure white or black text or page that `DESIGN.md` holds no token for.
  Content brings its own colours: a picture drawn in SwiftUI (a mascot,
  a flag, a `Canvas`), code inside `#if DEBUG`, images, an app's icon or
  a logo, `data-content`, and the parts `PALETTE_EXCLUDE` names. On
  boards, only the screens are read. Fix with a token, or record the
  colour in `DESIGN.md` first. After this update, such a view or board
  fails `palette`; `check-views --write-baseline` and
  `check-ui --write-baseline` hold today's.
- **One button shape, and one radius per role** (`ui/visual-craft.md`).
  `check-views` and `check-ui` (shape) hold every button to `DESIGN.md`'s
  `rounded.button` (a pill at `9999px`), or, with none, to the project's
  most common shape; sheets, cards and fields to their `rounded:` token.
  After this update, a button or a role off its shape fails `shape`;
  `check-views --write-baseline` and `check-ui --write-baseline` hold
  today's.

### Changed

- **"Tone, not outlines" carries its counter-view** (`ui/visual-craft.md`).
  46 of 134 brand design systems separate surfaces with hairlines, 12 by
  tone alone; the rule stays, and says why and when a line-drawn identity
  records its exception.

## 1.31.1 (2026-12-05)

### Fixed

- **A project with a UI and no DESIGN.md passed every gate**
  (`ui/design-before-build.md`, "A project with a UI has a DESIGN.md").
  `check-design` finds a project's UI (SwiftUI, UIKit, AppKit, Compose,
  components, HTML, CSS, boards) and fails when there is no `DESIGN.md`,
  or its front matter lacks `name:`, `colors:`, `typography:`,
  `spacing:` or `rounded:`. After this update, such a project fails lint,
  the agent's gates and every commit until it writes one, from its real
  code and with its owner (the format:
  `.practices/docs/templates/DESIGN.md.example`), and commits it: an
  ignored DESIGN.md doesn't count. Nothing turns it off and no baseline
  holds it; a project with no UI is told "DESIGN.md not required".

## 1.31.0 (2026-12-05)

### New

- **A sheet sized to its content scrolls when it is taller than the
  screen** (`ui/behaviour.md`). `check-views` (detent) finds a SwiftUI
  sheet sized with `.presentationDetents([.height(…)])` that has nothing
  in it that scrolls. Put the content in `ScrollView { … }` with
  `.scrollBounceBehavior(.basedOnSize)`. After this update, such a sheet
  fails until it scrolls or is marked `practices-allow detent: <reason>`;
  `check-views --write-baseline` holds today's.
- **A plain-style button takes taps on its whole frame**
  (`ui/visual-craft.md`). `check-views` (hit) finds a SwiftUI button in
  `.buttonStyle(.plain)` or `.borderless` framed larger than its words,
  with no `.contentShape`: only the words took taps. Add
  `.contentShape(Rectangle())` after the frame, in the label. After this
  update, such a button fails until it has one or is marked
  `practices-allow hit: <reason>`; `check-views --write-baseline` holds
  today's.
- **Text meets its contrast, on boards and in the app's code**
  (`ui/visual-craft.md`). `check-views` (contrast) resolves an app's
  colour constants (`Color(hex:)`, `Color(light:dark:)`,
  `Color(red:green:blue:)`, a `UIColor` closure per theme) and measures
  each text's colour on its background, in both themes, against WCAG's
  4.5:1 (3:1 for large text). A ButtonStyle is measured with its
  defaults and each way the app makes it. Every run says how many pairs
  it measured and how many it couldn't read. After this update, text
  under its ratio fails until its colour changes or it is marked
  `practices-allow contrast: <reason>`; `check-views --write-baseline`
  holds today's.
- **A line that breaks stays one block** (`ui/visual-craft.md`). A row
  of chips or buttons that breaks onto a second line keeps both lines'
  edges: the items share each line, or the lone one takes its whole
  line. `check-views` (lone) finds a SwiftUI `VStack` of an `HStack` of
  chips beside one chip left at its natural width; `check-ui` (lone)
  finds, on a board, a line of chips under two thirds of the width
  beside one that spans it. Stretch the chip:
  `.frame(maxWidth: .infinity)` before its background. After this
  update, such a layout fails until it is stretched or marked
  `practices-allow lone: <reason>` (`data-allow="lone: <reason>"` on a
  board); `check-views --write-baseline` holds today's.

## 1.30.2 (2026-12-05)

### New

- **A UI test run starts from a removed app** (`mobile/devices.md`). A
  test's first launch after a simulator boot can land on an instance iOS
  started itself, without the test's arguments, when an earlier run left
  a Live Activity or a background refresh behind. Boot the simulator,
  `xcrun simctl uninstall` the app, then run the tests.

- **A ratchet for `check-views`** (`common/gates.md`, "A ratchet for a
  rule you can't meet yet"). An app adopting the kit no longer has every
  view finding block its first commit. `check-views --write-baseline`
  holds today's findings per file and rule in `.practices/views-baseline`;
  a count may only fall, every run says what it holds, and `--held` lists
  it. A line for a file that was deleted or renamed asks to be removed,
  in `check-scale`'s baseline too.

### Changed

- **The Dynamic Island is measured against the shape iOS clips it to**
  (`mobile/devices.md`). iOS clips an expanded island's content 12 pt
  inside the island, with concentric corners (36 pt on an iPhone 18 Pro,
  iOS 27.2). An island whose elements all ended above 163 pt still lost
  a lock's shackle and two characters at its corners. `check-ui-tests` now
  wants a test that checks each element's corners against that shape
  (`insetBy(dx: 12, dy: 12)` and a corner radius), and `check-ui` checks a
  board's `data-island="expanded"` the same way. A 30 pt horizontal
  margin fixes the default 18: `.contentMargins(.horizontal, 30, for: .expanded)`.
- **`check-scale`'s ratchet counts per file and rule**, as `check-ui`'s
  does. It counted per file, so a file's concentric findings were held
  silently under its scale count, and a new one could hide behind a
  fixed one. Every run that holds findings says how many, per rule, and
  `check-scale --held` lists them with their fix. After this update, an
  old baseline is refused: run `check-scale --write-baseline` once.

### Fixed

- **`check-unused` no longer flags what iOS calls in App Intents.** A
  type that conforms to `AppIntent`, `AppShortcutsProvider`, `AppEntity`,
  `SetFocusFilterIntent` or their kin, and its `appShortcuts`,
  `displayRepresentation`, `typeDisplayRepresentation`, `perform` or
  `makeConfiguration` inside its body, were "unused": nothing in the app
  calls them.
- **The surface gate no longer reads the whole project.** Before the
  agent's turn ended, the Claude Code hook hashed every file, ignored
  ones too, instead of `SURFACE_FILES`. It stopped at a Swift package's
  `.build/debug` ("Unable to hash Core/.build/debug"), and a changed
  surface could pass unseen. It now reads `SURFACE_FILES`, files only:
  a build folder or a link to a folder is left out.
- **Staging a surface file no longer asks for the surface's tests again.**
  `check-surface` hashed its files in git's order, tracked before new, so
  a `git add` changed the stamp though no byte had changed. It sorts them
  now.
- **`check-ui-tests`' fix for unread languages no longer builds into the
  repository.** It told you to write the test result to `build/cs.xcresult`,
  with a made-up `TEST_RUNNER_ACME_LANGUAGE`. It now names the variable
  your tests read the language from, your first shipped language, and a
  folder outside the repository (`.practices/bin/scratch`).

## 1.30.1 (2026-12-04)

### New

- **A ratchet for boards and copy** (`common/gates.md`, "A ratchet for a
  rule you can't meet yet"). A board or copy file that newer rules fail,
  such as an archived proposal page, no longer has to be rewritten or
  left out of the checks. `check-ui --write-baseline` and
  `check-copy --write-baseline` hold today's findings per file and rule,
  in `.practices/ui-baseline` and `.practices/copy-baseline`. A count may
  only fall: one more fails and lists them all, one fewer asks you to
  lower it. Every run says how many findings it holds, and `--held`
  lists each one with its fix, so the debt stays in sight.

## 1.30.0 (2026-12-04)

### New

- **A change of place moves** (`ui/behaviour.md`, "A change of place
  moves, in the direction of travel"). `check-motion` now also finds a
  SwiftUI view that swaps screens with a `switch` or an `if let` on a
  page, screen, route, step or destination state that nothing animates:
  a hard cut. Animate the change where it's set, with a transition in
  the direction of travel, or use `NavigationStack` and sheets. The
  app's own names for such states go in `MOTION_PLACES`.
- **Every stack's escapes stay where they're listed** (`common/typed-code.md`,
  "An escape stays where it is listed"). `check-unsafe` read only Rust's
  `unsafe`; it now also finds Swift's force unwraps, `try!`, `as!` and
  unsafe memory (`Unsafe…Pointer`, `nonisolated(unsafe)`,
  `@unchecked Sendable`), Kotlin's `!!`, and `as unknown as`,
  `@ts-ignore`, `@ts-nocheck` and `@ts-expect-error`, outside test code.
  Each is allowed in a folder `UNSAFE_ALLOWED` names, or on a line marked
  `practices-allow unsafe: <why it can't fail>`. After this update, a
  project with escapes runs `check-unsafe --write-baseline` once: the
  ratchet holds each file's count, and a count may only fall.
- **Dead code in Rust and TypeScript too.** `check-unused` now reads a
  Rust crate's `pub` items and every TypeScript or JavaScript export,
  beside Kotlin and Swift, all together: a Rust function only Swift
  calls counts as used. An inline `#[cfg(test)]` module counts as tests,
  and a route export a framework calls by its name (`GET`,
  `generateMetadata`) is left out. A project with dead code records it
  once with `--write-baseline` and deletes it as it goes.

- **Warnings fail in every stack.** `check-warnings`, in the lint gate,
  reads each stack's own settings: the Cargo workspace denies warnings
  and every crate takes its lints, every script that runs ESLint passes
  `--max-warnings 0`, every Xcode target and Swift package builds with
  warnings as errors, and Kotlin sets `allWarningsAsErrors`. A stack can
  be left out only with its reason (`WARNINGS_OFF`), and every run says so.

- **The disk floor guards every build**, not only Rust's. `disk-guard`
  now watches the disks that Xcode's DerivedData, Gradle and
  `node_modules` fill, wherever they are (a DerivedData link to another
  disk is followed), and names their biggest folders when a disk runs
  low. A disk smaller than three times the floor gets a third of itself
  as its floor, so a small laptop isn't stopped after every command.

- **CI for any language**, not only Rust. `practices-ci.yml` runs the
  kit's gate on one Linux runner for a TypeScript app, a website or an
  iPhone app: the pushed commits' messages, the lint gate and the
  coverage floors held against the base, so `git commit --no-verify`
  no longer skips them. With a `package.json`, Node and `npm ci` come
  first.

- **Coverage floors for JavaScript, TypeScript and Swift**, not only
  Rust. `.practices/coverage-floors` takes any folder; `check-coverage`
  measures it with the tool its files call for: the project's Jest or
  Vitest run (or `COVERAGE_JS`), or the `.xcresult` of a Swift test run
  (`--xcresult`). With a floor on JavaScript or TypeScript, pre-commit
  runs the tests measured instead of a plain `npm test`, so they run once.

- **Every language's files have a size limit**, not only Rust's and
  JavaScript's beside a `package.json`. `check-size` now reads Swift,
  Kotlin, Java, Go, Python and Dart, and a site's plain JavaScript, with
  each language's test files at the test limit; minified files and code
  `.gitattributes` marks vendored or generated are left out. After this
  update, a file over 700 lines fails: split it, or list it in
  `.practices/size-allowlist` with its count, which only falls.

- **The boards keep the scale too** (`ui/design-before-build.md`, "Every
  spacing and radius is a step of the one scale"). `check-ui` (scale)
  measures every margin, padding, gap and corner radius a board computes,
  at every width, against the steps in `DESIGN.md`'s front matter. It
  catches what source can't show: an em, a percentage, a browser or
  framework default. After this update, a project with a scale in
  `DESIGN.md` gets findings on boards that use other values; fix them,
  mark them `data-allow="scale: <the reason>"`, or set `SCALE_OFF`.
- **One object is drawn one way on every board** (`ui/visual-craft.md`,
  "One object, one drawing"). Mark each appearance of an object with
  `data-object="<its name>"`; `check-ui` (object) compares them all, on
  one board and across boards: the same line weight in screen pixels,
  the same proportions, and corners scaled with its size. The drawing
  most appearances share is the object's; mark one meant to differ
  `data-allow="object: <the reason>"`.
- **Rounded corners are concentric on the boards too** (`ui/visual-craft.md`,
  "A rounded shape inside another is concentric"). `check-ui`
  (concentric) measures every rounded box at every width: its radius is
  the inner shape's plus the space between them, around text at most the
  padding, and the padding is the same on both axes where the curve
  reaches the content. After this update, boards with a big corner over
  a small padding, or chips padded 4 by 6, get findings; fix them or mark
  them `data-allow="concentric: <the reason>"`.
- **Edges that almost line up, line up** (`ui/visual-craft.md`, a new
  rule). `check-ui` (near) finds text and pictures that start 1 to 4 px
  from where the rest of their column starts, on neighbouring rows of
  one container: an icon with its border drawn outside it pushes its
  row's name 2 px right. Line them up, or mark one meant to stand apart
  `data-allow="near: <the reason>"`.

### Changed

- **Thirty-four rules hold on every platform, so every stack gets them.** Rules
  first learned on a phone, in Rust or in TypeScript now live in
  `common/` and `ui/`, written for any platform, with each platform's how
  beside them. A website, a desktop app or a Rust project now loads them
  too. After this update `.practices/rules.md` changes in every project:
  the lines move to new sections, and where two rules said the same they
  became one (seven merged into others). Most projects' lists still grow,
  as they now load the moved rules: a Rust project's from 248 to 270 lines. Where each went:
  - `ui/behaviour.md`, new: no layout jumps; text takes its container's
    width; a control fades as one piece; the largest text size and
    reduced motion; every screen fits the smallest window at the largest
    text size; an accessibility audit runs on every screen; every screen
    state is audited before it's built; every shipped language is
    audited for cut-off text; a live switch draws what a fresh start
    draws; a tap outside a field ends typing; a cold-start tap is
    queued; the first screen never waits on the network.
  - `ui/consent.md`: explain before the permission prompt, and ask once.
  - `common/testing.md`: the service's test environment; a feature is
    done once it is walked in the real app; UI tests pin the app's
    language; no real network in tests; a timeout is not a fix for
    slowness; platform code behind an interface, with a test double
    (Rust's `sys/` modules and TypeScript's interfaces, one rule).
  - `common/crash-reports.md`: a crash report from the field becomes a
    test. Mobile's copy of expected refusals is folded into the common
    rule.
  - `common/ci-caching.md`: toolchains come from the project's own files;
    a build made as a check publishes nothing.
  - `common/releases.md`: build numbers come from the CI run; the
    artefact is checked before the store or registry sees it.
  - `common/changelog.md`: store notes come from the changelog, with
    each store's limit checked after folding, in "The changelog is the
    release notes and What's new".
  - `common/simple-code.md`: errors are written for people (Rust's
    sentences and TypeScript's typed codes, one rule); magic numbers
    have names; files stay under the size limit (Rust's and
    TypeScript's size limits, one rule).
  - `common/gates.md`: TypeScript's counted reason for a disabled lint
    rule is part of "A rule is an error, or it's off with a reason".

  The checks' messages name the new places: `check-ui-tests`,
  `check-views` (tap), `check-cutoff` and `check-shots` now point at
  `ui/behaviour.md` and `common/testing.md`.

### Fixed

- **The gate runs in every project, not only Rust and JavaScript ones.**
  The pre-commit hook now runs the lint gate when Swift, Kotlin, Java, Go,
  Python or Dart code, or a site's JavaScript without a package.json, is
  committed, and the Claude Code hook after `xcodebuild`, `swift build` or
  `swift test`, Gradle, `go test` and pytest. Before, those projects ran
  file sizes and warnings as errors only by hand (unused code already ran
  on Swift and Kotlin commits); the new `practices-ci.yml` runs them in CI. After this
  update their commits run the gate (about 10 to 13 seconds on an iPhone
  app), and may find what CI hasn't run yet.
- **The hooks no longer fail at random under pipefail's race, which
  shellcheck 0.12.0 now flags**:
  `claude-hook`, the pre-commit hook, `lib.sh`, `check-size` and
  `check-ui-tests` read a value into `grep -q` with a here-string, not a
  pipe. Under `pipefail`, `grep -q` leaving at its first match could break
  the pipe and fail a check that should pass; shellcheck 0.12.0 flags it.
- **`check-warnings` points a Rust project at the right template**:
  `.practices/docs/rust/templates/Cargo-lints.toml`. Its fix named a
  `.practices/templates/` folder no project has.
- **The guides and skills say what the kit does today.** They still said
  other languages had no checks, coverage floors were Rust's only, there
  was no CI for TypeScript or websites, and disk-guard watched only cargo's
  builds. The settings template now lists every setting, with
  `COVERAGE_JS`, `COVERAGE_XCRESULT`, `WARNINGS_OFF`, `SIZE_EXCLUDE`,
  `NPM_CHECKS`, `NPM_TEST` and `CHECK_FILES` added.

## 1.29.0 (2026-12-02)

### New

- **Every spacing and radius is a step of the one scale**
  (`ui/design-before-build.md`, the rule "A value the scale doesn't have
  is a question for the owner", reworded). `check-scale` reads Swift and
  CSS against the `spacing:` and `rounded:` steps in `DESIGN.md`'s front
  matter. After this update, a project whose Swift or CSS writes a
  spacing or a radius as a number fails until it declares its scale; run
  `check-scale --write-baseline` to hold today's values in a ratchet that
  only falls.
- **A rounded shape inside another is concentric** (`ui/visual-craft.md`):
  outer radius = inner radius + padding, and a card's padding the same on
  all sides. `check-scale` (concentric) follows a SwiftUI view's paddings
  to its rounded background.
- **No background leaks at a ring's edge** (`ui/visual-craft.md`): a ring
  that cuts an object out of its ground is drawn under it, never stroked
  over it. `check-views` (ring) finds the stroke.
- **Every scrolling screen ends the same distance above the tab bar**
  (`ui/visual-craft.md`): one shared margin, never a number per screen.
  `check-views` (end) finds a scroll whose end space is written as a
  number.
- **A column of numbers is one column** (`ui/visual-craft.md`): one
  trailing edge and one digit size, and every number's unit named.
  Checked by review at the screenshot gate.

## 1.28.0 (2026-12-02)

### New

- **Every shipped language is audited for cut-off text**
  (`mobile/app-review.md`). `check-cutoff RESULT LANGUAGE` reads the
  pictures of a UI test run with macOS's text recognition, and fails on a
  line cut short with "…" that the app's own strings don't end in. After
  this update, an app whose String Catalogs ship more than one language
  fails `check-ui-tests` until an audited test reads its language from
  the environment and a script runs `check-cutoff` after each language's
  run.

### Fixed

- The kit's own CI passes again: since 1.26.0 its older shellcheck named
  an excused finding in `claude-hook` SC2317 instead of SC2329.

## 1.27.0 (2026-12-02)

### New

- **A flow's steps keep their places** (`ui/visual-craft.md`). `check-ui`
  (flow) compares the boards of one flow: the picture, "Step 2 of 5" and
  the heading start at the same place on each.
- **"z" or "ze", "s" or "se" before a number** (Czech, `check-copy`
  z-s-number): the number is read aloud, so "z 5" and "ze 45".

### Fixed

- `check-asked` no longer reads the "?" of a link's address as a question.

## 1.26.0 (2026-12-02)

### New

- **Every step has a way back** (`ui/visual-craft.md`, "A way back is a
  button you can see"). `check-ui` (step) finds a board that says "Step 2
  of 5" and has no button or link named as a way back.
- **A tap outside a field ends typing** (`mobile/lifecycle.md`).
  `check-views` (tap) finds a SwiftUI text field that a tap beside it
  doesn't leave.
- **What the system draws is tried where the system draws it**
  (`mobile/devices.md`). `check-ui` (island) measures a board of the
  held-open Dynamic Island, `check-ui-tests` asks for the test that holds
  it open, and `check-surface` for that test to have passed on these very
  sources. After this update an app with a Live Activity sets
  `SURFACE_FILES` and `SURFACE_TESTS`, and runs `check-surface --run`.

## 1.25.1 (2026-12-01)

### Fixed

- **A check that reads a data file passes after its benchmark.** `bench`
  counted the file as the check's code and `check-cost` didn't, so the row
  was out of date from the start.

## 1.25.0 (2026-12-01)

### New

- **What nobody calls is deleted** (`common/simple-code.md`).
  `check-unused` finds each function, property and type that Kotlin and
  Swift declare and no main code names, reading the two together: no IDE
  sees Swift's calls to a Kotlin core. A name only the tests use is found
  too. After this update a project with Kotlin or Swift runs
  `check-unused --write-baseline` once, or fixes what it lists.

## 1.24.5 (2026-12-01)

### Fixed

- **`check-contracts --write-baseline` holds each of several alike guards.**
  It wrote one row for the same line twice in one function, while the check
  counts each, so the check failed right after it (31 such findings in one
  project of 968 known guards). No baseline needs a change.

## 1.24.4 (2026-12-01)

### New

- **A row is as tall as what it holds** (`ui/visual-craft.md`). Spare
  height goes into no row, card or gap, and a demo's stand-in stretches
  the way the real view does. `check-bands` measures the pictures an
  app's UI tests keep for empty bands, and `check-views` (stretch) finds
  a Screen Time app name whose height nothing fixes. An app whose UI
  tests run the accessibility audit fails `check-ui-tests` after this
  update, until a script runs `check-bands`.

## 1.24.3 (2026-12-01)

### New

- **`UI_ROOT`**: the folder a site is served from. A page that links from
  the root (`/app/app.css`) is measured as it is served, by a server on
  this machine only.
- **`UI_SUPPLIED`**: the files a design tool supplies to its boards, by
  name. They aren't missing, and the run says on how many boards they
  were left out.

### Fixed

- `check-ui` and `check-page` fail a page whose stylesheet, script or font
  doesn't load, and report nothing else about it. They measured it
  unstyled, and the findings looked real
  ([issue 1](https://github.com/dorhawk-software/practices/issues/1)).
  A board that links a file only its design tool has now needs
  `UI_SUPPLIED`.

## 1.24.2 (2026-11-30)

### New

- **A check is benchmarked before it ships** (`common/gates.md`). `bench`
  measures a check's time and, behind a meter, each model call, turn and
  token. `check-cost` refuses a changed check with no benchmark, a ceiling
  passed, and a model call that names no model, loads MCP servers, prints
  no JSON or has no time limit. It runs in pre-commit and lint. A
  project's own checks are the ones in `CHECK_FILES`.

- **check-contracts asks 20 times at most in one run** (`CONTRACTS_CALLS`).
  Over it, nothing is asked, and it says how many calls and about how many
  tokens the run would take. A commit of many changed files may be refused
  after this update: commit fewer at once, or allow the number it names.
  `lint` never asks the model, by hand either. Kept verdicts stay valid.

### Fixed

- **1.24.1's numbers.** It said each turn carried 201,344 tokens. That was
  a call of one turn. Measured on one file with `bench`, a call took
  644,632 tokens with the MCP servers, and 130,016 without.

## 1.24.1 (2026-11-30)

### Fixed

- **check-contracts asks without the machine's MCP servers.** Each turn of
  a call carried every MCP tool: 201,344 tokens of context on one machine,
  16,019 without them. Kept verdicts stay valid.

## 1.24.0 (2026-11-30)

### New

- **Typed code** (`common/typed-code.md`). A type says what it holds: no
  map for a structure, no string for a closed set, no bare number for a
  time or an ID, no pair or packed string for a record. `check-types`
  finds them in Kotlin, Java, Swift, JavaScript, TypeScript and Rust, in
  lint, pre-commit and the Claude hook. A project with findings runs
  `check-types --write-baseline` once after this update, and lists the
  files that read an outside format in `.practices/types-boundary`.
  Such a file may hold raw values, nothing more. No exclude hides code from
  it: vendored code is named in `.gitattributes`. Its baseline grows only
  with a kit update, and its last line counts what was left out.

- **An exemption is a line, never a file** (`common/gates.md`). An exemption
  names what it allows, and the rest of the file is still checked.
  check-simple, check-english and check-site now end with the files an
  exclude left out, by folder.

- **check-contracts asks Sonnet, and in pre-commit.** The kit named no
  model, so it asked the CLI's own default. `CONTRACTS_MODEL` is `sonnet`
  now and `CONTRACTS_TIMEOUT` 900. claude-hook runs its first layer only;
  the model is asked before a commit and by hand. A project's own settings
  stay. A changed model asks each file once again.

- **check-simple leaves a one-value type alone**: a parameter whose type
  holds one value isn't asked to become that value.

- **What a check writes** (`common/scratch.md`). `scratch` gives a run its
  folder on the machine's scratch disk (`~/.config/practices/scratch`) and
  sweeps ended runs. check-ui's Chrome downloads nothing and keeps its
  profile there: 33 MB a start instead of 132. `check-scratch` holds a
  project's own scripts to it.

## 1.23.1 (2026-11-30)

### Fixed

- **A block's pieces round only its outer corners** (`ui/visual-craft.md`).
  `check-ui` (corner) finds a surface rounded where it meets a square one
  with the same span, under 4 px away: a notch in the block's side. A
  board drew a fold with its own radius under a square row, and every
  check passed. A board with such a notch fails after this update: square
  the shared edge, or mark it `data-allow="corner: …"` with a reason.

## 1.23.0 (2026-11-29)

### New

- **Working in someone else's project** (`common/outside-projects.md`).
  The identity is the maintainer's. Faults come first, then two drawn
  options. The account, the commit email and the fork's owner are agreed
  before the push, and the kit stays out of their repository.
- **Icons come from the drawn family.** `check-ui` (family) finds an icon
  font's glyph and a drawing that names its stock set. On a board that
  declares its family (`data-family`), it finds a glyph from anywhere
  else. A board that uses an icon font fails after this update.
- **Adoption says what is off** (`common/gates.md`). `bin/install` ends
  with each gate that isn't wired and how to turn it on.
- **Keeping an identity is a list** (`ui/identity-pass.md`): each item
  kept, redrawn or replaced, and an unnamed one is a question.
- **Quieter is never less readable at a glance**, and **the longest value
  the code accepts** (`ui/visual-craft.md`).
- **A review's brief holds the owner's goals, not the author's choices**
  (`ui/design-before-build.md`).

### Fixed

- **A git-ignored board is measured.** `check-ui` and `check-page` called
  an ignored design folder "nothing to measure", and passed. A folder is
  left out with an exclude in `UI_BOARDS` or `UI_PAGES`.
- **An icon class that draws nothing is no icon.** `check-ui` (icon) took
  `<i class="icon-plus">` without its font for one.

## 1.22.0 (2026-11-29)

### New

- **The app loads it by itself** (`common/it-just-works.md`). No button
  asks the person to load what the screen is for. `check-ui` (load) finds
  one on a design board, `check-views` (load) in Swift, by its words (each
  language's `loadButtons`) or as the only caller of a `load…()`. Both run
  in claude-hook, Stop and pre-commit.

### Better

- **`check-contracts` finds what it missed**. Each line that could hold a
  guard gets its own verdict, with the project's specification in view
  (`CONTRACTS_SPECS`). Sonnet went from 20 of 47 guards Opus found to 44,
  and 29 of 32 on files the prompt wasn't written against.
- **`check-contracts` judges only the functions that changed** when the
  hooks name files, so a small change in a big file asks little.
- **The contracts baseline holds each guard by its line**. A model's miss
  no longer lowers it. `--write-baseline` writes the new form; a baseline
  with counts per file still works.

## 1.21.0 (2026-11-29)

### New

- **A product's website states its facts** (`common/product-site.md`).
  The new `check-site` reads each page with JSON-LD: a price or a system
  version it claims must be in the text the page serves, not drawn by a
  script. It also compares the prices with the `llms.txt` beside the
  page. And it finds a `robots.txt` that shuts out a search or answer
  crawler. It runs in lint, pre-commit and claude-hook. A project with
  no such files isn't touched; a site that draws its prices with a
  script fails its gate after this update.
- **A way back is a button you can see** (`ui/visual-craft.md`). A
  gesture, such as a swipe from the edge, is never the only way back or
  out of a screen. `check-views` finds in Swift files a swipe from the
  screen's edge that calls what no `Button` in the project calls.
  It runs in lint, claude-hook, Stop and pre-commit.

## 1.20.0 (2026-11-28)

### New

- **Simple code: KISS first, SOLID so it never turns to spaghetti**
  (`common/simple-code.md`), in main code and tests alike. The new
  `check-simple` holds each function under its ceilings: complexity 10,
  nesting 3, 60 lines of code and 4 parameters. It finds a body wrapped
  in one `if` where an early return belongs. It also finds a parameter
  taken whole and read for one member only: the function takes that
  value instead. It reads Java, Kotlin, Swift, JavaScript, TypeScript,
  Rust, Go and Python.
- **Trust the contract.** The new `check-contracts` fails on a guard
  against what the called code already rules out. First, it checks each
  language's own rule against a condition its types settle is on as an
  error: ESLint's `no-unnecessary-condition`, Kotlin's and Swift's
  warnings as errors, Java's Error Prone with NullAway. Then it gives
  the claude CLI each file with the contracts its calls lead to: the
  OpenAPI schemas and operations it names, and the docs and bodies of
  the functions it calls. The model names each guard a quoted contract
  rules out. Verdicts are cached by content, and the check fails closed.
- Both run in pre-commit and claude-hook; `check-contracts` asks the
  model only before the turn ends, never after each edit. Expect a
  project with long functions or a language rule off to fail its gate
  after this update. Record today's code with
  `check-simple --write-baseline` and `check-contracts --write-baseline`,
  and turn the language rules on.

## 1.19.0 (2026-11-28)

### New

- **Code is in English, even when the product isn't**
  (`common/english-code.md`). Identifiers, files and folders, events,
  screens, design boards, stories, assets, keys and test names are
  English; the translations and the copy stay in the product's language.
  The new `check-english` fails on a name or a path with a letter outside
  ASCII. With a word list of the product's language in
  `.practices/foreign-words`, it also fails on a listed word in a name, a
  path or a key-shaped string (`NocJemne.dc.html`, `akce.title`,
  `zacatekNarozeni`). A string with spaces, or one equal to a
  translation's value, is copy. It runs in lint, claude-hook and
  pre-commit. To turn on the word list, copy the Czech starter,
  `.practices/docs/templates/foreign-words.cs.example`. A project with
  names to rename runs `check-english --write-baseline` once and lowers
  the baseline as it renames. Expect a project with names in another
  language to fail its gate after this update until it does one or the
  other.

## 1.18.0 (2026-11-27)

### Changed

- **Committing straight to the shared branch: the full run gates the push,
  not each commit** (common/gates.md, "A subset iterates; only the full
  run gates"). Each commit lands after the subset it touches passes; the
  full set runs once before `git push`. Scops ran a 10-minute full set on
  every screen's commit.

## 1.17.1 (2026-11-27)

### Fixed

- **"Feedback is asked in a questionnaire" is a gate now.** 1.17.0 shipped
  it as an instruction only, which nothing checked. The new `check-asked`
  runs from `claude-hook` when the agent's turn ends: it reads the
  session's transcript, and a last message that asks in prose (a
  "Decisions for you" heading, a closing question, two or more questions,
  "say if", "let me know which"), in a turn that never opened the question
  dialog, sends the agent back to ask there. Quoted speech, code and block
  quotes aren't read; blocked twice on the same message, the agent may
  stop, and the person is told. Nothing to set up: the Stop hook is
  already in `.claude/settings.json`. Expect an agent to be sent back once
  when it ends a turn on "Want me to…?".

## 1.17.0 (2026-11-27)

### New

- **Feedback is asked in a questionnaire** (`common/agent-working-rules.md`).
  When the agent needs an answer, it asks in its question dialog, never in
  the prose of a report: options, the recommended one first. It chooses
  one questionnaire of several steps for independent questions, or one
  question after another when an answer changes the next. Review only:
  no script sees the dialog.

## 1.16.1 (2026-11-25)

### Fixed

- `check-ui` takes `data-allow="reviewed: …"`, check-page's mark for a
  page with no mock, as a rule. 1.16.0 refused it on a proposal page,
  which both checks read.

## 1.16.0 (2026-11-25)

### New

- **A joined line breaks between its parts** (`ui/visual-craft.md`).
  "this week · 18 in all" keeps to one line where it fits, and gives each
  part a line of its own, without the dot, where it doesn't; a dot inside
  a sentence is tied with no-break spaces. The new `check-views` (join) reads
  Swift for a `Text` that joins parts with " · " or " | " and may wrap (no
  `.lineLimit(1)`), in lint, claude-hook and pre-commit; `check-ui`
  (join) measures the same on design boards. A quoted dot is marked
  `practices-allow join: <reason>` or `data-allow="join: …"`. Expect
  findings in apps whose captions join parts with a dot.
- **Alike buttons stacked become one block** (`ui/visual-craft.md`). Two
  buttons that look alike, one under the other with nothing between,
  read as one button twice. Both answers to one question become one
  block, a hairline between; otherwise a word ("or") or a different look
  sets them apart. `check-views` (stack) reads Swift for two `Button`s in
  the same style one straight after the other; `check-ui` (stack)
  measures boards.
- **A time turns on a wheel; a menu holds a handful** (`ui/pickers.md`).
  A time is picked on the platform's time picker, a list built from data
  on a wheel or a list screen. `check-views` (menu) finds a `Menu`, or a
  `Picker` that isn't a wheel, built from a `ForEach`; `check-ui` (menu)
  finds a menu of more than 12 choices on a board.
- **A box has no stripe down one side** (`ui/visual-craft.md`). A thick
  stripe down one edge is a generic callout's accent; the product says it
  with its own sign (its chip or badge, an icon) or the box's whole tone.
  `check-views` (stripe) finds an overlay along one edge 2 to 6 pt thick;
  `check-ui` (stripe) finds a box with its own ground and a thick border
  on one side only, or an inset shadow that draws one.
- **Every mock is critiqued before it's shown, and again after it
  changes** (`ui/design-before-build.md`). `check-page` (reviewed) wants
  every screen mock marked `data-mock="<name>"` with
  `data-reviewed="<reviewer> <YYYY-MM-DD> <hash>"`; the finding gives the
  hash, and a mock edited since its review is flagged. A page with no
  mock says why: `<body data-allow="reviewed: <the reason>">`. Expect a
  finding on every proposal and review page until its mocks are
  critiqued and marked.
- `check-views` reads SwiftUI for these three rules, in lint, claude-hook
  and pre-commit.

## 1.15.1 (2026-11-25)

### Underneath

- **1.15.0, released from a green main.** CI on 1.15.0's release commit
  failed on macOS: headless Chrome gave no answer to `Runtime.enable` in
  60 s, before any board was drawn. check-ui and check-page now enable
  Chrome's domains inside the page's three tries, each in a fresh page,
  and say so on stderr (`common/testing.md`, "A stuck renderer is asked
  once more"). Projects get exactly 1.15.0's rules and checks.

## 1.15.0 (2026-11-25)

### New

- **Every screen state is audited before it's built**
  (`mobile/app-review.md`). `check-ui-tests` reads the app's Swift for
  launch switches (`arguments.contains("-AcmeTour")`, or the app's own
  `UITEST_STATES`) and fails on one that no UI test running the
  accessibility audit passes. A switch that draws no screen says
  `practices-allow audit: <reason>`; states from before the rule go in
  `.practices/unaudited-states`, a ratchet. Write the test first: the
  gate fails as soon as the app reads a new switch.
- **An audit exception names its element** (`mobile/app-review.md`).
  `check-ui-tests` fails on an audit closure that returns true on the
  audit type alone, which turns that check off for the whole app.

### Changed

- **The audit keeps a picture of each screen** (`mobile/app-review.md`).
  `check-ui-tests` fails on a file that runs the accessibility audit
  without `XCTAttachment(screenshot:)`: the audit doesn't measure
  spacing, so the iPhone SE run at xxLarge leaves pictures to look at.

## 1.14.0 (2026-11-25)

### New

- **A selection switches at once** (`ui/visual-craft.md`). A new
  `check-motion` reads Swift and fails on a selection set inside
  `withAnimation`, or followed by `.animation(_:value:)`: the old and the
  new choice cross-fade, which reads as a flicker. A highlight that
  slides on purpose is marked `practices-allow motion: <reason>`. It runs
  in lint, claude-hook and pre-commit; `MOTION_SELECTION` adds the app's
  own names.
- **A placeholder ends** (`ui/feedback.md`): a deadline of a few
  seconds, one retry, then words and a Try again button. Review for now.
- **A placeholder is drawn on the page's own edges** (`ui/feedback.md`).
  `check-shots --only-top PX PAGE PLACEHOLDER` compares the two shots in
  the band above PX, status bar included.
- **The first screen never waits on the network**
  (`mobile/lifecycle.md`).

### Changed

- **check-ui-tests asks for a UI test that launches the app offline**
  (`mobile/lifecycle.md`): a launch argument ending in `Offline`, or the
  app's own named in `UITEST_OFFLINE`. A project with UI tests and none
  offline now fails until it adds one.

## 1.13.0 (2026-11-25)

### Changed

- **A build is checked before the agent uploads it, not after**
  (`mobile/app-review.md`). claude-hook now also runs before a Bash
  command (PreToolUse): `xcodebuild -exportArchive` whose export options
  say `upload`, `xcrun altool --upload-app` or `--upload-package`, and
  `iTMSTransporter -m upload` are refused while `check-ios-artefact`
  fails on the build, or when the command names none. Until now the
  check ran after `-exportArchive`, when the build was already in App
  Store Connect. `bin/install` updates settings still as the kit made
  them; otherwise add the `PreToolUse` entry from
  `templates/claude-settings.json`, which `check-hooks` (pre-commit) now
  asks for.
- **The App Review rules quote Apple's messages in full**: the guideline
  of each rejection (2.5.1, 5.1.1(iv), 4), where the message names the
  review device and the reviewer's screenshot, and Apple's next step
  after a refused permission: say so where the feature is, with a button
  to Settings, and never ask twice.

## 1.12.1 (2026-11-23)

### Underneath

- **1.12.0, released from a green main.** CI on 1.12.0's release commit
  hung on macOS and was cancelled after 15 minutes with no log; the same
  rules and checks had passed one commit earlier. The kit's own tests now
  print each section's start and stop a section that runs over 4
  minutes, naming it. Projects get exactly 1.12.0's rules and checks.

## 1.12.0 (2026-11-23)

### New

- **Proposal pages pass a checklist before review**
  (`ui/design-before-build.md`): each question beside its own images,
  before/after pairs within one phone screen, every option drawn at its
  best, every sentence true on its screen, each language's rules. One
  project's pages went through three review rounds that found what the
  list now catches first.
- **`check-page`** reads each proposal page (`UI_PAGES`:
  `design/proposals/` and `design/changes/`) at 375 and 390 px, as the
  owner reads it on a phone: sideways scroll, a one-letter word at a
  line's end where its language ties it (an option's "C" too), images
  past the screen or drawn wider than their pixels at 2x, the doctype,
  the charset and the language. It runs after edits, on Stop and before
  each commit. Pages read on a desktop set `PAGE_WIDTHS` or `UI_PAGES`
  in `.practices/config`.
- **A subset iterates; only the full run gates** (`common/gates.md`): a
  slow gate may run a few screens by name while you work, and says it
  was partial; the hooks run the full set. A shared view changed for one
  screen moved another, and only the full run saw it.
- **Cache by content, never by time** (`common/gates.md`): a render or a
  shot is reused only under a hash of everything it is made of, the app
  as built included. A screenshot match with the app unchanged fell from
  8.8 min to 35 s and boots no simulator. The commit proves the cache
  three ways before it is trusted.
- **A slow gate prints each phase's time** (`common/gates.md`), so a
  claim about its speed is measured.
- **A screenshot gate launches the app once** (`ui/design-before-build.md`):
  later screens are switched in place under a debug-only flag, each shot
  waits for the app's ready mark, and a guard compares a switched screen
  with a launched one, within 2 levels of dither. A shot fell from 7.47 s
  to 1.26 s.
- **A stuck renderer is asked once more; a failed comparison never is**
  (`common/testing.md`): a capture that never answers is rendered again,
  said, and a second miss fails naming the input.
- **Simulators run one at a time until the machine is measured** and
  **Don't edit a script while it runs** (`common/agent-working-rules.md`):
  three simulators at once drove a 64 GB laptop to a load average of 387
  and 103 °C; a script edited mid-run died after minutes of work.

## 1.11.0 (2026-11-22)

### New

- **The type is chosen for the product, never a tool's default**
  (`ui/identity-pass.md`): three or four faces and the current one made
  lighter, on the same screens with only the type changed, shown blind to
  real people, each with its cost. A rounded heavy face read as
  "AI-made"; the owner chose after a blind page.
- **Roles by meaning** (`ui/identity-pass.md`): the voice face takes what
  the product says, the interface face what you tap or scan and every time
  and number, in tabular figures; never by size. check-ui's new `tabular`
  rule measures each time's figures in its own font.
- **A face change keeps the ink** (`ui/identity-pass.md`): small text
  within 5 % of the agreed face's ink, measured.
- **Every face draws the product's own language** (`ui/identity-pass.md`):
  check-ui's new `fallback` rule asks Chrome which fonts it really drew
  each text in, and finds letters a face lacks drawn by a system font.
  Projects that let the system draw a sign on purpose (an arrow) mark it
  `data-allow="fallback: <reason>"`.

### Better

- **Czech copy ties one-letter words to the next** (`common/voice.md`):
  check-copy's new `one-letter-end` rule asks for a no-break space after
  k, s, v, z, o, u, a and i, so no line ends on one ("…často s /
  plačícím"). Existing Czech copy will have many findings: tie them
  where the copy is written (a generator or the strings catalog), not
  one by one.

### Fixed

- **Commits from a linked worktree** (`git worktree add`) were refused: in a hook git sets GIT_DIR, the kit took its own bin folder for the project's root, and check-private looked for the git-ignored terms in the worktree, which never has them. The hooks now check the tree being committed, with the main worktree's terms.

## 1.10.0 (2026-11-21)

### New

- **The owner answers one question at a time** (`ui/design-before-build.md`):
  open questions go in the agent's dialog, a few per round, each step
  with the page's link, the board's name and the recommendation first.
  The page with the boards is for looking.
- **Cross each new event with each state before asking**
  (`ui/design-before-build.md`): every pair the spec leaves undefined is a
  question in the same round, not the next one. One audit's 22 answers
  led to 8, 4 and then 3 more questions.
- **Every control records an event or only navigates**
  (`ui/design-before-build.md`): a choice that changes what happens next
  and records nothing is forgotten on restart and never synced.
- **Long gates run in the main session** and **Only the lock's own script
  waits for the lock** (`common/agent-working-rules.md`): a sub-agent
  waiting on a simulator suite is stopped as stalled, an orphan agent
  holds the shared lock, and a hand-written wait loop never takes over a
  stale lock.

### Better

- **Pixel by pixel** measures text line by line, and tuned type takes
  each line's tracking from that line's browser width: a per-style
  average left one line 1.3 pt short, and a paragraph's box hid another.
- **Review a proposal in its place** reads every option against the
  spec's text; an option that contradicts the spec says how the spec
  changes.
- **A rule a machine can check runs where the agent can't skip it**: a
  slow gate on Stop skips while its lock is held, and when nothing it
  checks changed since its last clean run.

## 1.9.2 (2026-11-19)

### Changed

- **A companion may say an inclusive "we"** (`common/voice.md`). When
  the product is a companion and "we" means it and the person together,
  the line stays, marked `practices-allow voice: inclusive we, <who>
  together`. The app, the company or a server still never says "we", and
  a promise about data still names who acts. `check-voice` flagged
  "Pojďme na to" (let's do this), a sleep-training owl's word to a tired
  parent; naming one actor would remove what the line is for.

## 1.9.1 (2026-11-18)

### Fixed

- **`check-voice` reads an Xcode app's English.** In a string catalog the
  English copy is each entry's key, and keys were never read: an app's
  "Contact us" and "kept our phones down" passed. A key is now its
  `sourceLanguage` copy when the entry has no localization of that
  language; a stale entry is skipped. A real quote is marked in the
  entry's comment (`practices-allow voice: <reason>`), where Xcode keeps
  it.
- **Czech "nevezme" and "přijme" are he, not we.** The third person of
  vzít and of the -jmout verbs ends in -me too; "žádný z nich ti už nikdo
  nevezme" was a finding.

## 1.9.0 (2026-11-18)

### New

- **Rounded corners don't clip** (`rust/gpui.md`): GPUI clips children
  to a rectangle, so a child that fills a rounded element's corner rounds
  that corner itself, with the parent's radius minus its border.
  `check-gpui-clip`, in the lint gate of a GPUI app, finds an element
  that rounds its corners and clips its children; a clip kept on purpose
  says why with `// practices-allow clip: <reason>`. A GPUI app's
  Settings pane showed a sidebar's square corners past its picture's
  rounded ones, and the HTML board, whose CSS clips round, looked right.
- **App Review** (`mobile/app-review.md`): three rejections of an iPhone
  app in a week, each now a rule with a check. Every rejection becomes a
  rule and a check before the build goes back to review.
- **`check-permission-words`: "Continue", never "Allow", before a
  permission prompt.** It reads the copy and the code, in English,
  Czech, Spanish and Vietnamese. App Review refused an "ALLOW SCREEN
  TIME ACCESS" button (Guideline 5.1.1(iv)). A string catalog's stale
  entries are skipped; the rest count, used or not.
- **`check-xcode`: each Xcode target that ships is built for the
  declared devices, with the entitlements its frameworks need.** It
  reads `project.pbxproj`, so it runs on Linux too. A widget that linked
  ManagedSettings without Family Controls was stopped by App Review's
  automated check; an earlier build shipped for iPad because XcodeGen
  set "1,2" on each target. Set `DEVICE_FAMILY` when the project level
  doesn't say it.
- **`check-ios-artefact`: the archive as App Store Connect sees it.**
  Each bundle's `UIDeviceFamily`, and each binary's linked frameworks
  against its signed entitlements (`otool -L`, `codesign`, macOS).
  claude-hook runs it after the agent's `xcodebuild archive` or
  `-exportArchive`. Run on the app's archives, it finds both faults in
  the builds App Review saw and none in the fixed one.
- **`check-ui-tests`: UI tests that run where the reviewer looks.** A
  file that launches the app pins its language (`UITEST_LANGUAGE`), the
  accessibility audit runs, and a test run uses an iPhone SE simulator
  at a large text size. An iPhone app on an iPad gets a 375 × 667 window;
  the onboarding's Continue fell off it.

### Changed

- **The button before a permission prompt says "Continue"**
  (`mobile/lifecycle.md`). The rule had asked for a button that names
  the action ("Turn on reminders"); App Review refuses that.
- **A native iOS project gets the mobile rules.** `bin/install` digests
  `mobile/` into `rules.md` for a `project.yml` or an `.xcodeproj` at the
  root, not only for `ios/` and `android/` folders.

## 1.8.0 (2026-11-18)

### New

- **Feedback while it works** (`ui/feedback.md`): work that takes over a
  second shows the product's own motion until its result shows, and a
  pressed control says what is happening ("Opening Enterprise
  Architect…"), shows that motion and takes no more presses until the
  outcome shows. `check-ui` measures it on the boards: a control marked
  `aria-busy="true"` must be disabled, show no pointer cursor, end its
  words in "…" and have something moving in it. The Windows-app runner
  showed a still egg for minutes of work, and its Open button gave no
  sign for the 10 to 30 s an app took to show, so it could be pressed
  again and again.
- **`check-ui` finds a loop that doesn't stop for reduced motion**
  (motion, `ui/visual-craft.md`, "Motion with a reason"): every board is
  measured with reduced motion on, and an animation still looping there
  is a finding, unless the loop is the content and is marked.
- **`check-proven`: a commit that changes a check says how it was
  proven.** Set `CHECK_FILES` to the project's own checks, and a commit
  that adds or changes one needs a `Proven:` line: what was broken, and
  which case failed (`common/gates.md`, "A new check is broken once,
  then trusted"). `check-commit-msg` runs it, so the commit-msg hook
  does.
- **A resize never shows a squashed frame** (`ui/visual-craft.md`):
  when a window or panel changes size, its content is laid out at every
  frame. `check-ui` (squash) finds words drawn scaled out of their shape
  on a board, now or by a `@keyframes` rule. The Windows-app runner's
  Settings window showed the Privacy tab's words squashed for a moment
  while it shrank to fit.

### Changed

- **Mutation testing is a check broken once, while it is added.** The
  break is undone and the commit says how it went; nothing keeps or
  reruns it. The kit's `tests/mutate`, 141 stored breaks rerun in twelve
  CI shards on every push, is gone: a run took about an hour and proved
  nothing new after its first. `tests/run WORD` runs one section, so a
  break is seen failing in seconds.

## 1.7.3 (2026-11-18)

### Fixed

- **`check-voice` missed a Czech "we" on a web page.** A page's language
  now comes from `<html lang>` (and a `lang` on any element), and copy
  that names no language takes `COPY_LANG`, as `check-copy` reads it. A
  Czech page said "a říkáme to rovnou" (and we say so plainly): its path
  named no language, so only the English page's "we" was found.
- **A Markdown page names its language in its front matter** (`lang:
  cs`), for `check-voice` and `check-copy`, over `COPY_LANG`. A website
  with English `index.md` pages and one Czech one could set neither
  language for all of them: `COPY_LANG=cs` read "Crake's service" as
  Czech and asked for "se service".

### Changed

- **`check-voice` reads web pages and design boards** (`UI_BOARDS`): their
  text, alt, title, aria-label and placeholder, never a script, a style or
  a comment. Before, a board was read for grammar but never for "we", and
  a page was read line by line, markup and scripts included.

## 1.7.2 (2026-11-16)

### Fixed

- **`check-copy` asked for "ze SMS".** An abbreviation with no vowel is
  read letter by letter, and "SMS" is "esemes", so "z SMS" and "v FTP"
  are right; one read as a word keeps the rule, "ze SÚKL". Obálka's three
  "kód z SMS" strings were findings.
- **`check-copy` read code as copy in no language.** A module's path
  (`from './strings'`), a type's members (`'app' | 'isds'`) and, in a
  code catalogue with `cs` and `en` blocks, the ids and plural categories
  outside the blocks are code. Obálka had 56 such findings in two
  catalogues.
- **The Claude Code hook kept checking files its gate no longer reads.**
  A file that once failed was checked again after every tool call, even
  after `COPY_FILES` (or `UI_BOARDS`, `VOICE_FILES`) left it out. In
  Obálka, narrowing the copy to its catalogues still read all 327 source
  files on every call.

## 1.7.1 (2026-11-16)

### New

- **A live switch draws what a fresh start draws** (mobile/devices.md).
  A setting that changes the look while the app runs is walked both ways,
  and the same screen is the same pixel for pixel. Obálka's "Testovací"
  pill lost its "í" after a switch to dark and was whole after a restart;
  every walk and check had looked at fresh starts.
  - `check-shots FRESH LIVE` compares two screenshots, or two folders of
    them by name, and lists each region that differs; `--skip-top PX`
    leaves out the status bar. On Obálka's switcher it finds the lost
    glyph, 7×21 px, and nothing between two fresh starts.

## 1.7.0 (2026-11-16)

### New

- **`check-copy`: each language's grammar, checked by its own rules**
  (common/voice.md, "Each language's grammar is checked"). Scops showed
  "Ve 10:20 ho vzbuďte"; a time is said "v deset dvacet", so it is "V
  10:20". The owner caught it on a screenshot, and nothing could have.
  - Rules files per language, `copy-rules/<lang>.mjs`: Czech (v/ve before
    a time and a weekday, ve before v and f, se/ze, ke), Spanish (al, del,
    e before i, u before o) and English (a and an). A project adds its own
    in `.practices/copy-rules/`.
  - Each piece of copy gets its own language's rules: a board's `<html
    lang>`, a catalogue's path (`cs.json`, `values-cs/`) or block (`cs:
    {`). Copy that names no language is a finding, and so is a language
    without a rules file: a new locale ships with its rules.
  - A fact several boards show, marked `data-fact="KEY"`, reads the same
    on each (ui/design-before-build.md, "Every fact a screen uses was
    entered earlier"). Scops' "start Wednesday" screen and its week tab
    disagreed about one Friday.
  - It runs on the boards and the copy files, where `check-voice` runs:
    after each edit and before the turn ends, before each commit, in
    lint. An exception is marked with its reason, `data-allow="copy: …"`
    or `practices-allow copy: …`.
- **`check-ui` measures both safe areas of a phone** (safe). In a frame
  marked `data-frame="phone"`, nothing to tap ends less than 34 + 8 px
  above the bottom (a tab bar 34) or starts under the status bar. A frame
  without its home indicator, and a phone-width board without a frame,
  are findings. Scops had 21 of 85 screens with a button in the home
  indicator's area.
- **`check-ui` keeps labels on one line** (wrap). A button, chip or tab
  whose label wraps is a finding; nothing overflowed when Scops' "Připojit
  se k rodině, která už Scops má" took two lines.
- **`check-ui` wants the page behind a sheet marked inert** (sheet). An
  open dialog with live targets drawn before it in its screen is a
  finding: mark the page `aria-hidden="true"` in one place.
- **New practices** in ui/visual-craft.md, "A button label stays on one
  line" and "A sheet's page is inert, and the board says so", and in
  ui/design-before-build.md, "Every fact a screen uses was entered
  earlier". "One anatomy per job" asks for a class per component, "A
  drawn icon set" for one map from action to icon and a radiogroup for a
  single choice, and "Depth and texture" says glows aren't depth and a
  sheet casts no shadow upward.

### Better

- **`check-ui` renders a board only as often as it differs.** A board
  fixed at a phone's width (`<meta name="viewport" content="width=390">`,
  or `canvas.json`'s `boards[file].w`) renders at that width, and a board
  with no dark rules in one theme. Scops' 87 boards took 348 renders where
  87 would do.
- **`check-ui` measures a halo to the text's ink**, not its line box. Lamp
  digits with no descenders read as 1.9 px into a glow 18 px from them.
- **`check-ui` knows a weekday picker is one control.** A `role="group"`
  of toggles that each carry `aria-pressed` is segmented, like a
  radiogroup, for gap and icon. Scops needed three marks for one picker.
- **`check-ui` outcome reads the accessible name**, and each language's
  words. "Ne" with `aria-label="Neděle"` is Sunday, not "no". The words no
  button may say alone are each language's `vagueButtons`, in the same
  rules files as check-copy's, so Spanish gets "Aceptar" and "Cancelar".
- **`check-ui` asks unclassed buttons for a class.** same-look compared
  every unclassed button with every other (71 findings on Scops, mostly
  noise); its finding now says to name each component first.
- **`check-ui` opens Chrome's page itself, and tries three times.** In a
  container Chrome's start failed half the time with "Cannot read
  properties of undefined (reading 'targetId')"; it now says "Chrome
  didn't open a page" when it gives up. Run as root (a dev container, a
  cloud session), it passes `--no-sandbox`, as in CI.

### Changed

- **Copy that names no language now fails `check-copy`**, a project's
  changelog among them. Name it once: `COPY_LANG=en` in
  `.practices/config` for the language of copy that names none.

### Fixed

- **`check-ui` read text under an inert page's scrim.** Chrome's hit test
  skips inert elements, so a scrim inside the page no longer covered its
  text, and Scops' boards had contrast findings of 1.9:1 there. Inert
  pages are skipped like `aria-hidden` ones, targets and text alike.

## 1.6.5 (2026-11-16)

### New

- **What covers a surface's edge takes room from its padding**
  (ui/visual-craft.md, "Spacing is measured from what you see"). Obálka
  tucked its letter 10 px under its envelope and kept the letter's
  padding of 14, so 4 to 6 px showed above the subject against 14 below;
  the owner saw the title "kinda hidden under the blue top bar".
  - `check-ui` (inset) measures each filled box painted over a filled
    surface's edge: from that box's edge to the surface's nearest text
    must be at least the surface's smallest padding on its other sides.
    On Obálka's 24 boards it flagged the 15 tucked letters before the fix
    (9 findings: like letters fold into one) and nothing after it. Mark a deliberate cover with `data-allow="inset: <why>"`.

## 1.6.4 (2026-11-16)

### Fixed

- **`check-ui` sees what covers a wide board's right side.** It renders at
  1100 and 1440 px and looked under each line only by scrolling down, so
  on a board wider than the window, text past the right edge always read
  as uncovered: on Obálka's 3150 px dialogs board 640 runs under sheets
  were measured, and a ring's halo was held to an avatar's initials under
  a sheet instead of the label beside it. It now scrolls both ways.

## 1.6.3 (2026-11-16)

### New

- **A glyph keeps one ink** (ui/visual-craft.md). A glyph's plane or fill
  is a tint of its stroke's hue, or a neutral. Obálka's danger bin on a
  neutral button kept the family's blue plane under a red stroke, and the
  owner saw the two inks fight; on the red button, where the plane was
  white, the same bin was right.
  - `check-ui` (ink) flags a glyph up to 64 px whose stroke and fill are
    two distinct hues, symbols drawn through `<use>` included. Mark a
    deliberate two-colour glyph with `data-allow="ink: <why>"`.

## 1.6.2 (2026-11-16)

### New

- **A touch-up gets its own before and after** (ui/design-before-build.md).
  A change to an agreed design is shown on a small page of its own: that
  one change, before beside after, cropped to the object and naming where
  to find it. A touch-up to Obálka's postmark went out as a new version of
  a 70-screen canvas, and its owner couldn't see where to look; on its
  own page it was accepted at a glance.
  - `check-commit-msg` (the commit-msg hook) refuses a commit that changes
    an existing board in `UI_BOARDS` without a `Before-after:` trailer
    naming the page, a file in the repository or an https link. A change
    that leaves the look alone says `Before-after: none, <why>`. A new
    board needs none.

### Fixed

- **`check-ui` read unscaled type as shrunk.** 1.6.1 measured a scale
  as an element's drawn box over its `offsetWidth`/`offsetHeight`, which
  round to whole pixels: an 11 px badge 19.6 px high read as 0.98 of
  itself, 10.8 px, on Gentes's boards. The scale now comes from the
  element's and its ancestors' `transform` and `scale`, multiplied, so a
  tile in a scaled tile is measured too.

## 1.6.1 (2026-11-16)

### Fixed

- **`check-voice` missed "we" it should have read.** Obálka's update to
  1.6.0 passed its 13 default copy files, while its FAQ said "not even
  us" and its changelog "we fixed". Widened to its real copy, the check
  found 19 lines. It now reads the changelog and a `content/` folder by
  default, any case ("WE NEVER SELL IT"), a ternary's branches (`ok ?
  'We keep it' : …` read as a key), and the text between JSX tags.

- **`check-voice` flagged words that aren't "we".** "Chrome", "Home"
  and "Time" read as Czech verbs; "nám." (náměstí, a square) in an
  address read as "to us"; "/us/" in a store link, and a word quoted as a
  word ("the word “we”"), were findings. All are skipped now, as are
  TypeScript generics and comments between JSX tags.

- **`check-ui` flagged boards that follow the rules.** Obálka's 24
  boards gave 248 findings, and these were the check's own:
  - Every phone's bottom bar is a surface padded like the screen's text.
    Its buttons read as "16 px in" from the phone's frame (15 findings).
    A row that draws its own surface, or is placed by hand, is now its
    buttons' column.
  - A column centred by a flex column (`align-items: center`) counted as
    leading-aligned.
  - A screen drawn mid-scroll inside a clipping frame was reported twice,
    by clip and by contain, so one `data-allow` mark couldn't cover it.
  - A segmented control's options, marked `role="tablist"` or
    `role="radiogroup"`, needed a mark for gap and an icon each.
  - same-look compared an icon button's unset type with a labelled
    button's, and a tab with every other unclassed button. Icon buttons
    and roles are kinds of their own now.

- **`check-ui` passed a Czech "Zrušit".** The outcome check knew only
  English, so a Czech board's bare "Zrušit" (Cancel), "Ano" and "Ne"
  passed. It now knows their Czech words too.

- **`check-ui` passed type a transform shrinks.** 14 px text in a preview
  scaled to a half is 7 px on the screen. It now measures HTML type at
  its drawn size, as it did for SVG.

## 1.6.0 (2026-11-15)

### New

- **Rules a machine can check are gates the agent can't skip.** On
  2026-11-15 an agent called a design board ready, and the owner saw a
  button 3 px out of its panel within seconds. The rule was written;
  nothing ran it. The new rule: every rule a script can decide runs
  after each edit, before the agent's turn ends, before each commit and
  in CI, and its findings go back to the agent as an error to fix. Only
  judgement stays with reviewers (`common/gates.md`, and this
  repository's CLAUDE.md for contributors).

- **`check-ui` measures design boards.** It renders every board under
  `design/` in headless Chrome, at each width, light and dark, and
  checks nothing runs past its surface or gets cut off. It also checks
  the rest of `ui/visual-craft.md`'s measurable rules: buttons that
  follow their column, 8 px between targets, the 11 px floor, rings and
  shadows, halos near text, centring, states that don't move content,
  icons on buttons, like controls alike, and contrast, measured against
  the pixels behind text on gradients and pictures. A deliberate
  exception is marked in place, `data-allow="rule: reason"`; a mark
  without a reason is a finding. Node 18 and Chrome; no packages.
  Settings: `UI_*` in `templates/config`.

- **`claude-hook` runs after edits and on Stop.** After Bash, Edit and
  Write it runs `check-ui` on boards that changed; on Stop and
  SubagentStop the agent can't end its turn while a board fails.
  `bin/install` updates settings that still match the old template, and
  the new `check-hooks` fails a commit whose `.claude/settings.json`
  stops running the hook. pre-commit runs both.

- **Buttons follow the column.** A row of buttons starts where the text
  above it starts, fills the column, or is centred in a centred column.
  One forward action may sit at the trailing edge; one button never
  stretches across a wide surface (`ui/visual-craft.md`, checked by
  `check-ui`).

- **The product speaks as itself, never as "we".** A data-box app told
  people "we sent you the code by SMS" when the state's system had sent
  it, and promised "nobody opens it, not even us" without saying who
  "us" was. Copy now names who acts (the app, the developers, the
  service) or says it impersonally. The new `check-voice` reads every
  string people see, in English and Czech (where the verb alone says
  "we": "upozorníme"), and runs after edits, on Stop, in pre-commit and
  in lint (new `common/voice.md`). On that app it found 37 strings; a
  careful review had found eight.

- **A mark holds at its smallest size.** A wordmark may be cut, sampled
  or mixed from several typefaces; only what fails where it ships is
  ruled out. A drawing of a Mac app's wordmark set its egg as a speck the
  owner couldn't make out, and a later cut left strokes of 0.9 px, grey
  fuzz at the smallest size; the designer saw neither at the board's
  sizes. `check-ui` now finds each `svg[data-mark]`, draws it alone and
  large, and measures it at the smallest size the board shows: strokes
  1 px or more, no leftover piece of a cut, the brand element
  (`data-mark-brand`) 10 px or taller and touching the letters or a
  quarter of a stroke clear (`ui/identity-pass.md`).

- **Every practice reaches `rules.md`.** The digest each session loads
  missed `it-just-works`, `consent`, `drag-and-drop` and `pickers`, so
  no session saw their rules. `tests/enforcement` now fails on a practice
  that `bin/install` doesn't digest.

- **Every button names its outcome.** "Remove" beside "Cancel" left
  the owner unsure: cancel the removal, or cancel the app? The way out
  now names what stays ("Keep the app", "Keep editing"), and `check-ui`
  flags any button labelled only Cancel, OK, Yes, No, Confirm, Submit
  or another word that fits either answer (`ui/visual-craft.md`).

- **Nothing runs past its surface.** A button, label or badge stays
  inside the panel, card or sheet that holds it, at every width
  (`ui/visual-craft.md`, checked by `check-ui`).

- **ENFORCEMENT.md lists every rule and how it's enforced**: gate,
  partial, todo or review, audited rule by rule against the scripts.
  The todo rows are the work list. `tests/enforcement` fails when a rule
  isn't listed.

- **A test of a check is proven by breaking the check.** `tests/mutate`
  breaks each check in a copy of the kit, and `tests/run` must fail on
  that check's own case. It guards itself: an unmutated baseline first,
  no-op and unparseable mutants refused, and a failure for another
  reason isn't counted (`common/gates.md`). CI runs it on macOS.

### Fixed

- `rust/conventions.md` and `rust/lints.md` named the unsafe-code
  setting `UNSAFE_PATHS`; the scripts read `UNSAFE_ALLOWED`.

## 1.5.0 (2026-11-15)

### New

- **Geometry is measured, not eyeballed.** Scops, a baby-sleep app,
  stacked "Edit" tiles 2 px apart and put buttons on 21 of 85 screens
  inside the home indicator. Its lamp halo came within 4 px of text,
  and a centred line hugged one side. Reviewers on scaled-down boards
  missed all of them. Separate targets now keep 8 px apart, both safe
  areas belong to the frame, spacing counts from the visible edge, and
  centred text sits on its axis. Each check is a measurement, and
  reviewers get 1:1 crops (`ui/visual-craft.md`). A shared
  `scripts/ui-audit` is on the roadmap.

- **Dates, times and numbers are picked, never typed.** Scops typed a
  birth date, and the age beside it never changed (it was wrong on the
  board too). Values are now picked and what's derived recomputes.
  Calendars jump to a year and month and show the neighbouring days,
  muted. Suggested choices never fence anyone in, and a class of bug is
  fixed across every board in one pass (new `ui/pickers.md`).

- **Consent without pressure.** Never pre-selected, two equal answers,
  "No, thanks" without guilt, and what is sent said next to them (new
  `ui/consent.md`).

- **One reading only.** "At most 20 minutes" left Scops' owner unsure
  what it limited. Every number and limit now names its subject and
  what happens when it runs out. Partial views say they are partial,
  and the next question is answered on the screen where it arises
  (`ui/visual-craft.md`).

- **Depth from the product's own concept.** Scops was "very flat"; its
  depth now comes from the owl's night lamp, never from another
  product's signature, and shadows fall away from the light. A global
  layer may not erase a meaningful ring: draw those with `outline`
  (`ui/visual-craft.md`).

- **The identity pass asks how the user feels.** The brief names the
  user's emotional state, and every screen is read as the user in their
  worst moment. Claims about health, safety or results cite a source
  and promise nothing. The inventory lists none, one, many and at once,
  and a failed state for every attempt. Fonts live in the repository,
  every copy change is rendered again, and a companion mark may stay
  through a long moment (`ui/identity-pass.md`).

- **Words and controls that agree.** Full forms in gender and case,
  declined names, past tenses in the user's gender, and every gender on
  the board. A choice changes everything it owns, icons and dependent
  fields too, and like controls keep one look after a click. Icons go
  on every row and main button (`ui/visual-craft.md`).

- **Independent review before every round** is now one of the UI
  skill's Musts, with the claims verified before anything is fixed.

- **Drag and drop: one calm panel says what will happen.** Taken from
  tern's compose window, which the owner called "the optimal
  representation of drag and drop", after the Windows-app runner's
  light-up strip. A dashed panel over the target in the soft accent,
  the action's icon in a circle, a verb phrase and one line of scope;
  the resting hint fades (`ui/drag-and-drop.md`).

- **Hard stop: the name and the mark read clean.** A capital letter in
  the Windows-app runner's first name, and the egg that replaced it in
  the wordmark, set a derogatory slang word apart; seven rounds and
  their reviewers missed it. Every cut of a name and mark is now read in
  slang and in each language before it is agreed, and a bad reading
  withdraws the mark (`ui/identity-pass.md`, the UI skill's first Must).

- **A number says what it counts.** The Windows-app runner's footer
  read "Technical log 2.1 GB": the app's size looked like the log's, and
  two reviewers missed it. Every number now carries its noun, and facts
  stay apart from actions (`ui/visual-craft.md`; step 10 of "Before you
  show anything").

- **Decoration never half-hides what you read or click.** The
  Windows-app runner's rows scrolled behind a drawn nest: the label was
  barely readable on it, and half-hidden rows looked clipped. Lists now
  end above drawings with the system's fade, and text sits on flat
  surfaces (`ui/visual-craft.md`).

- **What it leaves behind says whose it is.** The Windows-app runner's
  board put each app's work in "Documents › Enterprise Architect"; the
  owner pointed out nobody would know it was the runner's and would
  delete it. Folders a product makes where the user looks now sit under
  one folder named after it, with its icon (`common/it-just-works.md`).

- **Install it and it just works.** The owner's promise for every
  Dorhawk product, written down: the product decides what it can from a
  signal, says why and can undo; settings are preferences, never
  technical workarounds (`common/it-just-works.md`). From the
  Windows-app runner, after CrossOver's renderer, DLSS and MSync
  switches. Its checks cover every surface the user sees, the splash and
  dialogs too: CrossOver shows Enterprise Architect's splash huge and
  its main window right.

- **Every variant carries the identity, from the first round.** The
  Windows-app runner's first identity round read "quiet like Apple's
  utilities" as plain: greys, stock symbols, none of the idea's objects.
  The owner called it "virtually no identity". Iteration 2 now requires
  the drawn icons, palette, type and the idea's objects in every
  variant; layout-only options are a labelled wireframe
  (`ui/identity-pass.md`, the UI skill's Musts).
- **The real things the product handles.** The Windows-app runner's
  mocks showed drawn stand-ins for real Windows apps for five rounds;
  the owner had to ask for the real icons, which raised design questions
  the stand-ins hid. Real third-party assets now come with sources,
  credits, written derivation rules and a made-up product for failure
  states (`ui/identity-pass.md`).
- **Before you show anything: three more checks.** The named typeface
  must render (Chrome showed Helvetica for SF Pro Rounded), every state
  is drawn in every theme (dark broke on the unshown states), and the
  mock's own product copy must be true (`ui/identity-pass.md`, steps 7–9).

## 1.4.0 (2026-11-13)

### Changed

- **Every string names its face, and Android proves it.** A UI kit's
  buttons and fields drew in the system's face; handing the kit the face
  passed the test and still drew Roboto on Android. Wrap the kit once,
  draw the label in the platform's Text if the kit re-resolves it, and
  check letter shapes on the device (`mobile/lifecycle.md`).
- **A dimmed control fades as one piece.** Android fades each child of a
  view on its own, so a dimmed button's label came out grey on grey;
  `needsOffscreenAlphaCompositing` fades it whole (`mobile/lifecycle.md`).
- **A drawing laid over an object reaches the object's edges.** Folds and
  sheens go in a layer pinned to all four sides, not in the padded
  content. An envelope's folds stopped 16 px short of every corner
  because the drawing was sized inside the padding (`ui/visual-craft.md`).
- **What a screen says is ranked.** Text that carries different facts is
  split: the fact a person looks for leads, the rest goes quieter, short
  or behind a tap, and nothing is dropped. A sender's legal form had the
  name's weight and three lines of it (`ui/visual-craft.md`).
- **A built screen is checked pixel by pixel before it is called done.**
  Each object is cropped at full resolution beside the design's crop and
  checked for edges, lines, glyphs, the rendered typeface and every
  string. The owner found five such faults in one walk the agent had
  called matching (`ui/design-before-build.md`, the UI skill's Musts). A
  fix is checked against every design that shows the part: one took a
  line off every header when only one design left it out.
- **A control for a system act shows that system's sign.** Unlock shows
  Face ID on an iPhone and a fingerprint on Android; both drawn in the
  product's own icon family, chosen by the platform in one place, tested
  for each (`ui/visual-craft.md`).
- **The rendered check runs before the owner sees anything, whatever the
  tool says.** A canvas type's "never verify unless asked" made the pass
  look optional; the owner's standing request wins, and the handoff says
  the checks ran (`ui/identity-pass.md`, the UI skill's Musts).
- **Every product gets its own drawn icon set.** One family grown from the
  product's existing drawings and the idea's object, two families shown,
  real third-party logos instead of stand-ins; a rare mark no longer
  leaves the screens plain (`ui/visual-craft.md`, `ui/identity-pass.md`).
- **A size limit is met by splitting the file, never by trimming it.**
  A file at its allowlist count is split first; shortened wording or a
  dropped plural form to make room is refused (`common/gates.md`).
- **A value the design's scale lacks goes to the owner.** Add the step or
  move the board; never hide the value where the lint doesn't look
  (`ui/design-before-build.md`).
- **"Match one to one" measures as well as looks.** Render the board at
  the device's pixel ratio and compare rows of pixels: a frame drawn twice
  as wide passed side by side.
- **Red before green, for a design port.** The code may come first; each
  assertion is then proven by a mutation, listed in the commit
  (`common/testing.md`).
- **Text takes its container's width.** A line beside something else
  gets `flex: 1`, a centred line stretches to its column: Android cut
  the last word of text sized to its own words (`mobile/lifecycle.md`).

## 1.3.1 (2026-11-12)

### Fixed

- **An identity pass's inventory proves it misses nothing.** Iteration 3
  said "build an inventory from the code" with no way to check it, and a
  list written by reading passed. Obálka's missed 22 dialogs, two flows
  and nine kinds of surface. A new section in `ui/identity-pass.md`
  sweeps every UI file and string group, and counts every use of a shared
  dialog, sheet or menu. Screens split by state. A second inventory, made
  without seeing the first, is compared line by line. "Matches" needs a
  capture or a board. Iteration 3 also lists the system's surfaces, the
  largest text size and every orientation.

## 1.3.0 (2026-11-12)

### New

- **A quiet pre-commit.** It prints the tests' output only when they fail.
- **The plugin's version is the practices' version.** It said 1.1.0
  through 1.2.0 and 1.3.0; it now says 1.3.0, and `tests/versions` fails
  when plugin.json or marketplace.json disagrees with the newest release.
- **README stays the map.** `tests/readme` fails when "What's in the
  repository" misses a top-level folder or file, or when a practice, guide
  or script isn't listed. The tree had gone a release without
  `typescript/`, `mobile/` and `templates/`.
- **This repository has a local gate.** `tests/check` runs shellcheck on
  every script, the links and `tests/run`; `.githooks/pre-commit` runs it
  and CI's static job calls it. A shellcheck failure in `tests/run` had
  reached main because the checks ran only in CI.
- **JavaScript and TypeScript projects get the gate.** In a project with a
  package.json, `.practices/bin/lint` runs `tsc --noEmit` (with a
  tsconfig.json) and the npm scripts in `NPM_CHECKS` (default `lint`);
  pre-commit runs the gate and `NPM_TEST` (default `test`) when JS or TS
  files are committed; the Claude Code hook runs the gate after `npm test`,
  `npx jest`, `npx tsc` and the like. `check-size` counts `.ts`, `.tsx`,
  `.js` and `.mjs` files too (tests up to `SIZE_TESTS`), and `SIZE_EXCLUDE`
  leaves generated files out. Rust's checks run only where there's a
  Cargo.toml, and disk-guard only guards cargo's build folder.
- **TypeScript and mobile practices** (`typescript/`, `mobile/`), from the
  Obálka fold-in: conventions, lints and Jest testing; store releases,
  devices and walks, CI for iOS and Android, the app's lifecycle. Projects
  with a package.json, an ios/ or an android/ folder get their rules in
  `rules.md`.
- **Gates that can fail** (`common/gates.md`) and **crash reports and
  logs** (`common/crash-reports.md`), with new sections in testing,
  commits, CLAUDE.md and design before build.
- **The Claude Code hook settings for every project** (`--templates`), not
  only Rust ones: `templates/claude-settings.json`.

### Fixed

- **No example headings in `rules.md`.** The digest listed a heading from
  a code example ("Unreleased" in common/changelog.md) as a rule; it
  reads headings outside code blocks only.
- **The guides and the adopt skill know JS and TS projects.** They still
  said the kit had no checks for TypeScript.

## 1.2.0 (2026-11-12)

### New

- **Agents get the practices with the kit.** `bin/install` now copies the
  practices into `.practices/docs/`, writes `.practices/rules.md` (a line
  per rule, about 120) and the line `@.practices/rules.md` in CLAUDE.md,
  so every session loads them, and puts the skills in `.claude/skills/`:
  new ones for UI design, testing, commits, releases, CI and docs, beside
  the gate and adopt skills. It ends by saying to restart the agent
  session. Before, only the scripts reached a project, and agents saw the
  rules only where someone had copied them into CLAUDE.md.
- **Each project pulls its own updates.** `bin/install` adds
  `.github/workflows/practices.yml`, which calls the new reusable
  `practices-update.yml` weekly: the newest release of the same major, as
  a pull request, with CI started on it. No token and no list of
  projects. `projects.json` and `sync-projects.yml` are gone: the push
  sync needed a token that was never set, so no project ever got a sync
  pull request.
- **An identity pass, through the whole app** (`ui/identity-pass.md`).
  Ideally the identity is researched before the first screen: audience,
  the product's job and process, inspiration, the market, and the facts
  behind its metaphor. Then three iterations, each agreed with the owner:
  establish the identity, redesign a few parts, then redesign the whole
  app, re-audit and polish. How far to push depends on the identity
  already there, but every screen is reviewed. From the Obálka, Crake and
  tern passes.
- **Visual craft** (`ui/visual-craft.md`). Tone instead of outlines, every
  stroke end matching, one drawing per object, a line weight per family,
  compact screens, an 11 px floor, one anatomy per job, real context in
  proposals, the product's voice, motion with a reason.
- **UI design practices, in `ui/`.** Window buttons where each system puts
  them: macOS draws its own on the left and the header makes room, from
  Crake's Mac fixes, with the GPUI how-to in `rust/gpui.md`. Design before
  build moved here from `common/` (its old link is gone).
- **Keyboard shortcuts the way each system writes them** (`ui/`). Bind
  the system's main modifier (⌘ on a Mac, Ctrl elsewhere) and show
  shortcuts as each system does: ⇧⌘K on a Mac, Ctrl+Shift+K elsewhere.
  Translations hold no key names. From tern's first Mac run, where the
  search field said "Ctrl K" and ⌘K did nothing. The GPUI how-to is in
  `rust/gpui.md`.

### Better

- **Window buttons on macOS take 96 px, not 88.** macOS 26 draws its
  three buttons 60 px across, not 54, so 88 px left 10 px before the
  header's content against 18 px before the first button. The room now
  keeps as much after them as before.
- **Dependabot in a private repository.** The template shows how to group
  major updates into one pull request with at most two open, so the first
  run doesn't open one build per crate (tern's opened six).

## 1.1.1 (2026-11-11)

### Fixed

- **The version a project records.** `bin/install` wrote `v1` into
  `.practices/VERSION` when the moving `v1` tag was newer than the release
  tag on the same commit; it names the release (`v1.1.1`) now.

## 1.1.0 (2026-11-11)

### Better

- **Starting a project in any language.** The start guide is now for every
  project (identity, CLAUDE.md, privacy, the git hooks, CI's cost,
  changelog, not-now), with the Rust steps on a page of their own,
  `guides/start-a-rust-project.md`. `bin/install` puts the Rust parts
  (coverage floors, templates) only into a project with a `Cargo.toml`;
  the hooks work in any repository and never call cargo, which a test now
  checks.

### Fixed

- **Closed-source apps' own crates in cargo deny.** The closed-source
  licence list in the deny.toml template now comes with
  `[licenses.private] ignore = true`; without it, cargo deny called each
  of the app's own unpublished crates unlicensed.
- **Cache pruning in private repositories.** The `prune-caches` action
  asked GitHub's API for the default branch, which the job's token may not
  read in a private repository ("Resource not accessible by
  integration"); the workflow now passes the branch in. Found by tern's
  first CI run.
- **A quiet pre-commit hook.** check-coverage listed every test binary
  and its result even when all passed, filling an agent's context on each
  commit (found adopting tern). It lists them only in CI now.

## 1.0.0 (2026-11-11)

### New

- **The practices, from Crake.** Ten common practices and four Rust ones,
  each with the incident that taught it, how to apply it and how to check
  it, plus guides, a worked example and a roadmap.
- **The kit.** `bin/install` puts the lint gate and its checks (private
  names, file sizes, unsafe code, coverage floors, commit messages, the
  disk floor) and git hooks into a project's `.practices/`, keeping what
  the project owns.
- **Actions and reusable workflows.** `rust-setup`, `rust-lint`,
  `rust-coverage`, `prune-caches`; `rust-ci.yml`, `rust-advisories.yml`,
  `rust-toolchain-bump.yml`; and `sync-projects.yml`, which brings kit
  updates to each project as a pull request.
- **A Claude Code plugin** with skills to adopt the kit, fix what the gate
  finds, and fold in another project's practices.

### Better

- **Checks that fail closed** where Crake's could pass silently: the
  privacy check without its terms file, a lowered coverage floor, a
  skipped scenario, `#[cfg(all(test, ...))]` test modules, untracked files
  with unsafe code.
