# Roadmap

What's built, what comes next, and what the docs promise that isn't built
yet. Each later phase starts when a second project needs it, so every
practice has two users before it's called shared. Crake (public,
[github.com/dorhawk-software/crake](https://github.com/dorhawk-software/crake))
is the source of everything Rust here; its commit links are in each doc.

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
  in one builder chain (Unreleased)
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
- [ ] Crake switched to the kit, with no loss in what its CI catches; then
  the `v1` tag
- [ ] tern adopts it ([the adopt guide](guides/adopt-in-a-rust-project.md))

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
    Each check has a planted fault in `tests/run` and a mutant in
    `tests/mutate` (1.6.0; the stored mutants were dropped on
    2026-11-18, each check now broken once while it is added). ink: one hue per glyph (1.6.3). inset: what
    covers an edge takes room from the padding (1.6.5).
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
    reduced motion (Unreleased).
  - [x] A resize never shows a squashed frame: squash, words drawn
    scaled out of their shape, now or by a `@keyframes` rule
    (Unreleased). A transition to a scaled state isn't read yet.
  - [x] One object, one drawing: object, every appearance of a
    `data-object` drawn with the same line weight in screen pixels, the
    same proportions and its corners scaled with it, across boards
    (Unreleased).
  - [ ] object, the rest: drawings from the same symbol (`<use href>`)
    read as one object without a `data-object`.
  - [ ] Motion with reduced motion, the rest: finite animations and
    transitions that still play, SVG `<animate>` loops, generic spinners.
  - [ ] `check-copy` reads a board as written: text a script writes at
    load isn't read. Read the rendered DOM where `check-ui` renders.
  - [ ] A click-through test of a prototype: each `data-fact` first shown
    after the step that collects it (ui/design-before-build.md, "Every
    fact a screen uses was entered earlier").
  - [ ] The next checks, most value for least effort (the 2026-11-15
    audit, [ENFORCEMENT.md](ENFORCEMENT.md)): values off the project's
    spacing and type scale; a border census (borders and inset rings that aren't focus or
    a checkbox, nested cards); leftover text (TODO, lorem, "Option A");
    the face that actually renders (CDP `CSS.getPlatformFontsForNode`);
    one shadow recipe per elevation and a declared light direction;
    a row partly covered
    by a drawing; one stroke cap and width per icon family; grain where
    the identity declares texture.
  - [x] family: an icon font's glyph, a stock set's drawing by its name,
    and a glyph outside the family a board declares; git-ignored boards
    and pages measured too (Unreleased).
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
  screen: `check-views` detent (Unreleased).
- [ ] check-views detent follows a view made in another file into the
  sheet (`Sheet(…).presentationDetents([.height(h)])`), and reads Kotlin
  and Compose (`ModalBottomSheet` without `verticalScroll`).
- [x] A plain-style button takes taps on its whole frame: `check-views`
  hit (Unreleased).
- [ ] check-views hit sees a `.buttonStyle(.plain)` set on a container
  around its buttons, and a label of several views; then Compose (a
  `clickable` on a child smaller than its row).
- [x] Text meets its contrast in the app's code: `check-views` contrast,
  on colour constants and the background in a text's own chain
  (Unreleased).
- [ ] check-views contrast reads asset-catalog colours (`Color("Name")`,
  the `.colorset`'s JSON per theme), composites a colour with `.opacity`
  over the ground under it, and follows a ButtonStyle's text into the
  caller's `Text` and a ground a parent view draws.
- [ ] check-views contrast measures at the smallest Dynamic Type size an
  app allows, and reads Kotlin and Compose (`Color(0xFF…)` constants,
  `Text(color =)` on a `background(…)`).
- [x] A line that breaks stays one block: `check-views` lone and
  `check-ui` lone (Unreleased).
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
  `check-views` and `check-ui` (action), Unreleased.
- [ ] check-views action reads a card in the action colour sized by its
  content, and two primaries drawn by two views of one screen; check-ui
  counts primaries on a board with no phone frame; then Compose.
- [x] A palette budget: neutrals plus the declared accents, content brings
  the colour; no pure black or white for text or page unless the identity
  records why (57 and 32 brands). `check-views` and `check-ui` (palette),
  Unreleased.
- [ ] check-views palette follows text set in a constant, and check-ui
  reads icons' colours and CSS gradients; then Compose.
- [x] One button shape, recorded once in the identity (pill or rectangle; 52
  and 36 brands, both say never mix), and one radius per role (88, 32).
  `check-views` and `check-ui` (shape), Unreleased.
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
  checks), and every colour of the code a token there (Unreleased).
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
- [ ] check-scale reads GPUI's spacing and radii: `.p(px(12.))`,
  `.gap(px(8.))`, `.rounded(px(6.))` and the like against DESIGN.md's
  steps. Crake writes 27 spacing values; only review sees it.
- [ ] check-views reads GPUI (contrast of `text_color` on `bg`, button
  shapes, the action colour, the palette) and check-motion GPUI's
  animations (`Animation::new(Duration::…)`, an ease). Until then a GPUI
  app's views and motion are checked by review only.
- [ ] check-ui's action and palette rules take a desktop window as a
  screen: Crake's boards draw windows, with no `data-frame` or `.phone`,
  so the rules left out all 8 ("8 boards marking no screen"). A
  `data-frame="window"`, or a window frame read by its shape.
- [ ] check-ui (shape) leaves out `role="switch"`: it read the tray
  panel's four tunnel switches (the platform's pill) as buttons off
  `rounded.button`. An icon-only round button (a window's ×) may want
  its own role too.
- [ ] One reader for DESIGN.md's front matter: check-ui's scale reader
  (`ui-scale.mjs`) drops a quoted step name (`"8": 8px`) without a word,
  and then says "the scale declares no spacing steps", while
  check-design's reader accepts it. Read it as YAML, or refuse what it
  can't read.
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
- [ ] Once the owner agrees Jay's search: ui/search.md (What, Why,
  Apply, Check) from the union of both projects' rules and findings,
  each with its incident.
- [ ] The checks a script can run (on boards and in the code), each
  with a planted fault in tests/run and a row in ENFORCEMENT.md; the
  rest named as review.

## Known gaps

Things the docs describe that aren't built yet, or that only hold by
convention. Each one leaves this list when it's built.

- The actions, the reusable workflows, the sync and the plugin (phase 1,
  above) are being built. Until then, the CI snippets in the guides and
  the example's workflows refer to them by their coming names.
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
    `check-warnings` checks both (Unreleased).
  - [ ] Coverage floors: a crate missing from `coverage-floors` is never
    measured, and deleting a crate's line gets past "never lowered".
  - [ ] `lint` skips a `lint.d` file that isn't executable, silently.
  - [ ] The file lists in lib.sh and the pre-commit hook's staged list
    take git's quoted paths: a Swift file named with a letter outside
    ASCII (`Noční.swift`) is refused by check-permission-words as
    unreadable ("No such file"), not checked. check-english reads paths
    unquoted (`core.quotePath=false`); the others should too (found
    2026-11-28).
  - [x] `disk-guard` does nothing without a Cargo.toml: Xcode and Gradle
    builds have no disk floor (done 4 Dec 2026, "One rule, every stack").
  - [ ] `rust-ci.yml` never re-checks pushed commit messages
    (`--no-verify` gets through); pull request bodies aren't checked.
  - [ ] `actions/rust-lint` puts the private-terms secret in the
    environment of the step that runs clippy ("Secrets reach only the
    steps that need them").
- **Common:**
  - [x] `bin/install` ends with what is off and how to turn it on
    (Unreleased).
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
  - [ ] A PreToolUse claude-hook: refuse heavy commands without
    `nice -n 19`, a `CARGO_TARGET_DIR` or `--target-dir` override, and
    wiping a simulator or emulator that isn't on the demo list.
  - [ ] Releases (common/releases.md, mobile/releases.md) and mobile CI
    have no script in the kit yet: phase 2's release script carries them.
  - [ ] The PreToolUse claude-hook also refuses a command that polls a
    `*.lock` path in a loop ("Only the lock's own script waits for the
    lock").
  - [ ] A Stop hook's slow gate skips while its lock is held, and when
    nothing it checks changed since its last clean run (common/gates.md).
  - [ ] The PreToolUse claude-hook also refuses booting a second
    simulator while one is booted ("Simulators run one at a time until
    the machine is measured"), and an edit to a shell script a running
    process executes ("Don't edit a script while it runs").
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
    key-shaped strings, with the project's word list (Unreleased).
  - [ ] check-english reads comments and developer docs: a comment's
    words against the word list, its quoted copy left out.
  - [ ] check-english reads Android `strings.xml` names, Objective-C and
    Dart, and ships word lists for more languages than Czech.
  - [x] Simple code: `check-simple` holds the ceilings, early returns
    and "take what you use"; `check-contracts` asks the claude CLI which
    guards the callees' docs and the OpenAPI specification rule out, and
    checks each language's redundant-condition rule is on (Unreleased).
  - [x] Typed code: `check-types` finds maps, strings, numbers, lists and
    pairs where a type belongs, in Kotlin, Java, Swift, JavaScript,
    TypeScript and Rust (Unreleased).
  - [x] What a check writes: `scratch` and `check-scratch` (Unreleased).
  - [x] What a check costs: `bench` and `check-cost` (Unreleased).
  - [x] A ceiling while a check runs: `check-contracts` says how many calls
    a run would make, and asks nothing over it (Unreleased).
  - [x] Dead code in Kotlin and Swift, read together: `check-unused`
    (Unreleased).
  - [ ] check-unused reads Java, enum entries and two declarations of one
    name apart.
  - [ ] check-types reads Go and Python, and a TypeScript project's
    compiler options (`strict`).
  - [x] A product's website: `check-site` reads the prices and system
    versions of a page's JSON-LD against its served text and its
    `llms.txt`, and `robots.txt` (Unreleased).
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
    (Unreleased).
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
    (Unreleased). Until 2026-11-18 this item asked tests/mutate to keep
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
    its planted faults in `tests/run` (Unreleased).
  - [x] check-ios-artefact before the agent's upload: claude-hook's
    PreToolUse refuses `-exportArchive` to `upload`, `altool` and
    `iTMSTransporter` uploads of a failing or unnamed build (1.13.0).
  - [ ] check-ios-artefact before every other upload: phase 2's release
    script, the reusable mobile release workflow, and fastlane's
    `pilot`/`deliver` (no build path in the command to read).
  - [ ] check-ui-tests reads Espresso, Detox and Maestro tests, and a
    dark-mode run.
  - [x] Every screen state audited: each launch switch in the app's
    code is passed by an audited test, an audit exception names its
    element, and each audited screen keeps its picture (Unreleased).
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
    script that runs it (Unreleased; three Czech texts cut short on a
    phone, 2 Dec 2026).
  - [ ] check-ui-tests checks that the script runs `check-cutoff` for every
    language the String Catalogs ship, not only for one.
  - [ ] Text clipped without an ellipsis (cut by its frame, a line hidden
    below its box) found on the pictures too.
  - [ ] check-cutoff reads `.strings` files, and Android's and the web's
    pictures.
- **Mobile, from a phone in an elevator** (25 Nov 2026: a home screen
  stuck on its placeholder, its glow cut off, and a chart that flickered
  on each tap):
  - [x] `check-motion` (Swift), the offline UI test in `check-ui-tests`,
    and `check-shots --only-top` (Unreleased).
  - [x] `check-asked`: the agent's last message asks nothing in prose that
    belonged in the question dialog (the Stop hook reads the transcript)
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
  - [ ] check-views stack sees alike buttons of two styles that draw the
    same (two names for one look), and a pair split across two views.
  - [ ] check-views menu reads Kotlin and Compose (`DropdownMenu` over a
    range or a list) and a long `Menu` of literal choices.
  - [ ] check-views load reads Kotlin, Compose and the web.
  - [x] A way back on every step (`check-ui` step), a tap that ends typing
    (`check-views` tap), the held-open island (`check-ui` island,
    `check-ui-tests`, `check-surface`) (Unreleased).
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
    ring and end (Unreleased).
  - [x] check-ui loads `DESIGN.md`'s scale and flags every computed
    margin, padding, gap and radius off it on the boards (Unreleased).
  - [x] check-ui concentric: a rounded box against the shape or content
    under each corner on the boards, and its padding even under the
    curve (Unreleased).
  - [x] check-ui near: starts 1 to 4 px apart on neighbouring rows of
    one container (Unreleased).
  - [ ] near, the rest: tops in a row (icons 2 px off one line), and
    the app's own screens at the screenshot gate.
  - [ ] check-scale reads Kotlin and Compose (`.padding(12.dp)`,
    `RoundedCornerShape(8.dp)`), GPUI (`px(12.)`) and JS style objects.
  - [ ] A column of numbers measured on the boards (`check-ui`): one
    trailing edge and one digit size per column.
  - [ ] The tab bar's end gap measured: a screenshot gate that scrolls
    each tab to its end and compares the last content's distance to the
    bar across tabs.
  - [ ] check-views ring reads CSS: a border or box-shadow in the page's
    colour around an element with a gradient or image background.
- **TypeScript:**
  - [ ] A shared ESLint flat config (`curly: all`, `no-console`, comments
    that disable a rule say why, `--max-warnings 0`). The reusable CI
    workflow that runs `.practices/bin/lint` is `practices-ci.yml`
    (4 Dec 2026).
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
    (Unreleased).
  - [x] Coverage floors for every stack: `check-coverage` reads Jest or
    Vitest's json-summary and Swift's `xccov` beside cargo-llvm-cov
    (Unreleased).
  - [ ] Coverage, the rest: Kotlin (Kover), and a kit CI step that runs
    an iPhone app's tests with coverage and passes the .xcresult.
  - [x] One reusable CI workflow for any language but Rust:
    `practices-ci.yml` runs `.practices/bin/ci` (the pushed commits'
    messages, the lint gate, the coverage floors) on one Linux runner
    (Unreleased).
  - [x] The git hooks run the lint gate in every project (done 4 Dec
    2026: pre-commit on any code the kit reads, claude-hook after
    xcodebuild, swift, Gradle, go and pytest too). Until then
    pre-commit ran it only when Rust files (with a Cargo.toml) or JS/TS
    files (with a package.json) were committed, and claude-hook only after
    cargo or npm commands, so in a Swift, Kotlin, Python or plain website
    project check-size, check-warnings and the rest ran only in CI or by
    hand. Found by a docs review on 4 Dec 2026. The gate takes 10–13 s on
    an iPhone app's clone, now paid by each commit of its code.
  - [ ] CI, the rest: rust-ci.yml re-checks pushed commit messages too
    (it needs a kit with `.practices/bin/ci`, so it waits a release:
    the `@v1` workflow moves before a project's weekly kit update lands);
    an npm cache saved by main only, once a project's `npm ci` time is
    measured.
  - [x] disk-guard guards every build folder it knows (Xcode's
    DerivedData, Gradle, `node_modules`, `.next`), not only Cargo's
    (Unreleased).
  - [ ] A selection switches at once, on the boards: `check-ui` flips
    `aria-selected`/`aria-current` and fails on a transition between the
    two states (the web and every board); readers for React Native
    (`Animated`, Reanimated) and Compose after it.
  - [x] "A rule is an error" verified for every stack: `check-warnings`
    reads Cargo's `[workspace.lints]`, ESLint's `--max-warnings 0`,
    Xcode's and Swift packages' warnings as errors, and Kotlin's
    `allWarningsAsErrors` (Unreleased).
  - [x] check-unused reads TypeScript and Rust: an export nobody imports,
    a `pub` item no crate of the workspace names (Unreleased).
  - [ ] check-unused knows App Intents: an iPhone app's AppShortcutsProvider
    and SetFocusFilterIntent members (appShortcuts, displayRepresentation,
    makeConfiguration…) are called by the system, and read as dead today
    (11 findings on an app's clone, 4 Dec 2026).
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
  - [ ] check-cutoff takes any screenshots (it already reads a PNG
    folder) and its own strings from i18n JSON, Fluent (`.ftl`) and
    `strings.xml`, not only `.xcstrings`.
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
    before it instead of failing its next commit (Unreleased).
  - [x] A change of place moves, in the direction of travel
    (`ui/behaviour.md`): `check-motion` (place) finds a Swift view that
    swaps screens on a page, step or route state nothing animates
    (Unreleased).
  - [ ] check-motion place reads Compose (`when (screen)` with no
    `AnimatedContent`), React Native and the web.
  - [x] Motion starts fast and lands soft (the owner, 4 Dec 2026, from a
    video: animations "are not meant to be linear but … start fast and
    ease out"): `check-motion` (ease) finds `.linear` in `withAnimation`
    or `.animation`, Compose's `LinearEasing`, React Native's
    `Easing.linear` and a CSS transition timed `linear`, in Swift and
    the new `MOTION_OTHER_FILES`; a repeated animation is continuous and
    passes, any other is marked `continuous` (Unreleased).
  - [x] Nothing enters from scale 0 (about 0.97 and a fade):
    `check-motion` (enter) finds SwiftUI's `.transition(.scale)`, Compose's
    `scaleIn()`, Reanimated's `ZoomIn` and a CSS `scale(0)` an element
    enters from (Unreleased).
  - [x] Interface transitions under about 300 ms unless marked:
    `check-motion` (duration) finds a written duration over 300 ms
    (a fixed limit) in SwiftUI, UIKit, Compose, React Native and CSS;
    springs and SwiftUI's unwritten 0.35 s aren't read (Unreleased).
  - [x] A press answers in the same frame: `check-motion` (press) finds a
    SwiftUI press state or a Compose `collectIsPressedAsState()` animated
    with a delay or over 150 ms (Unreleased).
  - [ ] check-motion press reads CSS `:active` (the transition on its
    element) and React Native's Pressable.
  - [ ] check-ui geometry: more space above a heading than below; a
    button's side padding at least its top; a destructive button kept
    away from the main one; an overflowing horizontal scroller fades at
    its edge.
  - [ ] check-ui tells of generated design: too many font families or
    monospace faces, full stops in titles, all-caps subtitles, each
    deliberate one marked with its reason.
  - [ ] Candidates, after the motion rules (the owner, 5 Dec 2026: the
    tips from the same videos that no group held go on the roadmap;
    each becomes a rule only with an incident or a check that can
    fail):
    - from "20 practical design tips": greys tinted slightly toward the
      palette's hue; brand colours toned down in dark mode; a field's
      label above it, never only a placeholder; text of mixed sizes on
      one baseline; a call to action in every empty state;
    - from "10 niche design hacks": a menu or popover grows from the
      control that opened it; a few faint layered shadows rather than
      one big one; borders as a see-through tint of what's under them,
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
      - what can be tapped looks tappable: the one main action is a
        filled button, a link inside running text is underlined, and
        the current tab is marked (an industry usability study found
        flat pages took 22% longer);
      - motion: actions from the keyboard and controls used many times
        a minute aren't animated; a hover effect sits inside
        `@media (hover: hover)`; something moving across the screen
        eases in and out, while entering and leaving ease out;
      - more tells for "check-ui tells of generated design" above: em
        dashes in interface copy, "it's not X, it's Y", three feature
        cards in a row, a bento grid, sparkle icons, purple on black,
        made-up testimonials.
    - typography, from a UI video the owner sent (6 Dec 2026):
      - quotes and apostrophes are typographic in what people read
        (’ “ ” in English, „ “ in Czech, « » or “ ” in Spanish), never
        straight: a check-copy rule over strings files and page text.
        The incident: a product's site showed 1,010 straight quotes on
        39 pages and its app strings 155, against 5 curly ones;
      - a tab or segment reserves its bold width (a hidden bold copy
        in the same grid cell), so selecting one moves nothing: one
        more case of "No layout jumps";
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
    ratio, and writes the page the trailer names.
  - [ ] Every control on a board records an event or only navigates: a
    check matches each button's label to the spec's event table or a
    `data-nav` mark.
  - [ ] A pixel match measures each line of text, not only the
    paragraph's box.
  - [ ] State × event: a test pattern for a project's reference engine
    that fails on a pair the engine doesn't define.
  - [x] Type: text drawn in a system fallback (`fallback`) and times in
    proportional figures (`tabular`), in check-ui (Unreleased).
  - [ ] Type roles: a page declares its faces' roles (`meta type-roles`,
    `data-role`) and check-ui compares each element's face with its role.
  - [ ] A face change keeps the ink: small text's ink on a derived board
    against the board it came from, within 5 %.
  - [x] `check-page`: a proposal page read at 375 and 390 px, as the
    owner reads it on a phone: sideways scroll, a one-letter word at a
    line's end where its language ties it, images past the screen or
    blurred past 2x, the doctype, charset and language (Unreleased).
  - [ ] check-page measures the rest a script can: a before/after pair
    taller than one 812 px screen at 375 px, and a page's weight (about
    1 MB).
  - [ ] Scops' screenshot match as a kit script: boards rendered in one
    Chrome and app shots, each kept under a key of what it is made of,
    `--only` for iterating, each phase timed (common/gates.md,
    ui/design-before-build.md). Until then it lives in that project.
  - [x] A row is as tall as what it holds: `check-bands` on the pictures,
    `check-views` (stretch) on Screen Time names (Unreleased).
  - [ ] check-bands runs on design boards too, on check-ui's own
    screenshots (Compact, not breathy).
  - [ ] check-ui-tests reads states chosen by a value after a switch
    (`-AcmeMoment stepped`): on 30 Nov 2026 four of one app's five values
    were never audited, and the gate saw only the switch.
  - [ ] check-shots takes a dither tolerance (`--dither 2`), so it can
    serve as a screenshot gate's switch guard (ui/design-before-build.md,
    "A screenshot gate launches the app once").
