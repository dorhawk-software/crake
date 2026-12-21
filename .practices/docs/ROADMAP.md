# Roadmap

What's built, what comes next, and what the docs promise that isn't built
yet. Each later phase starts when a second project needs it, so every
practice has two users before it's called shared. Crake (public,
[github.com/dorhawk-software/crake](https://github.com/dorhawk-software/crake))
is the source of everything Rust here; its commit links are in each doc.

## Target 1.41.0: close interaction review gaps (owner, 15 Dec 2026)

- [ ] Share a native GPUI interaction harness. Let each app open its
  windows with sample data. Discover testable controls, drive a clock
  and compare bounds, clipping, opacity and colour through reversal.
  Prove it against Jay's Done fold and Crake's tunnel switch.
- [ ] Explore browser controls as they appear. Record pointer, keyboard,
  disabled and interrupted states. Show why samples are equivalent.
  Fail on lost coverage. Run changed journeys in hooks and a full sweep
  before release. Start with Jay's 43 incomplete samples.
- [ ] Try visual critique on screenshots and motion sequences. Compare
  hierarchy, proportions, identity, illustrations and motion across
  related controls. Cache by rendered content and measure model costs.
  Return concrete observations to the agent. Leave taste to the owner.
- [ ] Turn owner findings into regressions. Record why each escaped,
  choose a source check, journey, visual critique or owner review,
  and demonstrate the gap with a failing example where measurable.

## 1.40.0: what the 1.39.0 upgrade missed (15 Dec 2026)

- [x] Surface text-only states for illustration review on existing
  boards and pages. `tests/run illustration-review` checks five prompts,
  a hidden state, an existing picture and a reason to keep words alone.
- [x] Recognise GPUI disclosure blocks and arrow swaps. `tests/run
  native-fold` checks both arrow forms, a jumping knob and a spring.
  Crake went from 25 hover findings to 29 motion candidates, including
  Traffic's address rows and IPsec's Advanced section.
- [x] Prove one native case in each project. Crake's `switch_frames`
  tests check a press beside the switch, one request, knob bounds and
  track fill. Jay's `pops::reversal` tests measure Done's height.
  Both exercise reversal, resting frames and reduced motion.
- [x] Sample switch, checkbox and disclosure families outside the press
  budget. `tests/run lifecycle` plants a stuck checkbox, coupled row,
  snapping track and knob, and a fold that cannot reverse.
- [x] Count completed cycles, reduced-only cycles and row presses.
  Report skipped and incomplete samples even on a passing audit.
- [x] Wait for the paused hover to paint before taking paired crops.
  `tests/run control-ink` checks both the moving ground and a bad inset.
- [x] Recheck Crake's boards. Its tray mock jumps the knob and track,
  despite the native panel passing. The sign-in error merits an
  illustration review. Seven system pickers remain in the proposals.
- [x] Confirm a swallowed second press during a document transition.
  At 375 px in Crake's tray proposal, the first press reaches the
  switch. The second hits the document root. Reduced motion works.
  `tests/run lifecycle` plants this. Other incomplete cycles need walks.
- [x] Check the visible composite in a comparison slider. The ten
  artwork warnings on Jay's round 21 came from matching copies.
  `tests/run artwork:` keeps the masked bird and missing badge failing.

## Phase 1: the gate (built)

- [x] Common docs: [commits](common/commits.md), [privacy](common/privacy-public-repos.md),
  [CLAUDE.md](common/claude-md.md), [not-now](common/not-now.md),
  [changelog](common/changelog.md), [releases](common/releases.md),
  [testing](common/testing.md), [CI and caching](common/ci-caching.md),
  [agent working rules](common/agent-working-rules.md)
- [x] UI docs: [design before build](ui/design-before-build.md),
  [window buttons](ui/window-buttons.md),
  [keyboard shortcuts](ui/keyboard-shortcuts.md),
  [an identity pass](ui/identity-pass.md), [visual craft](ui/visual-craft.md),
  [dates, times and numbers](ui/pickers.md), [consent](ui/consent.md),
  [feedback while it works](ui/feedback.md)
- [x] Rust docs: [conventions](rust/conventions.md), [lints](rust/lints.md),
  [coverage](rust/coverage.md), [GPUI](rust/gpui.md)
- [x] Templates: lints, clippy, deny (GPL and closed-source lists), toolchain,
  Dependabot, Claude settings
- [x] The kit: lint, check-size (with the shrinking allowlist),
  check-private (fails closed), check-unsafe, check-coverage (floors per
  OS, never lowered, skips counted), check-commit-msg, install-hooks,
  claude-hook, disk-guard, prune-caches, sweep-target; `bin/install`
- [x] check-gpui-clip: in a GPUI app, no element both rounded and clipped
  in one builder chain (1.9.0)
- [ ] check-gpui-clip follows an element built over several statements
  through a variable (`let mut r = div()…; r = r.overflow_hidden()`), and
  one rounded in a helper and clipped by its caller
- [x] Tests of the kit (`tests/run`), under bash 3.2 on macOS
- [x] Guides: [how it works](guides/how-it-works.md),
  [adopt in a Rust project](guides/adopt-in-a-rust-project.md),
  [start a new project](guides/start-a-new-project.md) (any language),
  [start a Rust project](guides/start-a-rust-project.md),
  [fold in a project](guides/fold-in-a-project.md)
- [x] [Example workspace](examples/rust-workspace/)
- [x] Composite actions `rust-setup`, `rust-lint`, `rust-coverage`,
  `prune-caches`; reusable workflows `rust-ci.yml`, `rust-advisories.yml`,
  `rust-toolchain-bump.yml`; the update workflow (pulled by each project, `practices-update.yml`)
- [x] The Claude Code plugin's skills
- [x] Crake switched to the kit, then the `v1` tag (Crake on 1.33.0 and
  its gate passing, 6 Dec 2026; its CI before and after wasn't compared
  here)
- [x] tern adopts it ([the adopt guide](guides/adopt-in-a-rust-project.md);
  found adopting it: 1.1.0 and 1.2.0)

## Phase 2: releases

- **What:** the release script (green CI first, tags exactly the commit CI
  passed, resumable, dry run first) and the release notes script, with the
  version files as a setting; a `release-gate` workflow (a dated changelog
  section, versions that agree, a tagged commit that passed CI); a
  rehearsal on `workflow_dispatch`; publishing with SHA256SUMS; deleting the
  run's artifacts once published. CI checks that a `Cargo.lock` change
  touches Unreleased, and that released sections never change.
- **From Crake:** `scripts/release.sh`, `scripts/release-notes.sh`,
  `.github/workflows/release.yml`.
- **Starts when:** tern's first release.

## Phase 3: Linux packages

- **What:** `build-deb` on the oldest supported Ubuntu (one .deb for every
  Ubuntu and Debian), the .rpm repacked from the same tree, a PKGBUILD
  (`!lto`) and AUR publishing, Nix with GPUI's runtime libraries on the
  rpath and a dependency layer without the version (no rebuild per
  release), publishing to the shared apt/dnf repository, and an AppStream
  metainfo file (Crake lacks one).
- **From Crake:** `scripts/build-deb.sh`, `build-rpm.sh`, `packaging/arch/`,
  `packaging/nix/`, `scripts/nix-deps-check.sh`.
- **Starts when:** tern ships to people.

## Phase 4: the GPUI kit

- **What:** a journey kit (`until`, `click`, `settle`, `type_into`) and an
  app `start(cx, Setup)` that tests can drive; `.test_support()` rules;
  demo and show switches parsed by one enum that rejects unknown values;
  capturing a window without flashing the screen; real GPUI windows on
  Xvfb in CI.
- **From Crake:** `journey_kit.rs`, `test_app.rs`, `scripts/xwin.py`,
  `scripts/x11-test.sh`.
- **Starts when:** tern writes its journey suite. Possibly upstream, into
  gpui-kit's test module.

## Phase 5: crates

- **What:**
  - `lint-literals`, the magic-number linter, published: a config file for
    the free numbers and the layout calls (a GPUI preset for
    `px`/`rgb`/`rgba`), workspace discovery through `cargo metadata`.
  - A size check built on `syn` (the test module found by parsing, not by an
    awk pattern), in the same tool.
  - A changelog crate: the parser, the What's new notice, the daily
    `versions.json` update check that stays quiet where a package manager
    owns the install.
- **From Crake:** `crates/lint-literals`, `crates/crake/src/whats_new/`,
  `crates/crake/src/versions.rs`.
- **Starts when:** phase 1 is stable in two projects.

## Phase 6: Windows and macOS

- **What:** `crt-static` and a check that no program needs `VCRUNTIME140.dll`;
  clippy for other systems from Linux; `macos-sign-notarize`; a Homebrew
  cask workflow; the weekly update bot (a pull request, or an issue when
  the update can't apply).
- **From Crake:** `.cargo/config.toml`, `scripts/windows-check.sh`,
  `scripts/macos-signing.sh`, `.github/workflows/gpui.yml`, `release.yml`.
- **Starts when:** tern ships for macOS (signing) and, later, Windows (once
  a self-hosted runner exists).

## Phase 7: other languages

- **`typescript/` and `mobile/`, from Obálka** (React Native): folded in
  with [the same method](guides/fold-in-a-project.md), started 2026-11-12
  ([FROM-OBALKA.md](FROM-OBALKA.md)).
  - [x] Docs: [typescript/](typescript/), [mobile/](mobile/),
    [gates](common/gates.md), [crash reports](common/crash-reports.md),
    and new sections in testing, commits, CLAUDE.md and design before
    build.
  - [x] The kit's gate in a project with a package.json: tsc, the npm
    scripts in `NPM_CHECKS`, the tests on commit, file sizes (1.3.0).
  - [ ] A "start a TypeScript project" guide, like the Rust one.
  - [x] A reusable CI workflow for TypeScript: `practices-ci.yml`, for any
    stack but Rust (4 Dec 2026).
  - [ ] Actions `ts-setup` and `ts-lint`, if a project needs them apart
    from `practices-ci.yml`.
  - [ ] The changelog check (two languages, store limits, checked after
    folding) as a shared tool, filling phase 2's changelog check.
  - [ ] A reusable mobile release workflow: verify, iOS and Android
    builds, the signing keychain, store uploads, the artefact check.
  - [ ] The secret scan with its canary as a composite action.
  - [ ] Obálka's own fixes from the audit (its not-now list): the release
    script's push check and rehearsal, actions pinned by commit, the
    canary on the scan's own binary, CI running the changelog check,
    coverage floors, the size allowlist worked down.
- **`web/`, from the dorhawk.software website:** conventions, deploy,
  templates.
- **`ui/`, more pages:** tern's design canvas rules (an agreed design only,
  captures of the built app, every screen checked in each language), and
  what Obálka and the website teach about UI.
- **`scripts/check-ui`, from Scops and the Windows-app runner:** the UI
  rules' geometry, measured. Scops' misses of 2026-11-15 (targets 2 px
  apart, buttons in the home indicator, a halo 4 px from text, an
  off-centre line, two pickers of different sizes) and the runner's
  button sticking out of its panel were all geometry, and all invisible
  on a scaled-down board.
  - [x] One runner over every board, at each width, light and dark, from
    claude-hook (after edits, and before the turn ends), pre-commit and
    CI: contain, clip, align, gap, text-size, ring, shadow, halo, centre,
    state, icon, same-look, contrast (on the pixels behind the text).
    Each check has a planted fault in `tests/run`, and is broken once
    while it is added (1.6.0). ink: one hue per glyph (1.6.3). inset:
    what covers an edge takes room from the padding (1.6.5).
  - [x] Scops' round 2 (2026-11-16, 903 findings on 87 boards, then 0):
    both safe areas of a phone frame, labels on one line, the page behind
    an open sheet; inert pages and groups of pressed toggles understood;
    a halo measured to the text's ink; a button's accessible name read;
    fixed-width boards at their own width and boards without dark rules
    in one theme (348 renders where 87 would do); Chrome's first page
    opened or retried, and `--no-sandbox` for root (1.7.0).
  - [x] `check-copy`: each language's grammar by its own rules file (cs,
    en, es, and a project's own), copy that names no language or a
    language without rules as findings, one wording per `data-fact`
    across the boards; the button words `outcome` refuses moved into the
    same files (1.7.0).
  - [x] Feedback while it works, from the Windows-app runner (2026-11-18:
    a still egg for minutes of work, and an Open button that gave no sign
    for 10 to 30 s): busy, a control marked `aria-busy="true"` disabled,
    without a pointer cursor, its words ending in "…"; working, something
    in it moving with motion allowed; motion, nothing looping with
    reduced motion (1.8.0).
  - [x] A resize never shows a squashed frame: squash, words drawn
    scaled out of their shape, now or by a `@keyframes` rule
    (1.8.0). A transition to a scaled state isn't read yet.
  - [x] One object, one drawing: object, every appearance of a
    `data-object` drawn with the same line weight in screen pixels, the
    same proportions and its corners scaled with it, across boards
    (1.30.0).
  - [ ] object, the rest: drawings from the same symbol (`<use href>`)
    read as one object without a `data-object`.
  - [ ] Motion with reduced motion, the rest: finite animations and
    transitions that still play, SVG `<animate>` loops, generic spinners.
  - [ ] `check-copy` reads a board as written: text a script writes at
    load isn't read. Read the rendered DOM where `check-ui` renders.
  - [ ] `check-copy` reads neighbouring inline elements (`<a>`, `<span>`)
    that CSS lays out as blocks or flex items as one run: a site footer's
    link list reads "u obrazovkyADHD" and "s kamarádyiPhone", so the
    grammar rules fire across two links and the baseline holds findings
    nobody can fix (an iOS app's site, 8 Dec 2026). A block tag already
    ends a run (copy-audit.mjs); an element laid out as a block should too.
  - [ ] A click-through test of a prototype: each `data-fact` first shown
    after the step that collects it (ui/design-before-build.md, "Every
    fact a screen uses was entered earlier").
  - [ ] The next checks, most value for least effort (the 2026-11-15
    audit, [ENFORCEMENT.md](ENFORCEMENT.md)): font sizes off the
    project's type scale; a border census (borders and inset rings that
    aren't focus or a checkbox, nested cards); leftover text (TODO,
    lorem, "Option A"); one shadow recipe per elevation and a declared
    light direction; a row partly covered by a drawing; one stroke cap
    and width per icon family; grain where the identity declares
    texture. Built since: spacing and radii off the scale (check-ui
    scale, 1.30.0) and the face that renders (check-ui fallback, 1.11.0).
  - [x] family: an icon font's glyph, a stock set's drawing by its name,
    and a glyph outside the family a board declares; git-ignored boards
    and pages measured too (1.23.0).
  - [ ] family, the rest: a stock drawing pasted as bare paths, found by
    its path data against the common sets' own.
  - [ ] The longest value: `data-max="512"` fills an element with that many
    characters before contain, clip and gap are measured
    (ui/visual-craft.md, "The longest value the code accepts").
  - [ ] Glance: elements marked `data-state="KEY=VALUE"` whose values
    differ are drawn with two differences, one not colour
    (ui/visual-craft.md, "Quieter is never less readable at a glance").
  - [ ] `actions/check-ui`: the gate in a project's CI, on macOS (boards
    that use the system's fonts render the same as on the designer's Mac).
  - [ ] `ui/frames/`: verified phone frames (iOS status bar and Dynamic
    Island, the lock screen with a Live Activity, Android's status bar
    with an ongoing notification), taken from the platforms' own kits.
- **Starts when:** Rust has settled (phase 1 proven in Crake and tern).

## Next, high priority: every version is semver, everywhere (the owner, 12 Dec 2026)

The owner marked it high priority: it comes before the other "Next" sections.

App Store Connect gives a new app's first version the name "1.0" by itself;
an iOS app's release pipeline made the app record and left it, while the
app, its tags and its changelog said 0.1.0. A sister app's first build was
"1.0" too, from xcodegen's default in each Info.plist. The owner: "we use
semver everywhere, it should be 1.0.0 … semver must be used for versioning
(general rule for all apps, native, web, mobile,...)".

- [x] The rule (common/releases.md, "Every version is semver"): a version
  is MAJOR.MINOR.PATCH (semver.org 2.0.0), build metadata only as `+N`
  (mobile/releases.md), in every place it is written: the tag (`vX.Y.Z`),
  the changelog's heading, the release commit, the manifest (Cargo.toml,
  package.json, `MARKETING_VERSION`, `versionName`, the bundle's
  `CFBundleShortVersionString`), the store's version record (App Store
  Connect, Google Play), the website and the about screen. Never "1.0",
  "v1" or a date. Native, web, mobile, libraries and the kit itself. A
  native placeholder is `0.0.0` (mobile/releases.md) (1.38.0).
- [x] check-version, in `lint` and on every commit: every version the
  project writes holds X.Y.Z, and `VERSION_FILES` agree; the commit-msg
  hook refuses a release subject that isn't `<Product> X.Y.Z`; a new
  pre-push hook refuses a tag named as a version that isn't `vX.Y.Z`,
  `vX.Y.Z+N` or a major alias `vN`.
  tests/run plants "1.0" in each kind of file (1.38.0).
- [x] The store's version record says the tag's version
  (mobile/releases.md): App Store Connect's version in preparation is
  renamed to the tag's X.Y.Z before the upload, Play's release name set
  in the upload; the rehearsal says it would (1.38.0, the rule and the
  API calls).
- [ ] The release script does it: phase 2's shared release script reads
  the store's record and renames it; until then each app's own release
  script does (ENFORCEMENT.md, todo).
- [ ] check-version reads a website's and an about screen's version, and
  knows a release that changes no changelog in a project without
  `VERSION_PRODUCT`.
- [x] adopt-practices lists every version the project writes, with where
  (`check-version --list`), and fixes the two-part ones in the same
  commit (1.38.0).

## Next: 1.30.2 (found adopting 1.30.1 in an iOS app, 4 Dec 2026)

Fixes before another project adopts 1.30.1:

- [x] The Dynamic Island rule measures the wrong edge. iOS clips an expanded
  island's content to a shape 12 pt inside the island, corners concentric
  (36 pt on an iPhone 18 Pro, iOS 27.2), measured from the pixels where a
  shipped island lost a lock's shackle, the last digit of "4/4" and a
  caption's first letter. `maxY <= 163` passed all three. The rule
  (mobile/devices.md), the board check and the test template measure every
  element's corners against that shape.
- [x] A ratchet for check-views (`.practices/views-baseline`, ratchet.py):
  without one, adopting the kit in an existing app blocks every commit ("A
  ratchet for a rule you can't meet yet").
- [ ] The same for check-warnings, check-ui-tests and check-surface. Their
  findings aren't counts per file: check-warnings has WARNINGS_OFF per
  stack, check-ui-tests UITEST_STATES_BASELINE for its states, and
  check-surface's one finding is a run of the tests. Each needs its own
  deferral line (a setting with a reason, and a date) rather than a count.
- [x] check-scale's baseline counts per file only, so concentric findings
  were held silently as "scale". Count per rule, and print the held line on
  every run, as check-ui does. Done with ratchet.py, shared by the Python
  checks; an old baseline is refused until it is written again.
- [x] check-surface hashes a build folder ("Unable to hash Core/.build/debug").
  The hook's surface gate read lib.sh's `drawn_files` (every file, the
  ignored ones too) instead of `SURFACE_FILES`; it hashes files only now,
  sorted, so a `git add` no longer changes the stamp.
- [x] check-cutoff's fix message names `build/` and a placeholder variable.
  The message is check-ui-tests'; it names the project's own variable and
  language, and the scratch place.
- [x] check-unused flags members iOS calls (App Intents, Focus filters).
  Their names count as called in a Swift file that declares a conformer;
  the same name in a file without one is still read.
- [x] A UI test's first launch after a simulator boot can land on an instance
  iOS started itself, without the test's arguments, when an earlier run left
  a Live Activity or a background refresh behind. Boot, remove the app, then
  test (mobile/devices.md, "A UI test run starts from a removed app").
- [ ] check-ui-tests: the script that runs `xcodebuild test` on a simulator
  boots it and runs `simctl uninstall` first ("A UI test run starts from a
  removed app"; review until then).

Found by the review before 1.30.2's release, fixed:

- [x] ratchet.py held a baseline line for a deleted or renamed file
  silently forever; it fails now, on every run (check-scale, check-views).
- [x] check-unused read an App Intents requirement's name as called on
  any type in the conformer's file; now only inside the conformer's body.
- [x] The adopt and gate skills name check-scale's and check-views'
  ratchets; templates/config's VIEWS_BASELINE sits under its own comment.

## Next: what an app's largest text size and audit found (4–5 Dec 2026)

Three bugs fixed in an iPhone app, and a proposal the owner turned down
(5 Dec 2026), each now a rule with a check:

- [x] A sheet sized to its content scrolls when it is taller than the
  screen: `check-views` detent (1.31.0).
- [ ] check-views detent follows a view made in another file into the
  sheet (`Sheet(…).presentationDetents([.height(h)])`), and reads Kotlin
  and Compose (`ModalBottomSheet` without `verticalScroll`).
- [x] A plain-style button takes taps on its whole frame: `check-views`
  hit (1.31.0).
- [ ] check-views hit sees a `.buttonStyle(.plain)` set on a container
  around its buttons, and a label of several views; then Compose (a
  `clickable` on a child smaller than its row).
- [x] Text meets its contrast in the app's code: `check-views` contrast,
  on colour constants and the background in a text's own chain
  (1.31.0).
- [ ] check-views contrast reads asset-catalog colours (`Color("Name")`,
  the `.colorset`'s JSON per theme), composites a colour with `.opacity`
  over the ground under it, and follows a ButtonStyle's text into the
  caller's `Text` and a ground a parent view draws.
- [ ] check-views contrast measures at the smallest Dynamic Type size an
  app allows, and reads Kotlin and Compose (`Color(0xFF…)` constants,
  `Text(color =)` on a `background(…)`).
- [x] A line that breaks stays one block: `check-views` lone and
  `check-ui` lone (1.31.0).
- [ ] check-views lone follows a row's items into the type or function
  that draws them in another file (does each stretch inside its
  background?), reads a lone `Button` in a bordered style and a stack
  built with `if` or `ForEach`; then Compose (a `FlowRow` whose items
  have no `Modifier.weight`).
- [ ] check-views lone sees a stretch passed in through a parameter: a
  chip drawn as `perch(fillingWidth: true)`, whose function applies
  `.frame(maxWidth: fillingWidth ? .infinity : nil)` inside the
  background, is read at its natural width. An iOS app had to mark that
  line on 5 Dec 2026.
- [ ] check-ui lone reads a CSS grid's rows (`grid-auto-flow`, a last
  row with one item in a column of three).

## Next: the design-system rules (the owner's choice, 4 Dec 2026)

From the do's and don'ts of 134 published DESIGN.md analyses
([github.com/voltagent/awesome-design-md](https://github.com/voltagent/awesome-design-md),
counted per distinct brand). The files stay out of the kit: their own
licence, and they describe marketing sites, not app screens. Each rule gets
a check on boards and in SwiftUI.

- [x] The action colour marks actions and selection only: never body text,
  never a large fill; one primary action per screen (105 and 52 brands).
  `check-views` and `check-ui` (action), 1.32.0.
- [ ] check-views action reads a card in the action colour sized by its
  content, and two primaries drawn by two views of one screen; check-ui
  counts primaries on a board with no phone frame; then Compose.
- [x] A palette budget: neutrals plus the declared accents, content brings
  the colour; no pure black or white for text or page unless the identity
  records why (57 and 32 brands). `check-views` and `check-ui` (palette),
  1.32.0.
- [ ] check-views palette follows text set in a constant, and check-ui
  reads icons' colours and CSS gradients; then Compose.
- [x] One button shape, recorded once in the identity (pill or rectangle; 52
  and 36 brands, both say never mix), and one radius per role (88, 32).
  `check-views` and `check-ui` (shape), 1.32.0.
- [ ] check-views shape reads cards and fields by role (a project modifier
  named for the role, such as `.card()`), and buttons whose label holds
  several views; then Compose.
- [ ] check-scale, check-views and check-ui find DESIGN.md as check-design
  does, `DESIGN_FILE` first (1.31.1's setting); today they read
  `SCALE_FILE` or DESIGN.md, design/DESIGN.md, docs/DESIGN.md. Tried on
  5 Dec 2026: 47 tests/run cases failed, because every test project
  stages the template as `DESIGN_FILE`, and its colours and pill button
  then judge every fixture; the harness needs a neutral design file
  first.
- [x] The DESIGN.md template follows Google's format (tokens, a Do and a
  Don't per token, known gaps): `templates/DESIGN.md.example`, checked by
  the kit's own `check-design` (no npm package: python3, as the other
  checks), and every colour of the code a token there (1.32.0).
- [ ] check-design reads asset-catalog colours (`.colorset`, per theme),
  Kotlin and Compose colours, and the format's typography and motion
  values and components' properties.
- [x] Kept as it is: "Tone, not outlines". 46 brands separate surfaces with
  hairlines and 12 by tone alone; the owner kept the rule (4 Dec 2026). The
  counter-view is beside it in ui/visual-craft.md.

## Next: what 1.33.0 missed in a GPUI app (found adopting it in Crake, 6 Dec 2026)

Crake (Rust, GPUI) went from 1.24.5 to 1.33.0. The gate passes, but most
of the design rules can't see its UI: they read Swift, Kotlin, CSS and
HTML, and its screens are Rust. Its DESIGN.md (design/DESIGN.md) is the
first written for a GPUI app.

- [ ] check-design (drift) reads GPUI's colours: `rgb(0x0F766E)` and
  `rgba(…)` in a theme struct with a `light()` and a `dark()` constructor
  (Crake's `crates/crake/src/theme.rs`), each field a token, per theme.
  Today it reads 0 colours in a Rust project and says "whether each token
  is drawn isn't checked".
- [ ] check-design (drift) and check-scale read the CSS inside a board's
  `<style>` and `style=""`, not only `.css` and `.scss` files: Crake's 8
  screens and 60-odd proposals keep theirs in the HTML, so drift compared
  nothing.
- [ ] check-views reads GPUI (contrast of `text_color` on `bg`, button
  shapes, the action colour, the palette) and check-motion GPUI's
  animations (`Animation::new(Duration::…)`, an ease). Until then a GPUI
  app's views and motion are checked by review only.
- [ ] check-ui's action and palette rules take a desktop window as a
  screen: Crake's boards draw windows, with no `data-frame` or `.phone`,
  so the rules left out all 8 ("8 boards marking no screen"). Any
  `data-frame` already counts (ui-design.mjs), so `data-frame="window"`
  works today; ui/visual-craft.md doesn't say so yet, and nothing reads a
  window frame by its shape.
- [ ] check-ui (shape) leaves out `role="switch"`: it read the tray
  panel's four tunnel switches (the platform's pill) as buttons off
  `rounded.button`. An icon-only round button (a window's ×) may want
  its own role too.
- [ ] One reader for DESIGN.md's front matter: the colours, the action
  and the radii already share `design_md.py` (1.32.0), but both scale
  readers (`ui-scale.mjs` and `scale-audit.py`) parse lines themselves
  and drop a quoted step name (`"8": 8px`) without a word, then say "the
  scale declares no spacing steps", while check-design's reader accepts
  it. Read it with `design_md.py`, or refuse what they can't read.
- [ ] check-unused's fix for a function only tests call ("move it to the
  tests") clashes with "Unsafe code in one crate" when the function holds
  unsafe code (Crake's crake-os `read_within`, used by craked's macOS
  test). Say to mark it `practices-allow unused: <who calls it>` there.

## Next: comparisons are slid, not scrolled (the owner, 7 Dec 2026)

Jay's round-1 proposal stacked five 1160 px windows, A above B. The owner
couldn't compare them: "it is pretty much impossible to compare one next
to each other, because i need to scroll up and down and i lose the
detail, when comparing images before/after, i would like to always have
it done like this" (a slidable A/B window). Side by side has the same
fault at full size: the eye jumps, and the detail is lost on the way.

The owner, the same day: "it can be a slidable, and or you can have a
button like "A" and "B" which displays one or the other picture,... the
buttons also work with more than 2 images, unlike slidable".

- [ ] The practice, in ui/design-before-build.md: every A/B and every
  before/after on a proposal or touch-up page is one frame. Its options
  are rendered at the same size and place; buttons above it (A, B, C…),
  and the number keys, bring up one at a time; two options may also get
  a slider, a handle dragged across that shows A on one side and B on
  the other. Side by side stays only for things of different sizes.
  Replaces "Show before and after side by side" there and in "A
  touch-up gets its own before and after", step 3, its "before beside
  after" in What, and "put the pair side by side" in "Proposal pages
  pass a checklist before review".
- [ ] The gates still see every option: the hidden ones are
  `display:none`, so check-ui would skip them. Jay's round 1 (7 Dec 2026)
  writes a second page with every window one under another, which
  check-ui and check-page measure whole. The kit's version: check-ui
  shows each option of a switcher in turn and measures each.
- [ ] A template in templates/: the switcher (and the slider) as one
  self-contained HTML, CSS and script block, with no network, that a
  generator pastes in around its renders.
- [ ] check-page: two or more mocks under one question (`data-pair`, or
  mocks named A and B, before and after) that aren't in one switcher are
  a finding, with the template as its fix.
- [ ] ENFORCEMENT.md gets the rule's row, and tests/run a planted page
  with a side-by-side pair that check-page must catch.

## Next: search, from tern and Jay (the owner, 7 Dec 2026)

The owner: "search UX rules are idiomatic, so after we design search in
Jay, i would like to have a practices checks/rule regarding search
design and its interaction based on the union of tern and Jay rules and
findings". tern's search already holds many helps and improvements; it
predates the latest practices, so its behaviour is taken, not its
conventions.

- [ ] An inventory of tern's search behaviours, each with its file and
  line, made before Jay's search is proposed.
- [ ] Write ui/search.md (What, Why, Apply, Check) from both projects’
  rules and findings, each with its incident. Include Jay’s round 35
  finder, accepted by the owner on 14 Dec 2026.
- [ ] Search for `reconcile` among three terminals in the same folder.
  Keep the match visible, but give payments, statements and refunds
  more emphasis than their shared prefix. Show the common folder once.
  Ask which session ran the refund tests before anyone opens it.
- [ ] Separate preview from switching. Visit A then B, preview C and
  press Esc. Check B’s draft, focus and scroll, then reopen search.
  Return should still take you to A. Plant a preview that promotes C
  in recent history. Only switching should change that order.
- [ ] Match words across task, project, folder and branch in any order.
  Show why a result matched even when the hit is inside a hidden path.
  Try a middle fragment, mixed case, missing accents and no results.
  Press Return with no match: nothing should open or reach the terminal.
- [ ] The checks a script can run (on boards and in the code), each
  with a planted fault in tests/run and a row in ENFORCEMENT.md; the
  rest named as review.

## Next: a screen says what it is about (the owner, 8 Dec 2026)

A tester read an iPhone app's Czech onboarding: a goals screen whose "one
of them" pointed at nothing, and a notification primer that never said
"notifications". The owner: "that meaning has to alway be clear, it
obviously is not and was not checked, a check and rule should be added".

- [x] The rule in ui/visual-craft.md, with the reader's brief; the
  pointer rules in check-copy (en, cs, es), the primer in
  check-permission-words, and check-cold-read, each with its planted
  faults in tests/run (1.35.0).
- [x] A cold read run by the kit: `cold-read` reads each screen with one
  bare `claude -p` call, given only the brief and the screen's text (or
  its picture), and writes the record (Unreleased, 5676a6e). A record
  from a person who hasn't seen the app is still accepted.
- [ ] check-cold-read hashes a picture-only screen's pixels, not its
  bytes: a capture with the same pixels and other metadata asks for a
  new read. A screen with text is hashed on its text since 5676a6e.
- [ ] Every shipped language is cold-read: check-ui-tests sees that the
  UI suite writes `COLD_READ_SHOTS` for every language the string
  catalogs ship, not only the source, and check-cold-read that every
  shipped language has a folder and every screen is captured.
- [ ] A screen read whole: the pointer rule over a board's screen
  (`data-frame`) or a view's strings together, so a noun in the title
  counts and needs no mark.
- [ ] check-permission-words primer follows the request from a model
  (`model.requestAuthorization()` in a view, the call in the model) to
  the view that shows the primer, as the Allow item above asks.
- [ ] The primer check reads Android's strings.xml and i18n JSON, so a
  Compose or React Native primer whose copy lives there passes without a
  mark (found by 1.35.0's docs review).
- [ ] A string catalog change re-runs the primer check on the views that
  use it, in pre-commit and claude-hook, not only in a full lint.
- [ ] "One reading only" (ui/visual-craft.md) points at the cold read's
  Guesses line as the place a reader's guesses are written down, and its
  ENFORCEMENT row moves from review to partial. The Guesses line itself
  exists since 5676a6e.

## Next: time running out is shown (the owner, 8 Dec 2026)

Jay's round 16 drew an Undo line that a closed terminal leaves for 8
seconds, then folds away, with nothing on screen saying how long was
left. The owner: "time-sensitive actions need an indicator showing a user
that time is ticking down, such as for the Undo button after deletion,
there could be like a nice bar at the bottom of the button which when
reaching edge hides the row, and the timer is interrupted stops on mouse
hover", and "this is a practices requirement too".

- [ ] The rule, in ui/feedback.md: anything that acts or goes away by
  itself after a time (an Undo after deleting, a toast with an action, a
  confirmation that expires, a code that runs out) shows the time left
  where the person looks: a bar along the control it belongs to, running
  out towards its start edge, the outcome happening as it reaches the
  edge, so the bar is the timer and not a picture of it. The time stops
  while the pointer is over it or the control has the keyboard focus,
  and runs on when they leave; with VoiceOver or TalkBack it stops until
  the person moves on, and the time left is said, never only drawn. With
  reduced motion the bar still shrinks, in steps of a second. Jay's
  round 16 is the example: a 2 px bar in the Undo button's own ink.
- [ ] A line in the "Before you show anything" list (identity-pass.md)
  and the review's six questions: for every timer on a screen, where is
  the time left shown, and what stops it.
- [ ] check-ui timer: a board marks a timed control
  `data-timeout="<ms>"`; check-ui fails one with no element inside it
  that animates over that time (a running Web Animation or a CSS
  animation of that duration), and one whose timer doesn't pause on
  hover and focus (it dispatches pointerenter and focusin, then checks
  the animation's playState). tests/run plants an Undo with a bare
  setTimeout, and one whose bar runs on under the pointer.
- [ ] check-views timer, in app code: a timed dismissal (`asyncAfter`,
  `Task.sleep` before a dismissal, `Handler.postDelayed`, `setTimeout`
  near an undo or toast) with no progress view beside it, or one whose
  delay isn't paused by a hover or focus handler; a deliberate one marks
  `practices-allow timer: <the reason>`.

## Next: a domain refuses forged mail (the owner, 10 Dec 2026)

A beg-bounty email reported an iPhone app's domain with DMARC `p=none`:
anyone could send mail as it and receivers would deliver it. The same day
the owner's other domains showed two more at `p=none`, one with a mailbox
but no SPF or DMARC, and one that sends nothing and said nothing. Each was
fixed by hand in the registrar's DNS. The owner: "add to practices roadmap
that these problems dont happen ever again and correct configuration is
enforced through hook/check/rule automatically".

- [ ] The rule, in a new common/email.md: every domain a project names
  (its site, its store listing's support and privacy addresses, the
  addresses it sends from) declares one of three mail profiles in
  `.practices/domains`: `sends` (SPF listing only its senders, DKIM
  aligned with each, DMARC `quarantine` or `reject` with a `rua`
  address), `receives` (MX, SPF `-all`, DMARC `reject`: it sends nothing)
  or `none` (no MX, SPF `-all`, DMARC `reject`, and a null MX). `p=none`
  is a rollout step with an end date in the file, never a resting state.
  Its why is the 10 Dec incident; how to apply it covers Cloudflare and a
  registrar's own DNS, and the two weeks of reports before `reject`.
- [ ] check-mail: reads `.practices/domains`, asks DNS (one resolver,
  DNS over HTTPS so it runs in a sandbox and CI alike) and fails a domain
  whose records don't match its profile: no SPF, SPF `+all` or `?all`,
  more than 10 lookups, no DMARC, `p=none` past its end date, `sp=none`,
  a `sends` domain with no DKIM key at its listed selectors, a `none`
  domain with an MX. Every finding gives the exact record to add. A
  project that names a domain on its pages or in its config that isn't
  in the file fails too, so a new domain can't slip in unlisted.
- [ ] It runs where the agent can't skip it: in CI on a schedule (DNS
  changes without a commit) and in the release gate, never per commit,
  as it needs the network. A failed scheduled run opens one issue and
  keeps it updated, not one a day. tests/run plants each fault against a
  fake resolver, so no test reaches real DNS.
- [ ] adopt-practices asks for the profiles of the domains it finds, and
  the owner's other domains go in a shared list the kit's own scheduled
  run checks, so domains outside any project are covered too.
- [ ] A line in releases.md's checklist: a release that adds a sending
  address (a mailer, a newsletter service) adds its SPF include and DKIM
  selector in the same commit.

## Next: Swift gets a linter, as Rust has clippy (the owner, 10 Dec 2026)

Asked whether an iOS app on the kit goes through a linter, the answer was
no: its Swift passes the kit's own checks (types, contracts, simple,
unused, unsafe, size, views) and the compiler with warnings as errors,
but nothing checks formatting or Swift's idioms, where a Rust project has
clippy and rustfmt. The owner: "yes i want it added to practices", the
app to adopt it once its release is out.

- [ ] `swift format lint --strict` in `lint` for every project with Swift
  files, and `swift format` (no `lint`) offered by the Claude hook to fix
  what it finds. It's the toolchain's own (Xcode 16 and later ship it), so
  nothing is downloaded or pinned apart from the toolchain
  ("Dependencies: the platform's packages").
- [ ] A template `.swift-format` beside the clippy and rustfmt ones: the
  project's line length, the rules that match the kit's own (no force
  unwraps, early exits, one variable per declaration, no block comments,
  doc comments on public API) on as errors; a rule left off says why on its
  own line, as for clippy ("A rule is an error, or it's off with a
  reason").
- [ ] Adoption formats the whole codebase once, in its own commit with no
  other change, listed in `.git-blame-ignore-revs` so blame skips it; the
  rules the codebase can't meet yet go in a ratchet that only shrinks, as
  check-size's allowlist does.
- [ ] The check is benchmarked (check-cost) and runs only on changed Swift
  files in pre-commit, the whole tree in `lint` and CI.
- [ ] tests/run plants a misformatted file and a force unwrap the template
  forbids, and proves both fail; an `xcodebuild` project and a Swift
  package are both found.
- [ ] check-warnings also reads Swift packages: `-warnings-as-errors` in
  each target's `swiftSettings`, as it reads an Xcode project's settings.

## Next: motion, button ranks and the last moment (the owner, 11 Dec 2026)

The owner sent three UI videos on 11 Dec 2026 (a motion-fixes reel, a
button-hierarchy reel, a list of 19 UI terms) and chose all four ideas the
kit didn't hold yet: "Stagger and grow-from-button, Button ranks and More,
Interruptible motion, Peak-end moments". What the reels share with the kit
already (never linear, under 300 ms, a press at 0.96, one primary button a
screen) stays as it is.

- [ ] Rows arrive in turn (behaviour.md): a list that appears at once
  brings its rows in a few milliseconds apart (about 30 ms, the whole
  list inside the 300 ms limit, so a long list staggers only its first
  rows); reduced motion shows them together. check-motion: a `ForEach`
  or `LazyColumn` given an entry transition with no per-index delay, and
  a delay that puts the last row past 300 ms. tests/run plants both.
- [ ] A menu grows from its button (behaviour.md): a menu, popover or
  expanding panel scales and fades out of the control that opened it
  (its anchor is the control's edge, never the screen's centre), and
  closes back into it. check-motion: a scale transition with no anchor,
  or anchored `.center`, on a view that a button toggles.
- [x] A change you can see moves (behaviour.md; the owner, 11 Dec 2026,
  after five changes in a GPUI app swapped in a frame: "implement
  checks/rules, which checks for missing animations and recommends how
  they should be added and why"): `check-motion` (pop) reads Rust with
  GPUI, SwiftUI, React Native and React for a style or a view switched on
  a state that nothing animates.
- [x] check-motion pop reads direct branches in Compose (`if (open)` in a composable with no
  `AnimatedVisibility`, a `Modifier.background(if …)` with no
  `animateColorAsState`) and CSS (a class that changes `display`,
  `height` or `background` with no `transition` and a matching resting
  rule in the same file). `tests/run 'upgrade:'` proves the agent sees
  the findings after an update without changing those files.
- [x] Report recorded jumps from `docs/design/motion.toml` alongside
  source findings. Give the agent the intended pattern and reduced form.
  `tests/run recorded-jump` distinguishes deliberate instant changes.
- [x] Pops in the frames (the owner, 11 Dec 2026: "Pop watcher in dev
  builds", web and GPUI first): `check-ui` pop presses sampled controls on a
  board and compares the frames; rust/gpui.md's debug-build watcher logs
  a GPUI app's.
- [x] A change moves only what it names, and room is measured in the
  window: rust/gpui.md's still check and room test, in the app's own
  window tests. A GPUI app's closing row had moved the rows below by
  4 px, and a header button stood 2 px from its edges. The owner, 14 Dec
  2026: "Yes, after Jay's fixes".
- [ ] The still check and the room test for SwiftUI and React Native,
  where their pop watchers land.
- [ ] A pop watcher for SwiftUI and React Native: a debug build that
  compares its view hierarchy frame to frame (SwiftUI through a
  preference key per part, React Native through onLayout and the
  animated values), logging what appears, vanishes or changes in one
  frame. A journey test fails on a logged pop.
- [x] check-ui pop on hover: a background that changes under the pointer
  in one frame. Sample six visible styles on the first render. Check
  movement, contrast and an outgoing fill lost on cleanup (`tests/run walkthrough`).
- [ ] Sample foreground and child icon tones, both themes, keyboard focus
  and transitions interrupted by a second action.
- [ ] Motion can be changed mid-way (behaviour.md): a press, a sheet or a
  drawer reverses from where it is when the person changes their mind,
  never plays out first. SwiftUI springs and interactive dismissal do
  this; a fixed-duration animation that blocks input (`allowsHitTesting
  (false)` or a disabled control while it runs) doesn't. check-motion
  finds input switched off for an animation's length.
- [ ] Buttons in ranks (visual-craft.md, beside "one primary action a
  screen"): one primary, then a secondary rank (a neutral fill) and a
  tertiary rank (no fill), each a step quieter, never more than three; a
  screen with more than four buttons in a group moves the rare ones behind
  a More button. DESIGN.md names the three ranks; check-ui counts a
  group's buttons on the boards and fails a fourth rank or a fifth button.
- [ ] The last moment is designed (identity-pass.md, "Before you show
  anything"): people remember a flow by its best moment and its end
  (the peak-end rule), so every flow's end screen (a session ended, a
  limit reached, a purchase done, a task finished) is listed and gets its
  own mock and critique, never the default. For Shrike: the block screen
  and the end of a session. A review question, not a check.

## Next: what the Crake tray and Traffic review found (the owner, 14 Dec 2026)

**15 Dec 2026, coverage of the following fourteen design sections.**
A tick on a review question means it is in the installed
[review](ui/design-before-build.md#replay-the-decisions-people-make)
and [walk](templates/proposal-walk.md.example), not that a person
has tried it. A tick on a measurement means a planted fault and
a passing case exist. The [guide](guides/how-it-works.md#try-a-board-in-use)
separates automatic checks from assertions needing selectors.
`tests/run contextual-review upgraded-board` covers delivery.
`tests/run context-board row-states midway open-menu coupled` covers
automatic interaction checks. `tests/run reply-tones` checks enabled
and disabled arrows, mixed fills, opacity and multicolour exceptions.
`tests/run ink-probes painted-fold
slide-board journeys workflow-matrix` covers declared measurements
and sequences. `tests/run practice-examples` pairs the
[installed scenarios](guides/how-it-works.md#installed-scenarios) with
working and broken boards. `tests/run input-walk chart-walk finder-walk
late-frame reverse-fold clipped-gap` checks browser input, linked views,
rendered previews and interrupted folds.
The [interactive review](https://github.com/dorhawk-software/practices/tree/main/examples) pairs a square
photo print, a shared printer and a mailbox with the first answers below.
Keep `outing.jpg` beside it when opening the page locally. Record the
reviewer's actual choices separately from the automated walkthrough.
`tests/run row-ink drawn-ring control-ink menu-ink reply-press split-ink
crossing-ink rebuilt-fold` compares painted layers. `tests/run switching-tone
interrupt-work` plants faults that disappear before the final screenshot.

The owner spotted these in four crops of Crake's interactive proposal
(`design/proposals/tray-redesign.html`, A3.1 and C). The resting screens
had passed `check-ui`. The hover timing task above covers *when* a tone
changes. These tasks cover *what it looks like* once it has changed.
The measurements below are Crake's examples, not new spacing tokens for
every app.

- [x] One edge per row. Grey separators still touched the top and bottom
  of a rounded, tinted hover. The owner: “looks cheap”. Crake dropped
  the row separators and kept the section divider. Where separators are
  needed at rest, hide both that meet the highlight, including the next
  row's top border. Check first, middle and last rows on hover and focus.
  Compare the painted edges, including neighbours and pseudo-elements.
- [x] Extend `check-ui` room and inset to the highlight itself. The
  timeline's text, mark and Undo fitted their row but crowded the tint.
  Measure from the visible fill to the first and last ink and the action,
  even when another view triggers the highlight. Crake gave the decision
  10 px above and below. Moving between the graph and its row must
  leave the text and controls in place.
- [x] Two highlights at once. Select a row, then point at its neighbour
  above and below. Crake's fills touched each other and the scrollbar.
  Leave daylight between separate fills and reserve room beside the
  visible scrollbar (8 px and 12 px respectively in Traffic). Measure
  painted bounds, not just hit targets. Try a scrolling list with both
  overlay and space-taking scrollbars. Keep joined controls distinct
  from this case.
  `row-ink` compares painted gaps above and below the selection, with
  hidden scrollbars and a reserved gutter.
  Owner review, 15 Dec 2026, Crake Traffic: neighbouring highlights
  were distinct, with enough space between them and beside the scrollbar.
  The scrollbar was permanently visible. Its dark track ended abruptly
  beside the rounded thumb. After checking the revised proposal, the
  owner preferred “Right now” aligned with the host names, 12 px inside
  the highlight, and approved the transparent track in light and dark.
  With the overlay scrollbar, the owner found the closer spacing
  acceptable and saw no overlap. With the thumb hidden, the right
  margin was 12 px wider than the left. Compare both states: the
  overlay can use the outer padding without adding a second inset.
  After the change, the owner confirmed the list looked balanced
  both while scrolling and at rest.
- [x] Check both ends of a picker. In Crake's New tunnel proposal the
  value had room, but the browser's down arrow hugged the right edge.
  Match the visible arrow's outer clearance to the text's leading inset.
  Reserve space between the longest value and the arrow too. Compare
  the rendered control with the app at narrow widths, in both themes.
  CSS padding alone doesn't tell us where a native arrow paints.
  `control-ink` measures the displayed SVG arrow and its label. Compare
  a shipping native picker separately on its platform.
  Owner review, 15 Dec 2026: the Crake Group picker had enough room
  even at narrow widths. The custom menu felt consistent but repeated
  “Employees” in the trigger and the checked row. The owner preferred
  expansion in place, confirmed the closing motion and verified that
  the top corners stopped thickening after the field and menu stopped
  drawing overlapping borders.
  Native comparison, 15 Dec 2026: rendered Crake v0.22.5's Group
  picker in a macOS demo build, capturing GPUI frames at 2×.
  New tunnel is fixed at 720 px. With “Contractors” selected, the
  240 px field left 13.5 px before the label and 15.5 px after the
  arrow in both themes. The 242 px proposal field at 571 px left
  13 and 15 px respectively. Both left 133.5 px between label and
  arrow. Spacing passed. The native menu still opens below the field
  and repeats the selection, unlike the approved in-place proposal.
- [x] Open every dropdown in the product mock, even a two-choice one.
  Reuse the product’s picker for the trigger **and** the open menu.
  Jay’s New terminal used a custom project picker, but round 36’s
  “Add a limit” fell back to the system menu (owner, 14 Dec 2026).
  Check both themes, hover, disabled choices, arrow keys, Return,
  Escape with focus restored, outside click and placement near an edge.
  `late-picker` reaches a desktop-only trigger after 17 ordinary actions
  and a thirteenth menu item in dark mode. `picker.walk.example` covers
  the keyboard, disabled choice, edge, dismissal and focus checks.
  Declare nested menus and scroll-hidden actions in the walk.
- [x] In `check-ui`, flag native `<select>` controls inside product
  mockups that use custom menus, regardless of option count. Inspect
  templates and controls revealed in declared walks. Plant Jay’s two-option
  select behind a collapsed row, with a styled trigger. It must fail;
  the custom menu and the board’s own theme selector must pass. Record
  deliberate platform picker exceptions and the check in
  [ENFORCEMENT.md](ENFORCEMENT.md).
- [x] Measure SVG circles with `data-dot` or `animateMotion` at rest,
  including route distance and centre hit order. `tests/run walkthrough`
  plants all three faults below.
- [x] Check animated diagrams in screen pixels. A stretched SVG turned
  circles into ellipses. Dots drifted off their lines, and later lines
  painted over earlier dots. Crake now measures the nodes after layout,
  draws each path once, then moves round dots along those same paths
  above **all** the lines. Sample several frames at narrow and wide
  sizes, including after resize. Compare diameters, centre to curve,
  and pixels at crossings. Plant a stretched dot, an offset path and
  a line drawn on top as separate faults.
- [x] Review at the original window size beside the shipped design.
  Traffic's 140 and 130 px boxes grew to 266 and 400 px without
  carrying more information. Restore the compact nodes. Use the space
  for destinations and their rates. Extend
  [Compact, not breathy](ui/visual-craft.md#compact-not-breathy) with
  this case. Whether the extra width earns its place is a review call.

What to keep when simplifying (review questions for
[design before build](ui/design-before-build.md)):

- [x] What would people miss? Moving history out of the tray lost a
  graph the owner liked seeing there. A3 kept a shallower graph beside
  the summary. A3.1 links each mark to its decision in both directions.
  Compare what remains recognisable and useful, not just the height saved.
- [x] Does the same action feel related across views? The owner liked
  the footer's quiet teal hover. The tunnel rows picked it up, with a
  separate response for the switch. Try the row and switch independently,
  with keyboard and touch too. Keep the product's own colours and signs.
- [x] Does a successful check retire a question? Crake's New tunnel
  reported the detected protocol twice and still offered automatic
  detection as a choice. The D proposals show the answer once beside
  a manual override. Try success, no answer and an unrecognised reply
  separately. A retry shouldn't require scrolling past every alternative.
- [x] Can people choose using words they already know? Compacting ten
  protocol names still left a bland list (the owner, 14 Dec 2026).
  Crake's D2 proposal lets people search by app, former name or file
  type. Preview what each choice needs before applying it. Try a name
  that fits two choices: show what distinguishes them. Check detection
  claims against the implementation. Supporting a protocol doesn't
  mean the app can recognise it automatically.

## Next: check the drawing in motion and in context (Crake, 14 Dec 2026)

The owner sent four crops of `design/proposals/tunnel-detail-e.html`.
The original window already got the chart right. A redesign lost that
detail even though the resting screen passed the checks.

- [x] Centre the visible mark on its line. A font’s × sat low despite
  its box being centred. Use symmetric strokes with equal gaps on both
  sides. Measure the painted centre against the line at both sizes.
- [x] Compare hover and keyboard focus with the working product, not
  just the resting picture. Crake outlined the signal itself and read
  the time beneath it. The proposal tinted the whole hit area and put
  a browser tooltip over the data. Keep the generous target independent
  of the shape that answers. Check the first and last marks too.
- [x] Keep a shared baseline continuous. A signal’s clearance cut holes
  in the chart axis. End the clearance at the line and paint the line
  last. Sample pixels across it at rest and with the mark outlined.
- [x] Open the optional parts together. Connection details touched both
  window edges while the notice above kept its inset. Compare both
  edges of expanded peers in each layout, including while work runs.

How to catch these before the owner does:

- [x] Add a **keep** example to the proposal brief. Pick one interaction
  the shipped product already does well. Capture it at rest, pointed at,
  focused and released. Say what must survive in the redesign. In Crake,
  the two strokes kept their height, the chart stayed readable and
  the time row changed without moving the hosts. Ask the reviewer what
  got worse, even if the new resting picture looks better.
- [x] Give the existing `before-after` task a repeatable sequence of
  actions. Replay it on both versions with the same data and window.
  Include one pair of states that can coexist: open Details while
  connecting, then let the connection fail with Details still open.
  Check what stays aligned as the message grows. Compare like edges,
  not every gap against one number: a taller neighbouring chart can
  set the height of a shared row.
- [x] Prove the capture reached the requested state. Crake's browser
  helper paused animations. The page reported Details open, but the
  picture still showed the closed window. Let the transition finish
  before freezing continuous motion. Check a visible sign in the crop
  (the extra row, the contour) against the state the test requested.
  Plant a frozen first frame: the test must reject it even when the
  new controls already exist in the page.

## Next: show what changes before people commit (Crake, 14 Dec 2026)

The owner called the compact protocol list “kinda bland”. Seeing D2,
they singled out “the images, the switches”. In Crake's
`design/proposals/new-tunnel-d.html#protocols`, the laptop and office
stay put. Between them, a gateway gives way to a file or another machine.
The person can see what to have ready before starting setup.

- [x] Add a question to the [proposal review](ui/design-before-build.md#review-a-proposal-in-its-place-with-fresh-eyes):
  “Which two options are easiest to confuse? Show me the difference.”
  Ask the reviewer to switch between them and predict the result before
  pressing anything final. For a familiar choice like sort order, let
  the list itself show the result.
- [x] Add a worked pair to [visual craft](ui/visual-craft.md#one-object-one-drawing).
  Draw the same scene twice in the product's own style. Keep shared
  objects in place. Change the part that explains the decision.
  For example, show **Fit** and **Fill** with the same photograph and
  frame. One leaves margins, the other crops the edges. Hide the picture:
  if nothing gets harder to understand, leave it out. Say the difference
  in words too, so nobody has to see the picture to choose.
- [x] Show the switch in the [interactive example](tests/scenarios/choice.html). [Move the highlight immediately](ui/visual-craft.md#a-selection-switches-at-once).
  Ease only the part of the preview that changes. Keep the choices
  under the pointer and keyboard focus where the person left it.
  Distinguish the preview from the saved choice. Going back keeps
  what the person typed. On a phone, keep the preview beside its action.
- [x] Extend [the choice check](ui/visual-craft.md#a-choice-changes-everything-it-owns)
  with a rapid A → B → A and a reduced-motion run. Check the picture,
  explanation and action all end on A. Plant a late B picture and an
  action still wired to B as separate faults. Whether the picture
  explains the difference stays a review question.
- [x] Try the review in a second project before making it shared.
  Record the confusing pair, what someone predicted with each version,
  and which detail helped. Put the example in the proposal template
  and the review prompt in the UI skill if it helps there too.
  Owner review, 15 Dec 2026, photo printing, labels alone: predicted
  top and bottom margins for Fit and cropped sides for Fill. Chose
  Fit to guarantee everyone stays visible. Fill could also work for
  a centred group. The confidence question was unclear; ask what
  the owner would need to see before ordering instead.
  With a live preview described, the owner said seeing the actual
  photo would influence the choice and wanted to reposition the crop.
  The owner expected a separate illustration to add little here
  because Fit and Fill were already familiar. In the interactive
  preview the owner chose Fill at 52% horizontal position and missed
  wheel zoom beyond Fill. With zoom, the owner chose Fill at 121%,
  54% horizontal and 84% vertical. The red bag drew the eye, the
  background towers formed a line and about four people fit without
  cutting through a head. The goal here was composition, unlike the
  earlier question about keeping everyone in frame.

## Next: whose turn is it? An illustrated handoff (Crake, 14 Dec 2026)

The owner on F1: “that looks gorgeous”. Compare Current, F1 and F2
in Crake’s `design/proposals/sign-in-f.html`, all at the window’s
340 px width. D2 above helps someone choose. Here the choice is made.
Someone waiting to start work needs to know where to look and when to act.

What changed in F1, and why it’s worth trying elsewhere:

- [x] Give the picture a place of its own. F1 draws directly on the
  paper above the heading. A fine ground line, reeds and a few clouds
  make the browser and gateway feel part of Crake’s landscape. The
  scenery is quieter than the objects. No extra frame competes with
  the checks below. Try the picture without the logo: what still
  makes it this product? Borrow the idea, not Crake’s reeds.
- [x] Keep one end still. The gateway stays on the right. On the left,
  a browser gives way to a code prompt or a computer. The eye can
  follow the change without learning a new picture at each step.
  The heading now names Firefox. The exact host still gets its own
  line. Cover the picture: the words alone should direct the next action.
- [x] Give the picture room by quieting its neighbours. F1 removed
  the rules between checks, keeping their shared tint and aligned marks.
  A check means done, waiting dots mark the current step, later steps
  have no mark. The failed step stays visible beside the explanation.
  Compare F2’s smaller drawing at the same width. Prefer it if the
  larger scene pushes the action out of reach.
- [x] Draw only what’s known. A phone would guess where the code came
  from. F1 shows the requested digits instead. A seal and closed lock
  suggested trust before the certificate was checked. A question mark
  leaves that question open. Ask what the picture promises before
  revealing the text. Keep both trust answers equally quiet.

How to review and test it:

- [x] In the [proposal review](ui/design-before-build.md#review-a-proposal-in-its-place-with-fresh-eyes),
  pause at the browser, code, waiting and failure screens. Ask “Who acts
  next, and where?” Try again with motion off. Record the first answers,
  separately from which version people like looking at.
- [x] Replay a rejected code with and without motion. In F1’s first
  draft, reduced motion left the old digits visible and Continue enabled.
  Check both clear before the next attempt. Press Enter twice across
  the handoff: the second press mustn’t cancel or approve anything.
  Check the moving dot stops at failure and the break appears on the line.
- [x] Try a second product before sharing the pattern. For example,
  a print queue could keep the printer fixed while the page moves from
  preview to waiting for paper. Can someone tell when to go to the
  printer? Take the example and review question into the UI skill and
  proposal template if they help there too.
  Owner review, 15 Dec 2026, text-only print queue: “Waiting for paper”
  suggested the owner should go to the printer and check for paper.
  Asked what else would help, the owner suggested its location. The
  status conveyed who acts next; the destination was missing. This
  baseline did not test whether an illustration helps. In the interactive
  queue the owner identified all four handoffs: bring paper, wait while
  printing, clear the jam and collect the pages. The owner liked the
  drawing more for personal identification than for information.
  Record that separately from understanding who acts next.

## Next: what earns a detail view its space (Jay, 14 Dec 2026)

Jay's project page listed the terminals, folders and states already in
the sidebar. The owner called the cleaner Activity proposal “like a copy
paste of the same”. The checkout proposal kept the folder cards. It showed
which terminals could edit the same files, what had changed and where to
resume after an interruption. The owner preferred it. Both were prototypes.

Questions for the [proposal review](ui/design-before-build.md#review-a-proposal-in-its-place-with-fresh-eyes):

- [x] Before drawing, finish this sentence: “I open this view to …”.
  Show the starting view beside the detail with the same data. Cover the
  detail. Which question gets harder to answer, decision harder to make
  or action harder to take? If none does, try leaving it out. Repeat what
  keeps people oriented, especially when navigation disappears on a phone.
- [x] Give the reviewer a task after an interruption. In Jay, ask which
  two terminals share files and which files changed. In a calendar, ask
  which invitees haven't replied and how to reach them. Look for useful
  relationships, history or actions before adding more numbers.
- [x] Compare the original and the simpler proposal at the same window
  size. What could people recognise by shape, position or grouping before?
  Jay's uniform rows lost the boundaries between folders. Keep details
  that help people read the work. Try one item, a crowded project and
  one with nothing open. Neither a card count nor a text overlap score
  can judge usefulness. Keep this a review call.

Checks to build and carry into the kit:

- [x] Extend `check-ui` to compare where labels start in the same list
  column. Mix drawn icons, single-letter fallbacks and missing marks.
  In Jay, an automatic margin pushed one fallback and its label across
  the row. Plant that fault. Check rest, hover and keyboard focus in
  both themes. A deliberately nested row must pass at its own depth.
- [x] Exercise the proposal's alternate views and sample data, including
  the longest list. Check the result of a press is visible at the tested
  window size. Plant an offscreen response and a history entry opening
  the wrong item. Check the destination by identity, even after sorting.
  Measure controls at actual size, separately from the scaled overview.
  `detail-size` opens 30 records, sorts them and checks the response
  by identity and viewport. `actualSize` compares drawn and layout sizes.
- [x] Try the review in a second app. Record what the reviewer could
  answer before and after. Add the prompts to the proposal template and
  UI design skill. Classify judgement and measured checks separately in
  [ENFORCEMENT.md](ENFORCEMENT.md). Test a fresh adoption and a kit update:
  both must bring the prompts and catch the planted faults.
  Owner review, 15 Dec 2026, calendar before: totals alone did not say
  whether key people would attend. The owner expected required and
  optional invitees to be distinguished using the organiser's choices,
  with each person's response visible within their group.
  After: keep totals alongside the groups. The owner identified James
  Wilson and Noah Martin for reminders, wanted Sarah Mitchell's decline
  reason on hover if supplied, and would consider rescheduling because
  she was required. These were requested actions, not tested controls.
  `tests/run contextual-review upgraded-board detail-size` passed 13
  checks for prompt installation, upgrade findings and detail faults.

## Next: open the project or show its terminals? (Jay, 14 Dec 2026)

Jay's redesigned sidebar made projects easier to recognise. But pressing
anywhere on a heading folded its list. The prototype had lost the direct
way into the project page. The owner asked how someone would tell the
two actions apart. With the chevron on the left and the picture and name
opening the page, the owner said “so clear and much better already”.

For the [proposal review](ui/design-before-build.md#review-a-proposal-in-its-place-with-fresh-eyes):

- [x] Check the routes as well as the pictures. Before a redesign, name
  the places people can reach from this screen and how they get back.
  Replay those journeys on the proposal. Flag a direct action that now
  needs a menu, a second click or a shortcut nobody can see.
- [x] Ask without giving directions: “Show me what's inside this group
  without leaving your work. Now open its overview without expanding
  it.” Watch the first press. Try keyboard and touch too. Hover can
  confirm the choice, but shouldn't be the only clue. A group with no
  page, like Other, only needs one target.
- [x] Try a crowded list with similar names. Can someone find their
  project by its familiar mark, then tell its neighbours apart without
  colour? Keep the distinguishing part of long names visible. Compare
  how many groups stay in sight at the same window size. Jay's small
  landscapes kept all six in view. The larger ones pushed three below.

Checks to add to [the state audit](ui/behaviour.md#every-screen-state-is-audited-before-its-built):

- [x] For rows with both actions, test all four combinations of current
  page or not, expanded or folded. Opening the page keeps the folds.
  Folding keeps the page and its selection. Check each target's name,
  focus, hover and response separately. Press near their shared edge.
  Plant a click that also fires the parent action, and a fold that
  clears selection. A disclosure-only row must still pass.
- [x] Test the return journey in a list taller than the window. Jump to
  a waiting item in a folded group, search for something else, then
  dismiss search. Jay kept the selection but scrolled it out of sight.
  Check the item's identity **and** its visible bounds between pinned
  controls. Cycle through waiting items and back to the first. Keep
  the user's group order. Plant a reset to the top after search.
- [x] Extend the [edge check](ui/visual-craft.md#no-background-leaks-at-a-rings-edge)
  to layered artwork. Jay's pale sky showed through the dark lower
  corners when each layer was rounded separately. Mask the finished
  picture once. Compare the corner pixels with a single-mask reference
  on light and dark grounds at 1× and 2×. Plant the pale fringe and
  keep a clean antialiased edge as the passing case.
- [x] Try the two actions in a second app, such as a mailbox with
  subfolders. Add the first-press tasks to the UI skill and proposal
  template. Record judgement and automated checks separately in
  [ENFORCEMENT.md](ENFORCEMENT.md). Verify both a new adoption and an
  update deliver the review prompts and run the fault cases.
  Owner review, 15 Dec 2026, text mailbox mock: the first choice was
  “Clients” for both tasks. To reveal folders without leaving Inbox,
  the owner would try the arrow if the label opened the overview, then
  use the arrow from then on. In the interactive mailbox the actual
  sequence was Clients → Arrow → Arrow → Arrow → Inbox. Opening the
  overview took one press on Clients. The owner missed a shared hover
  surface and a visible relationship between parent and children.
  With the shared row and indented folder branches the owner used
  Arrow once, then Clients once for the second task. The hierarchy
  was clearer; the owner still missed visual character and questioned
  the proportions. Review the whole window after fixing the row.
  This was a repeat visit, not a fresh first impression.

## Next: a switch can give an app its character (Jay, 14 Dec 2026)

Jay's New terminal prototype passed the visual checks. The owner still
wanted more life in the switches. In round 31, one highlight travelled
between choices. The sheet folded under the switch. The branch drawing
showed whether two terminals would share files. The owner: “subtle and
yet so much more gorgeous and so much more personality!”

What to try in the [motion review](ui/visual-craft.md#motion-with-a-reason):

- [x] Try the control people use most, at working speed. Compare an
  instant switch with one moving highlight, keeping both end frames
  identical. Ask what changed, what stayed put and whether the next
  action felt delayed. Keep the simpler version if motion adds nothing.
- [x] Give [the sliding exception](ui/visual-craft.md#a-selection-switches-at-once)
  a worked example. Commit the choice immediately. In a segmented
  control, move one background between fixed labels. For separate rows,
  switch selection instantly and ease only the hover. Show a selected
  row beside a hovered one. Jay used an 8 px gap to keep them distinct.
- [x] Keep the switch under the pointer. In Jay, Folder → Scratch
  removes most of the form. Fold the space beneath the header so the
  person can switch back without chasing the button. Show the consequence
  beside the choice: a branch forks or rejoins while the path updates.
  Leave unrelated controls still.
- [x] Share a curve across related controls. Jay used
  `cubic-bezier(.2,.8,.2,1)`, 220 ms for the highlight and 240 ms for
  the fold. Crake’s G1 tried the same timings on a log (below). Keep
  them as examples until people have tried both at working speed.

Checks to add to [the motion walk](ui/behaviour.md#a-change-you-can-see-moves):

- [x] Sample the start, middle and end in `check-ui`. For a declared
  sliding highlight, expect one connected shape travelling between the
  choices. Plant two crossfading fills and a sheet that recentres its
  switch. Keep an instant row selection as a passing case.
- [x] Reverse twice before the fold finishes, by pointer and keyboard.
  Check continuity from the current frame, focus, clipping and the value
  submitted immediately after the last press. Plant a stale completion
  that restores the first choice. With reduced motion, check the same
  result without travel.
  `tests/run reverse-fold` covers pointer and keyboard reversals,
  continuity, focus and early submission. `interrupt-work` plants a
  clipped line that only appears midway through an interruption.
- [x] Add the live comparison to the UI skill and proposal template.
  Record what the frame checks prove in [ENFORCEMENT.md](ENFORCEMENT.md).
  Leave “does this feel like our app?” to the person trying it.

## Next: answer one request without losing your place (Jay, 14 Dec 2026)

The owner had terminals spread across tabs and an IDE. One project,
MYIO, spans about 20 repositories. The owner wanted decisions “one by
one, to reduce cognitive load”, with enough context to answer in place.
Jay’s round 32 prototype used sample requests and project files. The
owner spotted a pale arrow on the blue Reply button, then asked for
the subtle motion from the previous round.

For the [proposal review](ui/design-before-build.md#review-a-proposal-in-its-place-with-fresh-eyes):

- [x] Start with someone halfway through a draft. Announce new work
  quietly, keep a count after the notice leaves and let them choose
  when to look. Compare a question beside their work with one in focus.
  Ask them to answer, then finish the sentence they were typing.
- [x] Give one decision enough context to stand alone. Show who asked,
  what changes and the relevant evidence. Let people inspect the source
  or open the full conversation. Try a case where the evidence disagrees.
  Can they tell which project, file and request their answer belongs to?
- [x] Let people write their own answer or come back later. After a
  reply, show what went where. Let them ask for the next question.
  Show a failed send too: keep the draft and never advance on failure.

Checks to add to the [state audit](ui/behaviour.md#every-screen-state-is-audited-before-its-built):

- [x] Deliver C while A and B wait. Jay’s notice named C but opened A.
  Assert the request ID at the notice, question, excerpt and recipient.
  Deliver another while the last question is open. Jay updated the count
  but left Later hidden. Check both without replacing the current draft.
- [x] Start somewhere other than the first terminal. Inspect the request,
  go back and check the exact session, draft, caret, focus and scroll.
  Jay first returned to the first terminal. Park two different replies
  and prove each follows its question through reordering.
- [x] Extend `check-ui` to sample the painted icon and label together.
  Type into an empty reply, hover, press, then clear it in both themes.
  Jay’s SVG carried its own muted colour, so `currentColor` still drew
  a disabled arrow beside enabled text. Plant that fault. Check sibling
  actions too: Next had the same bug. Allow intentional multicolour art.
- [x] Walk the handoff in motion. Reveal the source, press Later before
  it settles, reply and open the next question. Check intermediate frames
  for stale evidence, clipped text and two active answers. With reduced
  motion, require the same final state. Record the checks separately from
  the judgement about interruption in [ENFORCEMENT.md](ENFORCEMENT.md).

## Next: what does the line mean, and when would I use this? (Jay, 14 Dec 2026)

In round 33, Jay connected six repositories involved in one task. The
owner saw a timeline and asked how to read it. There was no sequence.
The owner also asked when “Prepare handoff” would be useful. Grouping
the repositories by role and naming the occasion for a summary made
the page “much better and clearer”. A second walk caught cramped text
at both ends of the preview and a copy button that barely responded.

For the [proposal review](ui/design-before-build.md#review-a-proposal-in-its-place-with-fresh-eyes):

- [x] Ask “What does this line mean? What happens first?” before
  explaining a diagram. If the answer suggests time or dependency where
  there is none, remove the line. Compare with headings that name the
  relationship. Jay used “Application code” and “Requirements and tests”.
- [x] Ask “When would you use this, and where does the result go?”
  Move occasional work out of the main action row. Jay paired “Starting
  a new agent session?” with “Preview summary”. The next step names
  what gets copied and where to paste it. Check that nobody expects
  the preview to send anything.
- [x] Follow a state from the list to its action. Jay’s amber “Needs
  you” led to a generic blue “Review question”. Carry the attention
  colour and sign to the button that opens the question. Keep the
  words clear without colour. Check both themes and the resolved state.

Checks to add to the [state audit](ui/behaviour.md#every-screen-state-is-audited-before-its-built):

- [x] Focus a search field by click and Tab. Compare the painted ring
  with the whole field, including the magnifier and clear control.
  Plant Jay’s fault: a second, smaller field appears around just the text.
  `tests/run search-ring` exercises actual pointer and Tab input,
  inner outlines and spread shadows. `drawn-ring` compares a custom
  painted inner ring with one surrounding the whole control.
- [x] Switch from a task to all 20 repositories. Keep the inspected
  item visible and selected. Jay showed details for a row below the
  fold. Hide system scrollbars and check that the range and controls
  still reveal more results. Repeat with one match and no matches.
- [x] Scroll a long preview to the start, middle and end. Measure the
  first and last visible ink against the panel, not the text box.
  Jay put 16 px of padding outside the scrolling text. Plant padding
  that scrolls away. Check a short preview too, and make the end clear.
- [x] Test [copy feedback](ui/feedback.md) with a fake clipboard. Compare
  its contents with the preview after changing the included sources.
  Hold the write open, press twice, then resolve or reject it. Expect
  one write and “Copied” only on success. On failure, select the text
  and show the platform’s copy shortcut.
- [x] Sample the button and panel bounds through press, confirmation
  and reset. Jay drew the checkmark in place and restored the label
  after 1.8 seconds. Change the preview mid-write: an old result must
  never confirm new text. Repeat with reduced motion. Record the fault
  cases and human review prompts separately in [ENFORCEMENT.md](ENFORCEMENT.md).

## Next: which controls belong together? (Jay, 14 Dec 2026)

In round 34, the first review favoured a second strip. It kept the
branch in the same place when switching terminals. The owner preferred
One line: “the important control buttons are within a single context,
at the top”. The strip separated the checkout and IDE from the terminal
they acted on. Both layouts had passed the resting checks.

For the [proposal review](ui/design-before-build.md#review-a-proposal-in-its-place-with-fresh-eyes):

- [x] Compare layouts by asking someone to switch tasks, identify the
  active checkout and open it in the editor. Which controls did they
  expect to find together? Try one row before adding another. Record
  what a second row buys, the space it costs and the owner’s reason
  for choosing. A fixed position alone didn’t win in Jay.
- [x] Inspect where the work surface ends. Jay’s terminal met the
  window in a sharp corner that looked like a rendering bug. Compare
  an inset surface with a flush one in the whole window. Check the
  sidebar gutter, outer corners and first line of content together.
  Ask about edges even if nobody mentioned them in earlier rounds.
- [x] Read a shared resource from both sides. Ask “Which session am I
  in? Who else shares these files? What will pressing that name do?”
  Jay’s “this terminal” was ambiguous. Show both names, mark one
  Current and give the other an explicit “Switch to” action. Keep the
  consequence of editing shared files separate from the navigation.
- [x] Use the [real app’s identity](ui/identity-pass.md) at the point
  of choice. Jay read JetBrains icons from installed Mac app bundles.
  Show the editor’s name, why it fits the stack and the exact folder
  it will open. Distinguish sample stack data from local discovery.

Checks to add to the [state audit](ui/behaviour.md#every-screen-state-is-audited-before-its-built):

- [x] Measure both sides of toolbar buttons and the gaps between
  neighbours. Try the longest names with Back, Done and Reopen present
  in turn. Keep the distinguishing part of similar names visible.
  Plant two names that truncate to the same text.
- [x] Open the popover and hover every action. A generic hover rule
  left dark text on a dark fill over “Open in WebStorm”. Have `check-ui`
  measure the rendered label and icon against the actual fill at rest,
  mid-transition and on hover, focus and press in both themes. Plant
  that override beside a secondary action whose hover should still work.
- [x] Try related actions side by side before stacking them. Jay’s
  Copy path and Open in IDE fit on one line with an 8 px gap. Test
  the longest editor name, Copied and a narrow window. Allow a clean
  wrap when needed. Check what the open panel covers in the work area.
- [x] Use fixtures for installed, missing and unrecognised editors.
  Switch between a shared checkout and a separate worktree of the same
  repository. Assert the suggested app, icon, copied path and launch
  destination agree. Plant a launch that silently uses the main folder.
- [x] Switch among three sessions sharing a folder, including one hidden
  by search or a fold. Check the active name, Current marker, other
  destinations and return path after each switch. Preserve each draft.
  Record the automated cases and judgement calls in [ENFORCEMENT.md](ENFORCEMENT.md).

## Next: which limit am I changing? (Jay, 14 Dec 2026)

The owner accepted round 36, Usage & limits, calling out the connection
between panes: “when switching to limit settings in the right large section
the left sidebar also changes the highlight”. The sidebar names a plan;
the main view names the exact window within it. Both show the same choice.

For the [proposal review](ui/design-before-build.md#review-a-proposal-in-its-place-with-fresh-eyes):

- [x] Try navigation in both directions. Open Claude from the sidebar,
  switch from 5-hour to Weekly in the main view, then choose ChatGPT’s
  Weekly row. Claude should stay lit for the first switch and give way
  to ChatGPT on the second. Check by keyboard too. Plant a sidebar that
  only follows its own clicks. Include two plans with identical row names.
- [x] Ask which plan an edit will affect before reading the panel title.
  Jay’s Claude settings appeared below ChatGPT. Changing the title didn’t
  overcome the placement. A down chevron should open the settings directly
  under its row, sharing its surface and pushing the next row down. Try
  closing it, switching rows and removing the last limit. Open the empty
  state’s “Add a limit” menu too (see the dropdown check above).
- [x] Ask what the numbers measure and what will happen on the next send.
  Separate the provider’s reading from the project’s estimated share and
  the user’s warning threshold. Try a reset with no fresh reading. An
  unknown value mustn’t read as zero or a local warning as a provider ban.

Cases for `check-ui` and the [motion walk](ui/behaviour.md#a-change-you-can-see-moves):

- [x] Draw a part and its total as one continuous bar. Jay’s two rounded
  ends made the project share look detached. For a curved gap, give the
  two arcs one centre (4 px and 6 px radii for a 2 px gap). Compare the
  gap at the tip and shoulders along the radius. Plant a shifted shadow
  that narrows at the sides and a painted separator that gives itself
  away on hover. The real surface should show through in both themes.
- [x] Sample the outgoing and incoming highlights throughout a fold.
  Jay kept the old row lit until the folding class came off, then dropped
  the colour in one frame. Change the selection on press. Check the old
  fill starts fading then, with no snap on cleanup. Reverse mid-fold,
  leave the pointer over a different row and try reduced motion.
- [x] Watch the controls as well as the text. Jay’s checkboxes and ±
  buttons appeared to settle after opening. `check-ui` compares stable
  bounds relative to the expanding row before cleanup, on release and
  once settled. `tests/run walkthrough` plants a final one-pixel shift
  while the labels stay still. The edit and Stop hooks both catch it.
- [x] Compare the rendered pixels of the controls at 1× and 2× once
  fully revealed, just before cleanup and one frame after. Plant a
  mark that shifts inside a stationary box.
- [x] Distinguish an inert panel from an invisible one in `check-ui`
  pop. Jay’s round 36 disables the panel while it folds, then hides it.
  Compare the painted content before reporting a disappearance. Try
  replacing the row nodes while the panel moves between two plans too.
  `rebuilt-fold` keeps an identical replacement and flags the missing
  line, even when the press changes the trigger's class.
- [x] Exercise the prompt decision with a sample clock. Return that
  submits a draft mustn’t also activate the newly focused schedule button.
  Check Escape restores the draft, sending once asks again next time,
  and two exceeded limits wait for the later reset. Switch plans and
  confirm the other plan’s prompts still go through. Record automated
  cases and human review tasks separately in [ENFORCEMENT.md](ENFORCEMENT.md).

## Next: keep the exact event in view (Crake, 14 Dec 2026)

The owner preferred G1 after trying the motion pass in Crake’s
`design/proposals/decision-log-g.html`. G2 fit more rows by moving the
reason into an inspector. G1 left a short reason under each decision.
Open one and the reason gives way to a drawing and the two response
times. You can still read the decisions on either side.

- [x] Compare the layouts with a question: “Which attempt failed,
  and what happened next?” Count the rows people must open to answer.
  Try a refusal and a timeout. Can they tell the difference without
  reading a diagram? Keep the illustration where it explains the path.
- [x] Add a long list to the [motion walk](ui/behaviour.md#a-change-you-can-see-moves).
  Switch from 15 entries to one and back before the window settles.
  The filter takes effect on press. One highlight travels between fixed
  labels while the lower edge follows the list. Sample the switch’s
  position and the text height mid-fold. Neither should move or stretch.
  Repeat on a phone where the choices occupy two lines. Keep typing
  and chart inspection immediate, even during a fold.
  `reverse-fold` samples horizontal travel and checks an input result
  and chart identity while the animation clock is held at mid-fold.
- [x] Fold three attempts into one row. Start the fold at their combined
  height, then reverse midway. Watch the row below: it should follow
  the space as it closes, without a jump. With reduced motion, check
  the same final row, focus and entry count.
- [x] Follow one event both ways between the chart and the list. In G1,
  pick the ring marked 3, then the earliest attempt. One zoom should
  separate all three marks even at 375 px. The open group must point to
  12:59, not its heading’s 13:02. Unfold it and check the same attempt.
  Step through nearby bars by keyboard: pointer snapping once trapped
  the arrow keys on a mark.
- [x] Keep the chart’s scope clear when only the list is filtered.
  Search for `wiki`, change days, then pick a mark the search hides.
  Keep the explanation and a way to reveal that entry after the pointer
  leaves. Check that an old decision since undone offers no shortcut
  to a route that no longer exists.
- [x] Check what leaves the app. A helpdesk copy includes matching
  attempts even when folded. Compare its count with the entries, not
  the visible rows. Reveal names, close the preview and open it again.
  G1 first remembered that choice. Start each new copy with names and
  addresses hidden, including addresses inside explanations.

## Next: can you tell what the picture explains? (Crake, 14 Dec 2026)

In the first Settings proposal the owner found it “difficult to grasp
what is the internal and what is the external traffic”. The Tunnels
section “seems cheap”. Both versions had illustrations in Learning and
Names. What changed in `design/proposals/settings-h.html` was what
someone could read from them. After the redraw: “icons and illustrations
are much more descriptive, the texts too”, and “the ui for tunnels,
great job”.

For the [proposal review](ui/design-before-build.md#review-a-proposal-in-its-place-with-fresh-eyes):

- [x] Put neighbouring explanations side by side. Cover the paragraphs
  and ask what question each picture answers. Crake drew a laptop, a
  gate and a destination twice. Now “Which way does my traffic go?”
  shows two paths to one site. “Who sees the name I look up?” shows
  two recipients, each labelled with what they saw. Keep the same
  drawing for the same object. Change the composition when the
  relationship changes.
- [x] Name the difference on the drawing. “Slow site” and “Internal
  site” mixed speed with access. A public site can be slow. Compare
  “Public site” with “Internal site”, draw a web page and a company
  building, and put the wait and reply times on the paths. Now cover
  the drawing. Can the words alone tell someone why waiting longer
  helps with one site and only costs time with the other?
- [x] Check the story told by every mark. A moving dot on a solid
  path made a test look like traffic already taking that route.
  Show a test, a reply and the chosen route separately. In a privacy
  preview, a dot travelling to a document suggested a send. Show the
  names disappearing on the page itself. Ask “What has already left
  this computer?” before explaining the controls.
- [x] When a list feels unfinished, ask what someone needs to recognise,
  change and predict. Tunnels first offered two names and Move buttons.
  The redraw gives each place a recognisable silhouette, shows who
  manages it, and separates the grip, details and on/off switch.
  Below the list, both paths show their times and which one wins.
  Try the same idea with a print queue: can someone identify their
  job, move it and tell whether it will actually print next?

Checks to add to the [state audit](ui/behaviour.md#every-screen-state-is-audited-before-its-built):

- [x] Use a case where priority and speed disagree. Put the 54 ms
  tunnel before the 31 ms one. Swap them by drag, press and keyboard.
  “First in order” must change the winner. “Faster” must keep it.
  Switch the winner off, then both off. Check the names, times, path
  and sentence together. Focus and expanded details follow the tunnel,
  not its old position. Repeat with reduced motion.
- [x] Open a second explanation on a narrow screen. The first draft
  closed the first one and moved the control just pressed. Keep both
  available for comparison. Check that the example’s “ACME off” changes
  the illustrated lookup only, never the tunnel switch. Record what
  people understood separately from the geometry and state checks.

## Next: keep the action beside the news (Crake, 14 Dec 2026)

In Crake’s `design/proposals/notifications-i.html`, the owner saw two
missing birds, a notification that felt “way too big” and a Sign in
button “tucked away as if it was scared in the bottom left corner”.
After the second pass: “much much better now that its more compact!!!”

The desktop preview went from 402 to 352 px wide. In the tray, the
expired sign-in notice went from about 258 to 92 px tall. The button
stayed 30 px high. The saving came from moving the diagram behind
“What’s affected?” and putting Sign in beside the two lines it answers.
These are measurements of one example, not sizes for other products.

For [Compact, not breathy](ui/visual-craft.md#compact-not-breathy) and
the [proposal review](ui/design-before-build.md#review-a-proposal-in-its-place-with-fresh-eyes):

- [x] Show the notice in its usual surroundings, at actual size. Ask
  “What happened? Do you need to do anything? Where would you press?”
  Try a session that expired beside a gateway already reconnecting.
  One needs a person, the other needs time. Check how much of the
  underlying work is still visible, including on a narrow screen.
- [x] Compare one action with two equally valid answers. Give the
  single next step a place beside its cause. For two companies that
  know the same short name, pair each drawing, full name and button
  in one row. Give the answers equal weight. Keep “Not now” distinct.
  On a phone, wrap each answer with its own name.
- [x] Ask which part of the picture changes the decision. Keep that
  part visible: a lock on the office, a retry loop, the two distinct
  places. Show the full paths on request. Open and close them without
  moving the action. Compare the first glance and the expanded view
  with the same event, text size and button targets.

Checks to add to the [state audit](ui/behaviour.md#every-screen-state-is-audited-before-its-built):

- [x] Check painted pixels, not just an icon’s box. `tests/run 'artwork:'`
  plants an empty mask and a badge indistinguishable from its ground.
  `check-ui` compares visible layers in the viewport. Mark individual
  details with `data-art`. Assert an omitted layer with `expect`.
- [x] Verify delivered illustrations in the owner's viewer. The owner’s preview
  reserved space for both birds but showed neither. The review captures
  had shown both. Crake replaced external CSS masks with inline SVG.
  Open the delivered page the way the owner does, in both themes. Crop
  the notification and tray separately.
  Owner review, 15 Dec 2026, `notifications-i.html`: the birds were
  visible and recognisable in both the notification and the tray in
  light and dark themes. No other visual issues reported.
- [x] Dismiss the notification without answering. Find the same choice
  in the tray, defer it and return. Repeat with no notification buttons,
  notifications off and a discreet preview. Check titles, bodies and
  action labels for private names. Answer once from either surface:
  the other must retire the question, not report a dismissal.
- [x] Walk the recovery through refusal, retry, cancellation and a late
  success. Keep focus useful when a button disappears. A switch back
  restores the previous tunnel, not a direct route. If the service
  stops answering, clear stale readings and say what can’t be checked.
  An unavailable reading is no evidence that traffic stopped.

## Next: the backend's production schema matches the app (the owner, 11 Dec 2026)

An iOS app's flocks failed in every TestFlight and App Store build from its
1.0 launch (8 Dec 2026) until 11 Dec: CloudKit's production schema held
none of the record types the app writes, because nobody deployed them from
development, where they appear by themselves. Builds from Xcode use
development, so every walk on the developer's phone passed. iCloud's error
("Cannot create new type cloudkit.share in production schema") was found
only after three days and two wrong fixes, through Share diagnostics. The
owner: "add to practices roadmap pls that this is set up automatically in
the future so we dont ever forget it, enforced as a checks and rule
automatically, like everything else in practices".

- [ ] The rule (mobile/releases.md): a release ships only when the
  backend's production schema holds everything the build writes and reads.
  The schema is a file in the repository (CloudKit's `schema.ckdb`, from
  `cktool export-schema`), reviewed like code, and production is brought to
  it before the upload, never after a user finds it.
- [ ] check-cloudkit: every record type the code names
  (`CKRecord(recordType:)`, `CKQuery(recordType:)`, a `recordType ==`
  comparison) and `cloudkit.share` when the code makes a `CKShare` is in
  `schema.ckdb`, each field the code sets is declared with a matching type,
  and a query's field is QUERYABLE. In `lint`; tests/run plants a type the
  file lacks and a field it lacks.
- [ ] The release gate compares the file with production
  (`cktool export-schema --environment production`, a management token in
  the keychain or the secret store, never in the repository) and fails with
  what is missing and how to deploy it: development is brought to the file
  (`cktool import-schema`, development only), then the console's Deploy
  Schema Changes, as cktool can't deploy to production.
- [ ] A scheduled CI run does the same comparison weekly, so a production
  schema someone changed by hand is found without a release.
- [ ] adopt-practices finds CloudKit (an `iCloud.` container in the
  entitlements), exports the schema file once and asks for the token; the
  same shape for other backends an app writes to (Firebase rules and
  indexes, Supabase migrations): the production side is read and compared
  before a release, never assumed.
- [ ] A line in the walk checklist (devices.md): a feature that talks to a
  backend is walked once on a TestFlight or store build, which uses
  production, not only on a build from Xcode.

## Known gaps

Things the docs describe that aren't built yet, or that only hold by
convention. Each one leaves this list when it's built.

- The "never lower a coverage floor" check needs `PRACTICES_BASE_REF`, which
  `actions/rust-coverage` sets. Locally it only runs if you set it.
- "A changelog line in the same commit" and "released sections never
  change" are conventions; their CI checks come with phase 2.
- `check-size` finds the inline test module with an awk pattern at column 0.
  A test module indented or after other attributes counts as code (it fails
  safe). The `syn` version is phase 5.
- The magic-number rule is a convention outside Crake until `lint-literals`
  is published (phase 5).
- Scenario suites (one test per scenario, run everywhere) are a documented
  pattern; the shared macro is phase 4.
- Typed values (`ui/pickers.md`) are a project's own script until
  `check-ui` measures them (phase 7).

## Every rule a machine can check, a gate

The rule since 1.6.0 (CLAUDE.md): a rule a script can decide is enforced
by one the agent can't skip, and its findings go back to the agent. The
audit of 2026-11-15 classified every rule ([ENFORCEMENT.md](ENFORCEMENT.md),
its counts line says how many stand where today). The todo and partial
rows are this list's source; the most valuable first.

- **Holes in what already runs** (each found by reading the script, not
  its doc):
  - [x] `lint` runs clippy without `-D warnings`, and nothing checks that
    `[workspace.lints]` and each crate's `[lints] workspace = true` exist:
    a project that never pasted Cargo-lints.toml passes with warnings.
    `check-warnings` checks both (1.30.0).
  - [ ] Coverage floors: a crate missing from `coverage-floors` is never
    measured, and deleting a crate's line gets past "never lowered".
  - [ ] `lint` skips a `lint.d` file that isn't executable, silently.
  - [ ] The rest of the file lists in lib.sh (`rust`, `js`, `voice`,
    `copy`, `permission`, `motion`, `xcode`, `drawn_files`) and the
    pre-commit hook's staged list take git's quoted paths: a Swift file
    named with a letter outside ASCII (`Noční.swift`) is refused by
    check-permission-words as unreadable ("No such file"), not checked.
    The english, size, simple, types, scratch and site lists already read
    them with `core.quotePath=false` (found 2026-11-28).
  - [x] `disk-guard` does nothing without a Cargo.toml: Xcode and Gradle
    builds have no disk floor (done 4 Dec 2026, "One rule, every stack").
  - [ ] `actions/rust-lint` puts the private-terms secret in the
    environment of the step that runs clippy ("Secrets reach only the
    steps that need them").
- **Common:**
  - [x] `bin/install` ends with what is off and how to turn it on
    (1.23.0).
  - [ ] `bin/install` ends with what changed since the version the project
    had: each changelog entry that asks for work, marked as such in
    CHANGELOG.md, and nothing else. Today it copies the changelog and
    says nothing, so a project learns from a check that fails: 1.24.4's
    `check-bands` needs a script of the project's own (the owner,
    2026-12-01).
  - [ ] `bin/install --private`, for someone else's repository: the kit's
    paths go to `.git/info/exclude`, claude-hook is wired all the same,
    and a pre-push check refuses a branch that holds any of them.
  - [ ] A push to a fork checked against the agreed fork owner, commit
    email and `gh` account (common/outside-projects.md).
  - [ ] check-commit-msg: the Co-Authored-By trailer parses
    (`git interpret-trailers --parse`), subjects stay under 72 characters,
    no `feat:`/`fix:` prefixes.
  - [ ] The commit identity: `user.email` set and equal to a `GIT_EMAIL`
    in `.practices/config`.
  - [ ] The changelog's shape: the five headings, `- **headline** body`,
    and a lockfile change comes with an Unreleased line.
  - [ ] A workflow lint: third-party actions pinned by SHA, no secrets in
    the environment of build steps, `run_attempt` in artifact names, no
    test retries, `cancel-in-progress: false` on release workflows.
  - [ ] claude-hook's PreToolUse refuses more than App Store uploads
    (all it refuses today):
    - heavy commands without `nice -n 19`, a `CARGO_TARGET_DIR` or
      `--target-dir` override, and wiping a simulator or emulator that
      isn't on the demo list;
    - a command that polls a `*.lock` path in a loop ("Only the lock's
      own script waits for the lock");
    - booting a second simulator while one is booted ("Simulators run
      one at a time until the machine is measured"), and an edit to a
      shell script a running process executes ("Don't edit a script
      while it runs").
  - [ ] Releases (common/releases.md, mobile/releases.md) and mobile CI
    have no script in the kit yet: phase 2's release script carries them.
  - [ ] A Stop hook's slow gate skips while its lock is held, and when
    nothing it checks changed since its last clean run (common/gates.md).
  - [ ] The kit's slow gates (check-ui, check-ui-tests) print each
    phase's time and the total (common/gates.md, "A slow gate prints each
    phase's time").
  - [x] check-voice reads JSX text between tags (1.6.1).
  - [x] check-voice reads the copy on design boards and web pages, in
    each element's lang, and takes COPY_LANG for copy that names none
    (1.7.3).
  - [ ] check-voice knows more languages' we-words than English and
    Czech.
  - [x] Code is in English: `check-english` reads names, paths and
    key-shaped strings, with the project's word list (1.19.0).
  - [ ] check-english reads comments and developer docs: a comment's
    words against the word list, its quoted copy left out.
  - [ ] check-english reads Android `strings.xml` names, Objective-C and
    Dart, and ships word lists for more languages than Czech.
  - [x] Simple code: `check-simple` holds the ceilings, early returns
    and "take what you use"; `check-contracts` asks the claude CLI which
    guards the callees' docs and the OpenAPI specification rule out, and
    checks each language's redundant-condition rule is on (1.20.0).
  - [x] Typed code: `check-types` finds maps, strings, numbers, lists and
    pairs where a type belongs, in Kotlin, Java, Swift, JavaScript,
    TypeScript and Rust (1.24.0).
  - [x] What a check writes: `scratch` and `check-scratch` (1.24.0).
  - [x] What a check costs: `bench` and `check-cost` (1.24.2).
  - [x] A ceiling while a check runs: `check-contracts` says how many calls
    a run would make, and asks nothing over it (1.24.2).
  - [x] Dead code in Kotlin and Swift, read together: `check-unused`
    (1.25.0).
  - [ ] check-unused reads Java, enum entries and two declarations of one
    name apart.
  - [ ] check-types reads Go and Python, and a TypeScript project's
    compiler options (`strict`).
  - [x] A product's website: `check-site` reads the prices and system
    versions of a page's JSON-LD against its served text and its
    `llms.txt`, and `robots.txt` (1.21.0).
  - [ ] check-site reads a site built outside git (the deployed URL, or
    a build folder), dates and statuses, and a page without JSON-LD.
  - [ ] check-contracts' first layer for Python (mypy `warn_unreachable`)
    and Go (staticcheck's SA4 checks).
  - [ ] check-contracts on CI: the model layer needs a key in CI; until
    then it runs in pre-commit and claude-hook only.
  - [ ] check-simple counts findings per file: a new finding beside a
    fixed one keeps the count, and slips past the ratchet. Key them by
    function (check-contracts keys them by line since 1.22.0).
  - [x] A ratchet for check-ui and check-copy, per board or file and
    rule, its held findings counted on every run and listed by `--held`
    (1.30.1).
  - [ ] check-ui's and check-copy's ratchets count findings per file and
    rule: a new finding beside a fixed one keeps the count. Key them by
    the finding (element and value, or line) once those keys survive an
    edit.
  - [ ] check-simple reads an early return only at the body's end: a
    loop whose body is one big `if`, and `if … else continue`, pass.
  - [ ] The kit's own scripts meet check-simple (`english-audit.py`'s
    `main` is over the ceilings): run it on scripts/ and fix or record
    them.
  - [x] A check is proven by breaking it once, while it is added, and
    the commit says so: `check-proven` asks for a `Proven:` line
    (1.8.0). Until 2026-11-18 this item asked tests/mutate to keep
    a mutant for every check; tests/mutate and its CI shards are gone.
- **Rust:**
  - [ ] `clippy::allow_attributes` and `allow_attributes_without_reason`
    denied in Cargo-lints.toml.
  - [ ] Fail on a `[[patch.unused]]` in Cargo.lock (a `[patch]` silently
    not applied).
  - [ ] A case-clash check for every project (`git ls-files` folded to
    lower case has no duplicates).
- **Mobile, from App Review** ([mobile/app-review.md](mobile/app-review.md),
  three rejections of an iPhone app in November 2026):
  - [x] `check-permission-words`, `check-xcode`, `check-ios-artefact`
    and `check-ui-tests`, in lint, claude-hook and pre-commit, each with
    its planted faults in `tests/run` (1.9.0).
  - [x] check-ios-artefact before the agent's upload: claude-hook's
    PreToolUse refuses `-exportArchive` to `upload`, `altool` and
    `iTMSTransporter` uploads of a failing or unnamed build (1.13.0).
  - [ ] check-ios-artefact before every other upload: phase 2's release
    script, the reusable mobile release workflow, and fastlane's
    `pilot`/`deliver` (no build path in the command to read).
  - [ ] check-ui-tests reads Espresso and Maestro tests, and a dark-mode
    run (Detox, Playwright and GPUI under "One rule, every stack").
  - [x] Every screen state audited: each launch switch in the app's
    code is passed by an audited test, an audit exception names its
    element, and each audited screen keeps its picture (1.15.0).
  - [ ] Each screen's main button asserted on screen, checked against
    the same list of states.
  - [ ] Spacing measured, not only looked at: a UI test helper that
    fails when a text's frame comes closer than N pt to its row's edges
    (the row a wrapped line touched, 25 Nov 2026).
  - [ ] check-permission-words follows a view to the file that asks for
    the permission, so a bare "Allow" there is found too.
  - [x] Every shipped language audited for cut-off text: `check-cutoff`
    reads each language's pictures with macOS's text recognition, and
    `check-ui-tests` asks for the language from the environment and a
    script that runs it (1.28.0; three Czech texts cut short on a
    phone, 2 Dec 2026).
  - [ ] check-ui-tests checks that the script runs `check-cutoff` for every
    language the String Catalogs ship, not only for one.
  - [ ] Text clipped without an ellipsis (cut by its frame, a line hidden
    below its box) found on the pictures too.
- **Mobile, from a phone in an elevator** (25 Nov 2026: a home screen
  stuck on its placeholder, its glow cut off, and a chart that flickered
  on each tap):
  - [x] `check-motion` (Swift), the offline UI test in `check-ui-tests`,
    and `check-shots --only-top` (1.14.0).
  - [x] `check-asked`: the agent's last message asks nothing in prose that
    belonged in the question dialog (the Stop hook reads the transcript)
    (1.17.1; the rule came in 1.17.0, as review)
  - [ ] check-asked sees a question worded as a statement ("I'll wait for
    your choice"), and a dialog step that doesn't stand alone
  - [ ] check-motion reads Kotlin and Compose (`animate*AsState`,
    `animateColorAsState` keyed on a selection) and the web (a CSS
    `transition` on a `selected` or `aria-selected` rule).
  - [ ] check-views stripe sees a stripe drawn as a sibling view in an
    HStack, or as a gradient; check-ui the same on boards.
  - [ ] check-page reviewed finds a screen mock drawn without
    `data-mock` (a phone-shaped frame), and ties a record to a critique
    kept beside the page, so a hash can't be written without one.
  - [ ] check-page reviewed hashes what a live mock does, not only its
    markup: the page's own scripts and styles that drive it go into the
    hash. Jay's round 13 (8 Dec 2026) redrew a live mock's fill twice
    after its review, and every one of its 24 mock hashes stayed the
    same, so a record would have matched a motion nobody reviewed (found
    by the round's reviewer). Until then, a live mock's record says which
    script it covers. tests/run plants a reviewed page whose script then
    changes, and check-page must fail it.
  - [ ] check-ui measures a sign beside a label on its ink, not its box:
    a key sign (⌘ ⇧ ↩ ⌫), an arrow or a mark set beside words in a button
    or a row keeps its ink's middle within 1 px of the label's middle (the
    x-height's for lowercase, the caps' for capitals), measured on canvas
    in the face it renders in, a fallback included; and the gap between
    them is measured ink to ink, alike in alike buttons. Jay's round 14
    (8 Dec 2026): Deny's ↩ sat 2.1 px above "eny"'s middle and its gap read
    16.2 px against 13.4 px for ⌘D in the next button. Every box was
    centred, so check-ui and two review passes let it through, and the
    owner saw it. tests/run plants a ↩ 2 px high and one 1 px off, which
    passes.
  - [ ] check-views stack sees alike buttons of two styles that draw the
    same (two names for one look), and a pair split across two views.
  - [ ] check-views menu reads Kotlin and Compose (`DropdownMenu` over a
    range or a list) and a long `Menu` of literal choices.
  - [ ] check-views load reads Kotlin, Compose and the web.
  - [x] A way back on every step (`check-ui` step), a tap that ends typing
    (`check-views` tap), the held-open island (`check-ui` island,
    `check-ui-tests`, `check-surface`) (1.26.0).
  - [ ] check-ui flow compares more than the header (a footer, a progress
    bar), and flows with no step line or data-flow.
  - [ ] check-ui-tests counts a surface's states against its tests.
  - [ ] check-views tap reads UIKit, Kotlin, Compose and React Native.
  - [ ] check-views back reads a sheet's drag down, VoiceOver's escape,
        Kotlin, Compose and the web.
  - [ ] check-views follows a string to its Text: a `tr("a · b")` or
    `String(localized:)` assigned to a name and shown with `Text(name)`,
    and a catalogue translation that adds a separator its source lacks;
    then Kotlin and Compose (`Text("a · b")` without `maxLines = 1`).
  - [ ] A placeholder ends, as a check: a UI test pattern that holds the
    content back with a launch argument and asserts the message and its
    retry button; check-ui-tests asks for one, like the offline launch.
  - [ ] The offline UI test checked from the app's side: the launch
    argument is read in the app's code and routes every request to a
    stub that fails at once (URLProtocol), not only the app's own client.
- **Design scales, from a designer's review** (2 Dec 2026: 30 radii where
  3 were agreed, a corner twice its padding, a ring that leaked, tabs
  ending 8 to 30 pt above the bar):
  - [x] `check-scale`: spacings and radii in Swift and CSS against
    `DESIGN.md`'s scale, and concentric corners in SwiftUI; `check-views`
    ring and end (1.29.0).
  - [x] check-ui loads `DESIGN.md`'s scale and flags every computed
    margin, padding, gap and radius off it on the boards (1.30.0).
  - [x] check-ui concentric: a rounded box against the shape or content
    under each corner on the boards, and its padding even under the
    curve (1.30.0).
  - [x] check-ui near: starts 1 to 4 px apart on neighbouring rows of
    one container (1.30.0).
  - [ ] near, the rest: tops in a row (icons 2 px off one line), and
    the app's own screens at the screenshot gate.
  - [ ] check-scale reads Kotlin and Compose (`.padding(12.dp)`,
    `RoundedCornerShape(8.dp)`), GPUI (`.p(px(12.))`, `.gap(px(8.))`,
    `.rounded(px(6.))`: Crake writes 27 spacing values, 6 Dec 2026) and
    JS style objects.
  - [ ] A column of numbers measured on the boards (`check-ui`): one
    trailing edge and one digit size per column.
  - [ ] The tab bar's end gap measured: a screenshot gate that scrolls
    each tab to its end and compares the last content's distance to the
    bar across tabs.
  - [ ] check-views ring reads CSS: a border or box-shadow in the page's
    colour around an element with a gradient or image background.
- **TypeScript:**
  - [ ] A shared ESLint flat config that projects extend (`curly: all`,
    `no-console`, comments that disable a rule say why). `--max-warnings
    0` is already enforced, by check-warnings (1.30.0).
- **One rule, every stack** (an audit, 4 Dec 2026). The owner builds
  Swift iPhone apps, Rust desktop apps (GPUI), HTML/CSS/JS sites and
  React Native apps, and asked that "the practices should put whatever is
  possible at a generalized level and only technology/platform specific
  stuff, which cannot be transfered - there, at the "lower" level". The
  pattern to follow is check-simple's and check-types': one rule, one
  check, and a reader per language beside it (code_scan.py). check-ui is
  already general (any HTML board), and so are check-voice, check-copy,
  check-english, check-permission-words, check-bands and check-shots
  (any PNGs). Ranked by what it brings to those four stacks:
  - [x] check-size reads every code language (Swift, Kotlin, Java, Go,
    Python, Dart too), and a site's JavaScript without a package.json
    (1.30.0).
  - [x] Coverage floors for every stack: `check-coverage` reads Jest or
    Vitest's json-summary and Swift's `xccov` beside cargo-llvm-cov
    (1.30.0).
  - [ ] Coverage, the rest: Kotlin (Kover), and a kit CI step that runs
    an iPhone app's tests with coverage and passes the .xcresult.
  - [x] One reusable CI workflow for any language but Rust:
    `practices-ci.yml` runs `.practices/bin/ci` (the pushed commits'
    messages, the lint gate, the coverage floors) on one Linux runner
    (1.30.0).
  - [x] The git hooks run the lint gate in every project (done 4 Dec
    2026: pre-commit on any code the kit reads, claude-hook after
    xcodebuild, swift, Gradle, go and pytest too). Until then
    pre-commit ran it only when Rust files (with a Cargo.toml) or JS/TS
    files (with a package.json) were committed, and claude-hook only after
    cargo or npm commands, so in a Swift, Kotlin, Python or plain website
    project check-size, check-warnings and the rest ran only in CI or by
    hand. Found by a docs review on 4 Dec 2026. The gate takes 10–13 s on
    an iPhone app's clone, now paid by each commit of its code.
  - [ ] CI, the rest: rust-ci.yml re-checks pushed commit messages too,
    as practices-ci.yml does through scripts/ci (`--no-verify` gets
    through today; it needs a kit with `.practices/bin/ci`, so it waits a
    release: the `@v1` workflow moves before a project's weekly kit
    update lands); pull request bodies are checked;
    an npm cache saved by main only, once a project's `npm ci` time is
    measured.
  - [x] disk-guard guards every build folder it knows (Xcode's
    DerivedData, Gradle, `node_modules`, `.next`), not only Cargo's
    (1.30.0).
  - [ ] A selection switches at once, on the boards: `check-ui` flips
    `aria-selected`/`aria-current` and fails on a transition between the
    two states (the web and every board); readers for React Native
    (`Animated`, Reanimated) and Compose after it.
  - [x] "A rule is an error" verified for every stack: `check-warnings`
    reads Cargo's `[workspace.lints]`, ESLint's `--max-warnings 0`,
    Xcode's and Swift packages' warnings as errors, and Kotlin's
    `allWarningsAsErrors` (1.30.0).
  - [x] check-unused reads TypeScript and Rust: an export nobody imports,
    a `pub` item no crate of the workspace names (1.30.0).
  - [x] Escapes counted in one place, for every language:
    `check-unsafe`'s rule (Rust's `unsafe`) beside TypeScript's `any`,
    `@ts-ignore` and `as unknown as`, and Swift's force unwraps and
    `unsafe…` pointers, each allowed only where the project lists it
    (done 4 Dec 2026: common/typed-code.md, "An escape stays where it is
    listed"; Kotlin's `!!` too; `any` stays check-types').
  - [ ] UI tests: check-ui-tests' five asks (language pinned, an
    accessibility audit, the smallest window, the largest text, offline)
    read from Playwright and Detox too, and from GPUI's headless window
    tests; Espresso and Maestro are listed above.
  - [ ] check-cutoff reads its own strings from i18n JSON, Fluent
    (`.ftl`), Android's `strings.xml` and `.strings` files, not only
    `.xcstrings`. It already takes any folder of screenshots.
  - [ ] check-views' rules that boards can't show (tap, load, stretch,
    end, detent, hit) read from React Native's JSX and the web's code;
    the visual ones (join, stack, menu, stripe, back, contrast, lone) are
    already on the boards.
  - [x] Rules filed under one platform that hold on every platform move
    to `common/` or `ui/`, with the platform's how beside them (this
    changes `.practices/rules.md` in every project: a minor version, and
    the changelog says where each went): from `mobile/lifecycle.md`, no
    layout jumps, text takes its container's width, a control fades as
    one piece, a tap outside a field ends typing, explain before a
    permission prompt, a cold-start tap is queued, the first screen never
    waits on the network, the largest text size and reduced motion; from
    `mobile/devices.md`, the service's test environment, a feature is
    walked in the real app, a live switch draws what a fresh start
    draws, a crash report becomes a test, and expected refusals (already
    in `common/crash-reports.md` too); from `mobile/app-review.md`, UI
    tests pin the language, every shipped language audited for cut-off
    text, the smallest window at the largest text, an accessibility
    audit of every screen and state; from `mobile/ci.md` and
    `mobile/releases.md`, toolchains from the project's files, a check
    build publishes nothing, build numbers from the CI run, the
    artefact checked before the store or registry sees it, release notes
    from the changelog; from `rust/` and `typescript/`, size limits,
    errors written for people, magic numbers named, platform code behind
    a small interface with a test double, every disabled lint counted, no
    real network in tests, a timeout is not a fix. What stays per
    platform: entitlements, the App Store's devices and TestFlight, the
    privacy cover and modals on backgrounding, Android's string faces,
    GPUI's clipping, Cargo's workspace, the C runtime on Windows (done 4
    Dec 2026: 34 rules moved, seven merged into another, a new
    `ui/behaviour.md`; CHANGELOG.md lists where each went).
- **Motion and craft, from seven UI videos** (4 Dec 2026; the owner
  chose all four groups, and found a new app with no screen transitions
  "boring"):
  - [x] A ratchet for check-motion (`.practices/motion-baseline`,
    ratchet.py), so a new motion rule holds an app's findings from
    before it instead of failing its next commit (1.33.0).
  - [x] A change of place moves, in the direction of travel
    (`ui/behaviour.md`): `check-motion` (place) finds a Swift view that
    swaps screens on a page, step or route state nothing animates
    (1.30.0).
  - [ ] check-motion place reads Compose (`when (screen)` with no
    `AnimatedContent`), React Native and the web.
  - [x] Motion starts fast and lands soft (the owner, 4 Dec 2026, from a
    video: animations "are not meant to be linear but … start fast and
    ease out"): `check-motion` (ease) finds `.linear` in `withAnimation`
    or `.animation`, Compose's `LinearEasing`, React Native's
    `Easing.linear` and a CSS transition timed `linear`, in Swift and
    the new `MOTION_OTHER_FILES`; a repeated animation is continuous and
    passes, any other is marked `continuous` (1.33.0).
  - [x] Nothing enters from scale 0 (about 0.97 and a fade):
    `check-motion` (enter) finds SwiftUI's `.transition(.scale)`, Compose's
    `scaleIn()`, Reanimated's `ZoomIn` and a CSS `scale(0)` an element
    enters from (1.33.0).
  - [x] Interface transitions under about 300 ms unless marked:
    `check-motion` (duration) finds a written duration over 300 ms
    (a fixed limit) in SwiftUI, UIKit, Compose, React Native and CSS;
    springs and SwiftUI's unwritten 0.35 s aren't read (1.33.0).
  - [x] A press answers in the same frame: `check-motion` (press) finds a
    SwiftUI press state or a Compose `collectIsPressedAsState()` animated
    with a delay or over 150 ms (1.33.0).
  - [ ] check-motion press reads CSS `:active` (the transition on its
    element) and React Native's Pressable.
  - [ ] check-ui geometry: more space above a heading than below; a
    button's side padding at least its top; a destructive button kept
    away from the main one; an overflowing horizontal scroller fades at
    its edge.
  - [ ] check-ui tells of generated design: too many font families or
    monospace faces, full stops in titles, all-caps subtitles, em dashes
    in interface copy, "it's not X, it's Y", three feature cards in a
    row, a bento grid, sparkle icons, purple on black, made-up
    testimonials; each deliberate one marked with its reason.
  - [ ] Candidates, after the motion rules (the owner, 5 Dec 2026: the
    tips from the same videos that no group held go on the roadmap;
    each becomes a rule only with an incident or a check that can
    fail):
    - from "20 practical design tips": greys tinted slightly toward the
      palette's hue; brand colours toned down in dark mode; a field's
      label above it, never only a placeholder; text of mixed sizes on
      one baseline; a call to action in every empty state;
    - from "10 niche design hacks": a menu or popover grows from the
      control that opened it (in the text of ui/behaviour.md's "A
      change of place moves", with no check of its own); a few faint
      layered shadows rather than one big one (already "Tone, not
      outlines" in ui/visual-craft.md; nothing counts the layers);
      borders as a see-through tint of what's under them,
      never an opaque grey over colour; an icon centred by eye (a play
      triangle nudged toward its point); a headline balanced so it
      doesn't end on one word.
    - from more UI videos the owner sent (5 Dec 2026), measurable on
      boards or in code:
      - space inside a group is smaller than between groups (a label
        to its field under a section's gap), and a box's padding grows
        with the type it holds: a button's side padding is its top
        padding plus half of (line height − cap height), the padding in
        em so it scales with the text, and an icon inside it pulled in
        by a negative margin of (top − side) so it sits the same
        distance from both edges;
      - what can be tapped looks tappable: a link inside running text
        is underlined, and the current tab is marked (an industry
        usability study found flat pages took 22% longer). The one main
        action as a filled button is already the action rule
        (check-views and check-ui action);
      - motion: actions from the keyboard and controls used many times
        a minute aren't animated; a hover effect sits inside
        `@media (hover: hover)`; something moving across the screen
        eases in and out, while entering and leaving ease out;
    - typography, from a UI video the owner sent (6 Dec 2026):
      - quotes and apostrophes are typographic in what people read
        (’ “ ” in English, „ “ in Czech, « » or “ ” in Spanish), never
        straight: a check-copy rule over strings files and page text.
        The incident: a product's site showed 1,010 straight quotes on
        39 pages and its app strings 155, against 5 curly ones;
      - a tab or segment reserves its bold width (a hidden bold copy
        in the same grid cell), so selecting one moves nothing: one
        more case of "No layout jumps". check-ui state catches it only
        for a class in `UI_STATES`; flipping `aria-selected` is the
        selection item under "One rule, every stack";
      - labels and buttons trim the font's space above and below the
        letters (`text-box: trim-both cap alphabetic`), so a label is
        centred on its letters, not on its line box;
      - an underline clears descenders (`text-underline-offset` about
        0.2em); a superscript doesn't push its lines apart
        (`line-height: 0`);
      - a file name is cut in the middle so its extension shows; long
        titles on cards are capped at two lines (`line-clamp`) so the
        cards keep one height; narrow columns hyphenate
        (`hyphens: auto`, with the page's `lang`); an acronym in a
        sentence is set in small caps, not shouting capitals.
- **UI:** the next checks for `check-ui`, in phase 7 above.
  - [x] A commit that changes an existing board names its before/after
    page (`check-commit-msg`, 1.6.2).
  - [ ] A `before-after` script: renders a board's object (a selector) at
    HEAD and in the working tree, both themes, at the device's pixel
    ratio, and writes the page the trailer names. Include
    [the same interaction on both sides](#next-check-the-drawing-in-motion-and-in-context-crake-14-dec-2026).
  - [ ] Every control on a board records an event or only navigates: a
    check matches each button's label to the spec's event table or a
    `data-nav` mark.
  - [ ] State × event: a test pattern for a project's reference engine
    that fails on a pair the engine doesn't define.
  - [x] Type: text drawn in a system fallback (`fallback`) and times in
    proportional figures (`tabular`), in check-ui (1.11.0).
  - [ ] Type roles: a page declares its faces' roles (`meta type-roles`,
    `data-role`) and check-ui compares each element's face with its role.
  - [ ] A face change keeps the ink: small text's ink on a derived board
    against the board it came from, within 5 %.
  - [x] `check-page`: a proposal page read at 375 and 390 px, as the
    owner reads it on a phone: sideways scroll, a one-letter word at a
    line's end where its language ties it, images past the screen or
    blurred past 2x, the doctype, charset and language (1.12.0).
  - [ ] check-page measures the rest a script can: a before/after pair
    taller than one 812 px screen at 375 px, and a page's weight (about
    1 MB).
  - [ ] Scops' screenshot match as a kit script: boards rendered in one
    Chrome and app shots, each kept under a key of what it is made of,
    `--only` for iterating, each phase timed, each line of text measured
    and not only the paragraph's box (common/gates.md,
    ui/design-before-build.md). Until then it lives in that project.
  - [x] A row is as tall as what it holds: `check-bands` on the pictures,
    `check-views` (stretch) on Screen Time names (1.24.4).
  - [ ] check-bands runs on design boards too, on check-ui's own
    screenshots (Compact, not breathy).
  - [ ] check-ui-tests reads states chosen by a value after a switch
    (`-AcmeMoment stepped`): on 30 Nov 2026 four of one app's five values
    were never audited, and the gate saw only the switch.
  - [ ] check-shots takes a dither tolerance (`--dither 2`), so it can
    serve as a screenshot gate's switch guard (ui/design-before-build.md,
    "A screenshot gate launches the app once").
