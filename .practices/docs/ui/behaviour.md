# How an app behaves, on every platform

What a person sees an app do while it loads, grows its text, switches
its theme and waits on the network. These rules hold on a phone, in a
desktop app and on a website. Each Apply gives the how a project has
already learned on a platform; a platform with no item follows the What.
The drawing rules are in [visual-craft.md](visual-craft.md). What only
one platform has stays in [mobile/](../mobile/lifecycle.md) and
[rust/gpui.md](../rust/gpui.md).

Links point at commits in [Obálka](https://github.com/dorhawk-software/obalka),
a React Native app. The audit rules come from a private iPhone app, so
dates stand in for its commits.

## No layout jumps

**What.** Nothing moves when something appears late: a spinner, a sync
line, a badge, an error. Its space is reserved from the start, and a state
change keeps the same size.

**Why.** The owner strongly dislikes content that shifts. Reported on
2026-06-16: a sync spinner changed a row's height and moved its text.
Obálka's constitution made it a hard rule. On 2026-12-14 an animated
4 px shift passed every check in a GPUI app
([rust/gpui.md](../rust/gpui.md#a-still-check-beside-the-pop-watcher)).

**Apply.**
1. Give late elements a fixed-height slot, shown or not.
2. Prefer a text status of constant line height ("Updating…" / "Updated
   just now") to a spinner.
3. Keep selected and unselected, loading and loaded, the same size.
4. A change moves only what it names. What turns into something else
   keeps its place; what moves with it (rows sliding after a row that
   left) is written beside the change, with the owner's reason.

**Check.** In a GPUI app with window tests, the still check fails when a
change moves a part its motion line doesn't name
([rust/gpui.md](../rust/gpui.md#a-still-check-beside-the-pop-watcher)).
Elsewhere, watch each screen while it loads and changes: nothing moves
that the change doesn't name. That part is review.

## Text takes its container's width

**What.** A line of text beside something else, or centred, is given the
width it may use. It is never left sized to its own words.

**Why.** React Native on Android measures a Text sized to its own words
a few pixels narrower than it draws it. The last word wraps onto a
second line that the box has no room for, and disappears. Obálka lost
it twice in one day: the empty inbox's centred title read "Ve schránce
nic" for "Ve schránce nic není"
([513c75c](https://github.com/dorhawk-software/obalka/commit/513c75c)),
and a slip's header beside "ISDS" read "DORUČENKA ·" for "Doručenka ·
fikcí" ([422f75c](https://github.com/dorhawk-software/obalka/commit/422f75c)).
iOS and every test drew both whole. Upper-casing the string instead of
`textTransform` did not help: the box stayed short.

**Apply.**
1. In a row, the text that may grow takes the row's free width; what
   sits beside it keeps its own size.
2. A centred line stretches to its column and centres its words, rather
   than the box being centred.
3. React Native: `flex: 1` in a row, `alignSelf: 'stretch'` and
   `textAlign: 'center'` in a column. A test holds the fix: the Text's
   style has `flex: 1` (or the stretch), and fails without it.

**Check.** Walk each new screen on the platform that measures text this
way (Android, for React Native) and read every line to its end. A
screenshot of another platform, or a test, proves nothing here. No
script checks it.

## A control fades as one piece

**What.** A control dimmed as a whole, such as an unavailable button,
fades its fill and its words together, as one image.

**Why.** Android applies a view's opacity to each child separately. On
Obálka's SMS code screen the dimmed Confirm faded its fill, then drew
its label faded over that faded fill. The label came out grey on grey.
The browser that drew the design fades the group once, so its label
stayed bright
([a35f9dd](https://github.com/dorhawk-software/obalka/commit/a35f9dd)).

**Apply.**
- Any platform: set the dimmed colours themselves, with no opacity.
- Android (React Native): give the dimmed container
  `needsOffscreenAlphaCompositing`, so Android draws it whole before
  fading it.
- Web: `opacity` on the container already fades the group once.

**Check.** Crop the dimmed control beside the design at full
resolution, on each platform the app ships. The label's colour matches.
No script checks it.

## The largest text size and reduced motion

**What.** Every screen works at the system's largest text size, and every
animation yields to the system's reduced-motion setting. Touch targets are
at least 44 pt, with their extra hit area derived from the drawn size.

**Why.** An Obálka design audit (2026-09-09) found nine boxes that clipped
text at the largest font size. On an iPhone, the top of a digit was cut
off while Android and every test looked right.

**Apply.**
- Any platform: a minimum height, never a fixed one, on anything holding
  text. Every motion has a still frame for reduced motion
  ([visual-craft.md](visual-craft.md#motion-with-a-reason)).
- React Native: `minHeight`, not `height`; `useReducedMotion` in every
  animation; the screen tests rendered at a large font scale.
- iOS: test in the smallest window at a large text size too
  ([below](#every-screen-fits-the-smallest-window-at-the-largest-text-size)).
- Web: every animation yields to `prefers-reduced-motion`.
- GPUI: the `<APP>_MOTION=off` switch
  ([rust/gpui.md](../rust/gpui.md#demo-show-and-appearance-switches))
  lets a test and a walk see the still frames.

**Check.** Turn on the largest text size and reduced motion, and walk every
screen. `check-ui-tests` fails an iOS project whose UI test run sets no
large text size; no other platform's tests are read.

## Every screen fits the smallest window at the largest text size

**What.** Every screen works in the smallest window the app can be given,
at the default text size and at a large one, in light and in dark. Its
main action is on screen without scrolling: pinned at the bottom, never
below the fold.

**Why.** On 18 Nov 2026 App Review refused an iPhone app under Guideline
4: parts of it were "crowded, laid out, or displayed in a way that made
it difficult to use" on an iPad Air 11-inch (M3). Apple added: "users
expect apps they download to function on all the devices where they are
available". An iPhone-only app on an iPad runs in an iPhone SE-sized
window, 375 × 667 pt. The reviewer had a larger text size and dark mode.
The onboarding was one VStack that didn't scroll, taller than the window,
so SwiftUI cut off both ends. The step counter and Continue were off
screen; app names read "Instag…". The reviewer couldn't go on. The iPad
simulator on iPadOS 26 opens iPhone apps in a tall, resizable window,
which hid it. An iPhone SE (3rd generation) simulator showed it at once,
even at the default text size.

**Apply.**
1. The smallest window: the smallest phone the app supports, a desktop
   app's minimum window size, the narrowest browser window the site
   allows.
2. Every page scrolls. The main action and the choice sit in a bar
   pinned at the bottom.
3. Decoration goes first when a page doesn't fit. Dense rows stack at
   the large text sizes.
4. A UI test in the smallest window asserts the main button exists, can
   be pressed, and lies inside the window, at the large text size too.
5. iOS (SwiftUI): the smallest window is an iPhone SE's 375 × 667 pt,
   which an iPhone app also gets on an iPad. The bar is
   `safeAreaInset(edge: .bottom)`; decoration goes through
   `ViewThatFits(in: .vertical)`; rows stack from xxLarge up; the test
   asserts `isHittable`. Never trust the iPad simulator for compatibility
   mode; use an iPhone SE.

**Check.** `check-ui-tests` (iOS only) fails when no test run names an
iPhone SE simulator, or none sets a large text size (`xcrun simctl ui
<device> content_size extra-extra-large`, or the launch argument
`-UIPreferredContentSizeCategoryName UICTContentSizeCategoryXXL`). It
runs in lint, claude-hook and pre-commit. That each screen is reached
and its button asserted, in dark too, is the tests' job and review's.
Other platforms: review.

## A sheet sized to its content scrolls when it is taller than the screen

**What.** A sheet as tall as what it holds keeps that content in a
scroll view. The scroll view scrolls only when the content doesn't fit,
so at the usual sizes the sheet looks the same.

**Why.** On 4 Dec 2026 an iPhone app's confirmation sheet was a plain
VStack. It was measured with `.onGeometryChange` and presented with
`.presentationDetents([.height(height)])`. At Accessibility XXXL it ran
off the top and the bottom of the screen, and neither button could be
reached. At Accessibility L its big button read "CLOSE UNTIL TO…". A UI
test failed on it (no button hittable after six swipes) and passed once
the content scrolled.

**Apply.**
1. iOS (SwiftUI): `ScrollView { content }.scrollBounceBehavior(.basedOnSize)`,
   with `.presentationDetents([.height(height)])` on the scroll view.
2. Measure the content inside the scroll view (`.onGeometryChange` on
   the inner view): nothing squeezes it there, so it is its whole height.
3. Buttons that must stay in reach go in `.safeAreaInset(edge: .bottom)`
   of the scroll view.
4. A UI test at the largest accessibility size scrolls to each button
   and asserts it is hittable.

**Check.** `check-views` (detent) finds, in Swift, a
`.presentationDetents` with a `.height(…)` on a view with nothing that
scrolls: a stack, or a property, function or struct of the same file,
with no `ScrollView`, `List`, `Form` or `.onScrollGeometryChange` in it.
It runs in lint, claude-hook and pre-commit. Marked
`practices-allow detent: <the reason>`. A view made in another file, and
Kotlin, Compose and the web: review, at the largest text size.

## An accessibility audit runs on every screen, the first-run ones too

**What.** A UI test runs the platform's accessibility audit on every
screen, including onboarding and other screens only a new user sees. It
keeps a picture of every screen it audits.

**Why.** The audit ran on an iPhone app's tabs, not on its onboarding.
Once it did, it found fixed-size type and grey text on a gradient there:
the screens App Review's reviewer saw first.

**Apply.**
1. Launch the app fresh for the first-run screens, walk each step, and
   audit each one. Fix what it finds. An exception names the element it
   excuses and says why
   ([mobile/app-review.md](../mobile/app-review.md#an-audit-exception-names-its-element)).
2. The audit doesn't measure spacing, so look at the pictures from the
   smallest window at the large text size before calling a screen done.
3. iOS (XCUITest): `performAccessibilityAudit()`. In the helper that
   audits, `add(XCTAttachment(screenshot: app.screenshot()))` with
   `lifetime = .keepAlways`.

**Check.** `check-ui-tests` (iOS only) fails when no UI test calls
`performAccessibilityAudit`, and on a file that audits without
`XCTAttachment(screenshot:`. Which screens are visited is the next
rule's check. Whether the pictures were looked at is review. Other
platforms' audits aren't read yet ([ROADMAP.md](../ROADMAP.md)).

## Every screen state is audited before it's built

**What.** Each state the app can be launched in for a test or a demo (a
launch argument or a switch read in the app's code) is launched by a UI
test that runs the audit. The test comes first; then the state is built.

**Why.** On 25 Nov 2026 a new board was built under a demo switch
(`-AcmeUntracked`) that no audited test passed. Its cramped row and a
unit off its number reached a phone; the owner found them, not a check.
The owner: "ideally, you cannot start working on something until it is
tracked by practices".

**Apply.**
1. Before building a screen or a state of one, add its switch to an
   audited test. claude-hook fails as soon as the app's code reads a
   switch that no audited test passes.
2. A switch that draws no screen of the app (a marketing render, an icon
   export) says so: `// practices-allow audit: <reason>` on its line or
   the one above.
3. States from before this rule go in `.practices/unaudited-states`, one
   per line (`-AcmeTour  # why`), a ratchet: the gate fails once a listed
   state is audited or gone, until its line is deleted.
4. GPUI: the `<APP>_SHOW` and `<APP>_DEMO` switches
   ([rust/gpui.md](../rust/gpui.md#demo-show-and-appearance-switches))
   are such states.

**Check.** `check-ui-tests` reads the app's Swift for `UITEST_STATES`
(by default `arguments.contains("-Name")`) and fails on a switch that no
file with `performAccessibilityAudit` passes, unless it's allowed or
listed in `UITEST_STATES_BASELINE`. It runs in lint, claude-hook and
pre-commit. States chosen another way (a value after a switch, an
environment variable) need the app's own pattern in `UITEST_STATES`.
Kotlin, Rust and the web aren't read.

## Every shipped language is audited for cut-off text

**What.** An app that ships more than one language runs its audited UI
tests once in each. Each screen's picture is read for text cut short. A
line that ends in "…" fails, unless the app's own string ends so.

**Why.** On 2 Dec 2026 the owner saw three texts cut short in Czech on
his iPhone. The Decide sheet's button read "DRŽET NA…", Focus's
"UKONČIT D…", and the title of the bar above the tabs was cut too. The
audit ran in English only, where all three fit, and passed. Running
Xcode's audit in Czech didn't help. Its `.textClipped` means "may be
clipped at larger Dynamic Type sizes". It flagged 121 whole Czech texts
and missed the real cuts. Reading the pictures' text did: the first
Czech run failed on exactly the three. Spanish found two: the bar, and
"LÍMITE DESDE LAS O…".

**Apply.**
1. The audited tests read their language from the environment, and the
   launch helper passes it to the app.
2. The project's script runs them once per language, then
   `.practices/bin/check-cutoff RESULT LANGUAGE` on the pictures.
3. Run them on the phone and window most people use, at the default
   text size.
4. A text that ends in "…" on purpose ends so in the app's strings too
   ("Do data…"). Text the system cuts itself, such as a notification's
   app name, goes in an `--allow` file with its reason.
5. A test that finds an element by its source-language label does so in
   that language's run only.
6. In another language the audit may excuse every finding, in one line
   that names the language
   ([mobile/app-review.md](../mobile/app-review.md#an-audit-exception-names-its-element)).
7. Fix a cut by letting the text wrap or fit: a shorter translation, a
   smaller size of the same style, or the buttons stacked.
8. iOS: the tests read
   `ProcessInfo.processInfo.environment["ACME_LANGUAGE"] ?? "en"`, and
   the helper passes `-AppleLanguages (cs)` and `-AppleLocale cs_CZ`.
   The script runs `TEST_RUNNER_ACME_LANGUAGE=cs xcodebuild test …`:
   xcodebuild hands a `TEST_RUNNER_` variable to the tests without its
   prefix. The result goes outside the repository, to the scratch place
   (`out=$(.practices/bin/scratch ui-cs)`, `-resultBundlePath
   "$out/cs.xcresult"`). Then `.practices/bin/check-cutoff
   "$out/cs.xcresult" cs`. Run on a larger iPhone (an iPhone 18 Pro).
   `check-ui-tests` names the project's own variable and language.
9. SwiftUI: buttons side by side in `ViewThatFits` need an equal-width
   `Layout`. `ViewThatFits` measured an `HStack` by its labels' summed
   widths. The `HStack` then gave each button half the row, so the
   longer label was cut. The `Layout`'s ideal width is the widest label
   times n, plus the gaps. The buttons then stack as soon as one label
   doesn't fit its half.

**Check.** `check-cutoff RESULT LANGUAGE` reads each picture the run
kept, in an `.xcresult` or a folder of PNGs from any platform. It uses
macOS's text recognition with its corrections off. A line that ends in
"…" or "..." is a finding, unless a String Catalog string in that
language ends the same way. An ellipsis mid-line isn't a cut: the
recognition read Czech's „ as "…". Without macOS it fails, never passes.
It runs in the project's script after each language's tests.
`check-ui-tests` (iOS only) fails when a String Catalog has languages
beyond its source and no audited test reads its language from the
environment (`UITEST_LANGUAGE_ENV`). It also fails when no script runs
`check-cutoff`. It runs in lint, claude-hook and pre-commit. That every
language is run is review, and text clipped without an ellipsis isn't
seen. Only String Catalogs (`.xcstrings`) are read as the app's strings.

## A live switch draws what a fresh start draws

**What.** A setting that changes the look while the app runs (the
theme, the language, the text size) is walked both ways: switched inside
the running app, and from a fresh start in that setting. The same screen
is the same, pixel for pixel, outside the status bar.

**Why.** In Obálka the "Testovací" pill on a test box read "Testovac"
after a switch to the dark theme, and was whole after a restart
(2026-11-16). The owner had seen it two days before it was found. Its box
kept its size; Android drew the text a hair wider and lost the last
glyph. Every walk and check until then looked at fresh starts.

**Apply.**
1. Shoot each screen of the walk after a fresh start in the setting, into
   one folder. On Android: `adb shell am force-stop`, start the app, and
   `adb exec-out screencap -p > fresh/NAME.png`. In a GPUI app,
   `<APP>_APPEARANCE=dark` starts it in the setting
   ([rust/gpui.md](../rust/gpui.md#demo-show-and-appearance-switches)).
2. Switch the setting inside the running app (or, with the app following
   the system, `adb shell cmd uimode night yes`; on an iOS simulator,
   `xcrun simctl ui booted appearance dark`), and shoot the same screens,
   with the same names, into a second folder.
3. Compare them. A difference is a fault the live switch leaves: a
   measured box, a cached style or face that kept its old value.
4. A screenshot gate that switches screens in place proves the same with
   its guard ([design-before-build.md](design-before-build.md#a-screenshot-gate-launches-the-app-once)).

**Check.** `.practices/bin/check-shots --skip-top PX fresh/ live/` lists
every region that differs (`7×21 px differ at 636,1766`) and fails on
any; `--skip-top` leaves out the status bar's clock. It reads PNGs from
any platform. Shooting the screens is the project's own walk.

## A change of place moves, in the direction of travel

**What.** When the app goes somewhere else, the motion says where: a
deeper screen slides in from the trailing edge and going back slides it
out; a step slides the way the person is going; a sheet rises from the
bottom; a menu grows from the control that opened it. Tabs still switch
at once, as each platform's own tab bars do, and a selection inside a
screen switches at once too ([visual-craft.md](visual-craft.md#a-selection-switches-at-once)).
With reduced motion, the move becomes a short cross-fade. Interface
motion is short: under about 300 ms ([Interface transitions stay under about 300 ms](#interface-transitions-stay-under-about-300-ms)).

**Why.** On 4 Dec 2026 the owner, building a new iPhone app (Scops),
found it boring: every screen change was a hard cut. It had 7 lines of
animation in 127 Swift files, and its root view swapped screens with
`if let page … else` and `switch page { … }` on a state set with no
animation. The platform's own navigation (`NavigationStack`, sheets)
would have moved by itself; a hand-written switch on state gets nothing,
and it's the simpler thing to write. Shrike, which navigates with the
platform's stacks and sheets, had none.

**Apply.**
- **SwiftUI:** prefer `NavigationStack`, `.sheet` and `TabView`. A view
  that swaps screens on its own state animates the change where it's set,
  `withAnimation(reduceMotion ? nil : .snappy) { page = .calendar }`,
  and gives each swapped view its edge:
  `.transition(reduceMotion ? .opacity : .move(edge: .trailing))`.
- **Compose:** `AnimatedContent` with a slide in the direction of travel,
  or the Navigation library's enter and exit transitions.
- **React Native:** the navigator's native stack; a hand-swapped screen
  uses `Animated` or Reanimated's layout animations.
- **Web:** the View Transitions API (`document.startViewTransition`), or
  a CSS transform transition; `prefers-reduced-motion` turns it into a
  fade.
- **GPUI:** animate the pane's offset with `with_animation`; a cut is the
  default.
- A cut on purpose (a lock screen that replaces the whole app) is marked
  `// practices-allow motion: <the reason>`.

**Check.** `check-motion` (place) reads the Swift files: a `switch` or an
`if let` on a place state (`page`, `screen`, `route`, `step`,
`destination`, or a name ending in one; `MOTION_PLACES` adds the app's
own) inside a view, whose change nothing animates: no `withAnimation`
around an assignment of it in any file, no `.animation(_:value:)` on it,
no transition on the swapped views. Compose, React Native, the web and
GPUI aren't read yet. Whether the direction is right is review.

## A change you can see moves

**What.** What appears, leaves, or changes its tone, size or place when
a state flips takes a short animation from where it was; nothing swaps
in one frame. Something that comes or goes fades, and folds if it held
room, so nothing below jumps. A tone or a shadow fades between its two
values. A thing replaced in place fades into what replaces it, at its
height. Interface motion stays short and eased out
([under about 300 ms](#interface-transitions-stay-under-about-300-ms),
[fast then soft](#motion-starts-fast-and-lands-soft)). A selection, a
press, text you type, a live value and a theme switch change at once.
With reduced motion, a fade, or nothing.

**Why.** On 11 Dec 2026 the owner of Jay, a GPUI terminal app, found
five changes in one day that swapped in a frame: a lifted row's tone, a
pressed Done button, a row marked done, a closed section, and a row
dropped into a folded group. Each was found by eye in a walk, and each
cost a build and a second walk to fix with a 200 to 280 ms fade or fold.
The design named what happened, never how it moved, so the code did the
simplest thing: it cut.

**Apply.**
- **What moves, and how.**
  - Comes or goes: fade, and fold its height, padding and the list's gap
    together (200 ms).
  - Replaced in place: the old fades out as the new fades in (200 ms).
  - Lifted or set down: its tone and shadow fade (about 200 ms).
  - A menu: fades in (150 ms), out (100 ms), and grows from its control.
  - An action's own moment (a Done button filling): up to 280 ms.
- **The fine details.**
  - A tween starts from where the value is now, never from its rest, so
    a change of mind turns it around mid-way.
  - What leaves stays drawn until its fade ends; take it out of the
    model after, or draw its ghost from what you kept.
  - A height that eases clips its content at the closing edge.
  - A count changes when what it counts lands, not before.
  - The frame keeps redrawing while anything moves, and stops after.
- **GPUI:** keep a tween per moving value (a `Tween` with `toward`, or
  `with_animation`), read it in render (`.opacity(t.value(now))`,
  `.h(px(full * t.value(now)))`), and run a ticker while it moves. A
  style written `.bg(if lifted { a } else { b })` is a cut.
- **SwiftUI:** set the flag in `withAnimation(.snappy)`, or put
  `.animation(.snappy, value: flag)` on the view; a view under `if flag`
  gets `.transition(.opacity)` or a move from its edge.
- **React Native:** Reanimated's `entering` and `exiting` on what comes
  and goes, `withTiming` in `useAnimatedStyle` for a look, or
  `LayoutAnimation.configureNext` before the state changes.
- **Web:** a CSS `transition` on the property, `@starting-style` for
  what enters, or the View Transitions API.
- An instant change on purpose (a caret, a jump you asked for) is marked
  `// practices-allow pop: <the reason>`.

**Check.** `check-motion` (pop) reads source files. In Rust with GPUI (a
`.rs` file with a `gpui::` path): a style switched by `if` or `match`, or
set in `.when(cond, …)`, and a child shown by `.when`, unless its value
comes from a tween. It recognises braced `.when` bodies for common
disclosure and switch flags, and directional SVG swaps in `.path()`
or a local passed to it. Try opening, closing and reversing the fold.
Keep the content mounted until closed. Rotate one arrow with the fold.
Press the row and its switch separately. A spring in source cannot
prove which action fired or where the knob landed. Check those in the
running window, with normal and reduced motion.
It also checks direct styles in `.hover` and
`.group_hover`. In SwiftUI: a view shown by `if` on a Bool `@State`
or `@Binding` with no `.transition`, and a look switched by `flag ? a :
b`, unless the flag is animated where it's set (in any file) or followed
by `.animation(_:value:)`. In React Native and React: an element shown by
`{flag && <…>}` and a style switched on a `useState` flag, unless it
animates its own entry or the file uses `LayoutAnimation` or
`AnimatePresence`. A selection, a press, the theme and a bare call (the
platform's) are left alone. A change made by the drawing's structure (an
element drawn in another layer, a list that drops a row) can't be read
in code; it shows in the frames.

In Compose, `if (open) { Text(...) }` cuts straight to the new state.
Use `AnimatedVisibility(visible = open)` and drive a conditional
background with `animateColorAsState`. In CSS, give `.row` a
`transition: background-color 160ms ease-out` for `.row:hover`.
The checker pairs common state classes with their resting selectors
in the same file. Review inherited transitions and complex selectors.
Lint, the agent hook and pre-commit run `check-motion`.

When `docs/design/motion.toml` exists, Python 3.11 or newer reads
its `[[change]]` entries. `status = "pops"` reports the part, change,
intended pattern and reduced form. `moves` and `at-once` pass.
Use window tests to verify those claims. A changed label cannot prove
the view actually moved. Jay’s Rust alone missed seven recorded jumps.

- `check-ui` (pop) presses up to 16 controls with motion allowed.
  When the widest layout offers more disclosures than the phone preview,
  it tries up to four more there. It compares every element before the press, two frames
  after it and once it settles. An element that already looks final two
  frames in, with nothing animating it or anything around it, appeared,
  vanished or changed its look in one frame. It skips fields, selections and links that leave the page in this sample.
  It also tries eligible menu triggers beyond the limit. Separately, it
  checks up to four linked actions: inactive tabs with `aria-controls`
  and `aria-current` controls beside a disclosure. The look of the pressed
  control, and of everything that holds it, is left alone. A deliberate one is marked `data-allow="pop: <reason>"`.
- `check-ui` (lifecycle) samples switches, checkboxes, `summary` and
  `aria-expanded` controls without `aria-haspopup`, independently of those 16 presses.
  The edit hook, Stop and pre-commit run it. It tries a family once
  per board, grouped by role, tag, class, ID, handler and data keys.
  It interrupts at half time, then completes both directions with
  normal and reduced motion. It checks recognised knob offsets, track
  fills, row selection and fold heights. It presses a separate row
  target where it can identify one. A label can toggle its own input.
  A document transition can cover the switch. When the root covers
  its unchanged position halfway through, the checker presses again.
  A click received by the root fails. Keep the live control reachable.
  A deliberate exception needs `data-allow="lifecycle: <reason>"`.
  Completed means exercised, not passed. Read the findings too.
  Add walks for missing states, asynchronous decisions and custom
  drawings. A native window still needs its own test.
- Watch the outgoing row too. Jay kept its old fill until cleanup.
  Fade that fill as the new row opens. The browser check catches a large
  alpha change on a moving element without a background tween. It also
  points at up to six visible hover styles per sampled layout in both
  themes. A foreground or background that cuts, a moving target or
  newly unreadable text fails. Check inside the open menu too.
- Watch the controls inside the fold. In Jay, a checkbox could jump
  when the folding class came off even though its label stayed still.
  `check-ui` samples controls inside height, max-height, block-size and
  grid row animations. It measures each box relative to its moving row.
  After three stable samples inside the row, a lasting shift or resize
  over half a CSS pixel at cleanup fails. Keep the final padding and
  alignment during the fold. Remove only the temporary clipping.
  Review the painted marks at 1× and 2×: the box can stay still while
  the drawing changes.
- A GPUI app logs its pops in a debug build
  ([rust/gpui.md](../rust/gpui.md#a-pop-watcher-in-debug-builds)).
- SwiftUI and React Native have no watcher yet
  ([ROADMAP.md](../ROADMAP.md)).

Whether the motion fits is review.

## A proposal is tried in use

**What.** Replay the interaction that proves two views agree. Name the
visible result and the control that must stay still.

**Why.** Jay’s Claude settings appeared beneath another plan. Crake
reported an open panel while its picture still showed it folded.

**Apply.** Start in the middle of a task. Open a row. Check the
details directly beneath it and the matching sidebar highlight.
Switch to an identically named row in another group. Go back. Preserve
the draft, focus and scroll. Try an incoming request during that walk.
Check the notice opens that exact request and answering retires it everywhere.

**Check.** `check-ui` (disclosure) catches an expanded `aria-controls`
panel below another sibling disclosure. It excludes popovers and tabs.
`linked` checks selected tabs, offscreen answers and separate sibling
controls for opening a group versus navigating to it. An inert panel
still paints while closing. Do not equate loss of input with disappearance.
If a disclosure removes a node, `pop` replays the press when its old
box fits the viewport. It compares that box before and at the start
of the fold. A new node with identical pixels can replace it.
`check-ui` runs [declared steps](../guides/how-it-works.md#try-a-board-in-use)
in both motion modes after edits, at Stop and before commit.
Use `same` for the event ID, `remember` and `restore` for the return,
`inView` for the reached result and `paint` for the actual picture.
Try pointer and keyboard,
reverse a fold midway and compare the last two frames at 1× and 2×.
Watch the ± buttons and checkboxes, not just the labels. Whether the
placement explains ownership stays a review question.

For a long list, [reverse twice](../templates/reversal.walk.example)
by pointer and keyboard. Measure the next row at the interruption
and immediately after the new press. Keep the text at its natural
height while the list closes. Submit before cleanup and check the
receipt again once settled. In a [chart](../templates/history.walk.example),
keep the pointer over one mark while stepping to another by keyboard.
The selected event owns the details until the pointer moves again.

For [switching highlights](../templates/highlight.walk.example), compare
the selection and the fading fills independently. Check the old fill
starts changing immediately and the last tone survives cleanup.
For an [interrupted answer](../templates/interrupt.walk.example), check
the evidence, recipient and number of enabled replies after each press.
A correct final state can hide a clipped line or the previous question.

## The answer follows the request

**What.** A reply, preview or later completion affects only the item
it belonged to. Keep the person's place until they choose to leave.

**Why.** Jay announced C but opened A. Working code in Crake's reduced
motion mock left the rejected digits and Continue enabled. A helpdesk
preview remembered a previous request to reveal private names
(owner reviews, 14 Dec 2026).

**Apply.** Deliver C while two questions wait. Inspect its evidence
before answering. Deliver D during the reply. Count both surfaces and
check Later stays available. Park two drafts, reorder and return.
Simulate failed delivery, expiry, retry, cancellation and late success.
One decision retires the question everywhere. Dismissal alone doesn't.
For a rejected code, clear the field and disable Continue before retry.
Test a second Return. Clear stale readings without implying zero traffic.

**Check.** `check-ui` (walk, after edits, at Stop and before commit)
replays [declared journeys](../guides/how-it-works.md#try-a-board-in-use).
Compare identity, focus, order, submitted values, counts and exclusions.
Test clipboard success, rejection and a changed preview during the write.
Use synthetic accounts and a sample clock. A native integration test
must prove the actual recipient, platform action and time policy.

## Motion starts fast and lands soft

**What.** Interface motion eases out or springs: it leaves at speed and
slows into place, as a thrown thing comes to rest. A linear curve starts
and stops at full speed, and reads as a machine. Linear is kept for
continuous motion: a spinner, a progress bar, a ticker. An ease-in, slow
to start, suits only something leaving.

**Why.** On 4 Dec 2026 the owner chose this rule from a UI video:
animations "are not meant to be linear but … start fast and ease out".
The same day an earlier iOS app of his, with no transitions at all, was
found "boring" ([A change of place moves](#a-change-of-place-moves-in-the-direction-of-travel)).
Once motion is added, its curve decides whether it feels alive. Nothing
checked the curve: on an iOS app's clone, check-motion found two linear
curves, a shake and a 40-second ticker, both continuous and unmarked.

**Apply.**
- **SwiftUI:** `.snappy`, `.smooth`, `.spring(…)`, or
  `.easeOut(duration: 0.25)`. A spinner:
  `.linear(duration: 1).repeatForever(autoreverses: false)`.
- **UIKit:** a spring (`usingSpringWithDamping:`) or `.curveEaseOut`.
- **Compose:** `spring()`, or `tween(easing = FastOutSlowInEasing)`;
  `LinearOutSlowInEasing` for what enters. A spinner:
  `infiniteRepeatable(tween(1000, easing = LinearEasing))`.
- **React Native:** `Animated.spring`, `withSpring`, or
  `Easing.out(Easing.cubic)`. A spinner inside `Animated.loop` or
  `withRepeat`.
- **Web:** `ease-out` or `cubic-bezier(0.2, 0, 0, 1)`; a spring as CSS
  `linear(…)` stops. A spinner: `animation: spin 1s linear infinite`.
- Continuous motion that doesn't repeat (a ticker that scrolls once for
  40 s, a progress bar's fill) is marked on its line or the line above:
  `// practices-allow continuous: <what runs>`. The mark also excuses its
  length ([Interface transitions stay under about 300 ms](#interface-transitions-stay-under-about-300-ms)).
  Another deliberate linear: `// practices-allow ease: <the reason>`.

**Check.** `check-motion` (ease) reads the Swift files (`MOTION_FILES`)
and the Kotlin, TypeScript, JavaScript and CSS files
(`MOTION_OTHER_FILES`). It finds SwiftUI's `.linear` in `withAnimation`
or `.animation`, UIKit's `.curveLinear`, Compose's `LinearEasing`, React
Native's `Easing.linear` and LayoutAnimation's linear preset,
`element.animate(…, {easing: "linear"})`, and a CSS transition or
animation timed `linear` (CSS `linear(…)` stops are a curve, and pass).
A repeated animation is continuous, and left alone: `repeatForever` or
`repeatCount`, `infiniteRepeatable` or `repeatable`, `Animated.loop` or
`withRepeat`, a CSS animation that runs more than once, and a spec kept
in a name the same file passes to one of them
(`const spin = Animated.timing(…); Animated.loop(spin)`). A curve kept in a
constant, the curves of `phaseAnimator`, `keyframeAnimator` and
Core Animation, and an ease-in on something entering are review.

## Nothing enters from scale 0

**What.** A view that enters starts at about 0.97 of its size, fading
in, and settles at full size. It never grows out of a point: from scale
0 it flies in from nowhere, and its words can't be read for most of the
move. A view that leaves may shrink the same small step.

**Why.** On 4 Dec 2026 the owner chose this rule from the same UI video:
"about 0.97 and a fade", after an earlier iOS app of his with no
transitions was found "boring". SwiftUI's `.transition(.scale)` and
Compose's `scaleIn()` both start at 0 when given no scale, so the
shortest code is the wrong one. On an iOS app's clone, two chip lists
entered from 0 and an onboarding view from 0.8.

**Apply.**
- **SwiftUI:** `.transition(.scale(scale: 0.97).combined(with: .opacity))`.
- **Compose:** `scaleIn(initialScale = 0.97f) + fadeIn()`.
- **React Native:** Reanimated's `FadeIn`, or an entering animation from
  0.97; never `ZoomIn`, which starts at 0.
- **Web:** `@keyframes enter { from { transform: scale(0.97); opacity: 0 } }`,
  or the same in `@starting-style`.
- A burst on purpose (a badge that pops, a celebration) is marked on its
  line or the line above: `// practices-allow enter: <the reason>`.

**Check.** `check-motion` (enter) finds a start under 0.9 of full size
(a fixed limit of the check, not a setting: room for a deliberate 0.92
below the 0.97 aimed at):
SwiftUI's `.transition(.scale)` (0) or `.scale(scale:)` under 0.9, the
insertion only when it is asymmetric, and a `.scaleEffect(x ? 1 : 0)`;
Compose's `scaleIn()` with no `initialScale` (0) or one under 0.9;
Reanimated's `entering={ZoomIn…}`; CSS `scale()` under 0.9 in a
keyframe's `from` or `0%` or in `@starting-style`, and a rule with a
transition that rests at a uniform `scale(0)`. Keyframes an animation
repeats (a loader's bouncing dots, a pulse ring) aren't an entry, and a
`scaleX(0)` at rest draws a line across (an underline, a fill), so both
pass. A scale kept in a constant or a state isn't read; whether a fade goes with it is review.

## Interface transitions stay under about 300 ms

**What.** A transition between two states of the interface takes 300 ms
or less; most take 150 to 250 ms. Longer, and the person waits on the
interface. Continuous motion (a spinner, a ticker, an idle loop) isn't a
transition, and a spring is judged by how it feels, not its settling time.

**Why.** On 4 Dec 2026 the owner chose this rule from the same UI video,
after an earlier iOS app of his with no transitions was found "boring";
motion added to fix that must not make the app slow. The place rule
already said "under about 300 ms", and nothing measured it. On an iOS
app's clone, four of its website's transitions took 350 to 550 ms.

**Apply.**
- Write 0.15 to 0.3 s. A longer move takes a spring, which reads as fast
  because it starts fast.
- **SwiftUI:** `.easeOut(duration: 0.25)`, `.snappy`. **Compose:**
  `tween(250)` or `spring()`. **React Native:** `duration: 250`, or
  `withSpring`. **Web:** `transition: opacity 200ms ease-out`.
- A longer one on purpose (a website's first reveal, a celebration) is
  marked on its line or the line above:
  `// practices-allow duration: <the reason>`. Continuous motion that
  doesn't repeat: `// practices-allow continuous: <what runs>`
  ([Motion starts fast and lands soft](#motion-starts-fast-and-lands-soft)).

**Check.** `check-motion` (duration) finds a written duration over 300 ms
(a fixed limit of the check, not a setting: the place rule's "under about
300 ms"; Compose's default tween and Material's standard transition are
300 ms too). It reads
SwiftUI's timed curves in `withAnimation` and `.animation`
(`.easeOut(duration:)`, `.timingCurve(…, duration:)`), UIKit's
`withDuration:`, Compose's `tween` and `keyframes`, React Native's
`Animated.timing`, `withTiming` and `LayoutAnimation.create`,
Reanimated's `.duration()`, `element.animate`'s `duration`, and a CSS
transition's or animation's duration (not its delay). Repeated motion is
left out, as for the curve. Springs, a duration kept in a constant,
SwiftUI's unwritten 0.35 s, `phaseAnimator` and `keyframeAnimator`
aren't read; whether a marked long one earns its time is review.

## A press answers in the same frame

**What.** A pressed control looks pressed in the frame the finger lands:
a darker fill, a small squeeze. Its pressed look may ease in over 150 ms
at most, and never waits. The release may take longer. A press that
starts slow work also shows that work
([A press answers at once](feedback.md#a-press-answers-at-once)).

**Why.** On 4 Dec 2026 the owner chose this rule from the same UI video,
after an earlier iOS app of his with no transitions was found "boring":
motion must never cost the response. A pressed look that waits or eases
in slowly trails the finger, and the press feels missed. An iOS app's two
button styles answer in 80 and 90 ms with no delay; the check keeps them
so.

**Apply.**
- **SwiftUI:** in a `ButtonStyle`,
  `.animation(.easeOut(duration: 0.1), value: configuration.isPressed)`,
  or a spring; never a `.delay`.
- **Compose:** `animateFloatAsState(if (pressed) 0.96f else 1f, spring())`,
  or `tween(100)`, from `collectIsPressedAsState()`.
- **Web:** an `:active` style whose element's transition is 150 ms or
  less.
- **React Native:** Pressable's `style={({ pressed }) => …}`, which
  answers at once.
- A slow press look on purpose is marked on its line or the line above:
  `// practices-allow press: <the reason>`.

**Check.** `check-motion` (press) reads Swift and Compose. In Swift: an
`.animation(_:value:)` on a press state (`configuration.isPressed`, a
name bound to it, `isPressed`, `pressed`) with a `.delay` or a timed
curve over 150 ms (a fixed limit of the check, not a setting; a curve with
no duration written is SwiftUI's 0.35 s). In Compose: an `animate*AsState` that reads a
`collectIsPressedAsState()` value through a `tween` over 150 ms or with
a `delayMillis`. CSS `:active`, React Native's Pressable and a press
read through a gesture under another name aren't read: review.

## A tap outside a field ends typing

**What.** A tap anywhere outside the text field in use ends typing: the
ring, the cursor and the keyboard go. A tap on a button does its work
too, with the one press.

**Why.** On 1 Dec 2026 a beta's first step kept its name field
highlighted whatever was tapped beside it. The keyboard covered half the
step, and only its return key closed it. SwiftUI's `TextField` does this
by itself, so every field in the app had it.

**Apply.** Once for the whole app, so no field is forgotten. Moving from
one field to another keeps the keyboard. A UI test for each field: type,
tap the screen's picture or title, and the keyboard is gone with the
text kept.
- iOS (UIKit, SwiftUI): add a `UITapGestureRecognizer` to the window,
  `cancelsTouchesInView = false`, recognized beside every other, which
  calls `endEditing(true)`. Leave out touches in a text field.

**Check.** `check-views` (tap) finds a `TextField`, `SecureField` or
`TextEditor` in Swift where nothing ends typing. Either the project has
that recognizer, or the field's own file has an `.onTapGesture` that sets
its `@FocusState` to false or nil. Mark a field that stays on purpose:
`// practices-allow tap: <the reason>`. It runs in lint, claude-hook and
pre-commit. Whether the tap reaches the recognizer is the UI test's.
React Native and the web aren't read yet ([ROADMAP.md](../ROADMAP.md)).

## A cold-start tap is queued, not lost

**What.** A notification or link that launches the app is held until
navigation is ready, then handled.

**Why.** On a cold start, the tap arrives before the navigator exists.
Handled at once, it is lost, and the app opens on its home screen. Obálka
queues it.

**Apply.** A router that queues the first intent and replays it when the
navigator reports ready. A desktop app opened by a file or a link holds
it the same way.

**Check.** Kill the app, tap a notification: the right screen opens. No
script checks it.

## The first screen never waits on the network

**What.** What the app shows at launch comes from what is on the device.
Results from the network arrive later and update the screen. Every
network wait has a deadline, and its end says so in words.

**Why.** The owner, 25 Nov 2026, after an app's home screen stayed on
its placeholder in an elevator with almost no signal: "this should
generally not happen in any application so should be a rule and check".
That app turned out not to wait on the network at launch; its page came
from another process ([feedback.md](feedback.md#a-placeholder-ends)).
So this rule comes from the owner's request, not from a network bug. A
device often says it is online when almost nothing gets through: in a
lift, on a train, on hotel Wi-Fi behind a sign-in page.

**Apply.**
1. Draw the first screen from the device's own store. Load the network
   result after it, and show it when it arrives.
2. Give every request a timeout of a few seconds, not the system's
   minute. Purchases, accounts and sync wait in the background.
3. Honour a launch argument that starts the app offline: every request
   of the app's own fails at once.
4. A UI test launches with it and asserts the first screen's content.

**Check.** `check-ui-tests` (iOS only) fails when no UI test launches the
app offline: no Swift UI test file matches `UITEST_OFFLINE` (by default
any launch argument ending in `Offline`, such as `"-AcmeOffline"`). It
runs in lint, claude-hook and pre-commit. That the app really stubs its
networking, and that the test asserts the first screen, is review.
