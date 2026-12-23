# How it works

The practices reach a project in four ways: **documents** people and agents
read, a **kit** synced into the project (scripts, the rules agents load,
the docs, the skills), **GitHub Actions** the project calls, and a
**Claude Code plugin** for projects without the kit. This page explains
each, who owns which file, and how a change here reaches every project.

## What flows where

```text
 dorhawk-software/practices                         a project (e.g. tern)
 ─────────────────────────                          ─────────────────────
 common/*.md, ui/*.md, ── bin/install ────────────▶ .practices/docs/*    synced
 rust/*.md, guides/*.md   (or an update PR)         .practices/rules.md  synced
                                                    (CLAUDE.md loads it:
                                                     @.practices/rules.md)
 plugin/skills/* ───────────────────────────────────▶ .claude/skills/*   synced
 scripts/*, hooks/*  ───────────────────────────────▶ .practices/bin/*     synced
                                                    .practices/hooks/*   synced
                                                    .practices/VERSION   synced
 templates/practices-update.yml ── if absent ─────▶ .github/workflows/practices.yml
 templates/config ─────── first install only ─────▶ .practices/config    project's
 rust/templates/* ─────── --templates, if absent ─▶ clippy.toml, deny.toml,
                                                    rust-toolchain.toml,
                                                    .github/dependabot.yml,
                                                    .claude/settings.json  project's

 actions/*, .github/workflows/rust-*.yml ◀── uses: …@v1 ── .github/workflows/*.yml

 templates/claude-settings.json ───── --templates ─▶ .claude/settings.json
                                                    (PreToolUse, PostToolUse, Stop ─▶ .practices/bin/claude-hook)

 .claude-plugin/marketplace.json ◀── /plugin install ── Claude Code
   plugin/ (skills only)

 .github/workflows/practices-update.yml ◀── weekly, from the project ── opens its update PR
```

Every project gets the language-neutral part: `check-private`,
`check-commit-msg` and the git hooks that run them, with nothing to build
and no compiler called. A project with a `Cargo.toml` also gets the Rust
part: the coverage floors file, the templates, and the Rust checks the
pre-commit hook runs when Rust files are committed. A project with a
`package.json` gets the JavaScript and TypeScript part: `tsc --noEmit`,
the npm scripts in `NPM_CHECKS` and the tests in `NPM_TEST`, run when JS
or TS files are committed ([typescript/lints.md](../typescript/lints.md)).
The checks that read code, not a build, each name the languages they
read: file sizes every language the kit knows (Rust, Swift, Kotlin, Java,
Go, Python, JavaScript, TypeScript, Dart); escapes Rust, Swift, Kotlin,
JavaScript and TypeScript; unused code Swift, Kotlin, Rust, JavaScript
and TypeScript; warnings as errors Rust, Xcode, SwiftPM, Kotlin and
JavaScript. Swift and JS/TS folders get coverage floors too, and a project in
any language but Rust gets CI from `practices-ci.yml`. The pre-commit hook
runs the lint gate whenever code in any of these languages is committed,
and `claude-hook` after a build or a test run in any of these stacks.

The same scripts run in four places: by hand, in the git hooks, in the
Claude Code hook, and in CI. A check that passes on your machine passes in
CI for the same reason, and the other way round.

## The kit

`bin/install PROJECT_DIR` copies the kit into the project:

| Path in the project | Owner | Changed by |
| --- | --- | --- |
| `.practices/bin/` | the kit | every `bin/install` or update PR replaces it whole |
| `.practices/hooks/` | the kit | the same |
| `.practices/VERSION` | the kit | the practices commit or tag it came from |
| `.practices/README.md` | the kit | says what's synced and what isn't |
| `.practices/docs/` | the kit | the practices themselves, at this version |
| `.practices/rules.md` | the kit | one line per rule, grouped by practice; CLAUDE.md loads it every session |
| `.practices/skills` | the kit | the names of the kit's skills in `.claude/skills/` |
| `.claude/skills/<kit's>` | the kit | replaced whole; a project's own skill of the same name is kept |
| `CLAUDE.md` | the project | install adds the line `@.practices/rules.md` once, or creates the file with it |
| `.github/workflows/practices.yml` | the project | created once: pulls updates weekly |
| `.practices/config` | the project | created once from [templates/config](../templates/config), then never touched |
| `.practices/coverage-floors` | the project | created once with a header in a Rust project; you add the crates |
| `.practices/size-allowlist` | the project | you, when adopting the size limit ([adopt guide](adopt-in-a-rust-project.md)) |
| `.practices/lint.d/*` | the project | your own extra lint steps |

`bin/install` ends with what is off in this project: the agent's gates
(claude-hook not in `.claude/settings.json`), the git hooks, and in a
project with a UI the cold reads (`check-cold-read`) until
`COLD_READ_SHOTS` is set. Until they are on, the rules are read and
nothing checks them.

Commit `.practices/` whole. The project then works offline, on a fresh
clone, and in CI with no extra download, and an update PR shows exactly what
changed in the scripts and the rules.

**Never edit `.practices/bin`, `docs` or `rules.md` in a project.** The
next update replaces them. Change them here, with a test in `tests/run`,
and release.

### What an agent gets

After `bin/install`, a new agent session in the project has:
1. **Every rule, every session.** CLAUDE.md loads `.practices/rules.md`:
   a line per rule of the stacks the project holds (about 270 rules, 13–14k characters, in December 2026), each group naming its
   file in `.practices/docs/`.
2. **The detail when the task needs it.** The skills in `.claude/skills/`
   (`practices-ui-design`, `practices-testing`, `practices-commits`,
   `practices-releases`, `practices-ci`, `practices-docs`,
   `practices-gate`, `adopt-practices`) trigger on the job and read the
   matching docs.
3. **The gate.** The hooks, unchanged.

A running session doesn't load new rules or skills: `bin/install` ends by
saying to restart it, and so does every update PR. A skill triggers only
when its description matches the task, so every rule that must hold is
also in `rules.md`.

### The scripts

| Script | What it checks or does | Runs in |
| --- | --- | --- |
| `lint` | rustfmt, clippy, cargo deny, cargo machete, then the checks below and `lint.d/*` | Claude hook, pre-commit, CI |
| `check-private` | no name from `dev/private-terms` in files or the message; fails closed | lint, both git hooks |
| `check-voice` | no "we" in the copy people see ([common/voice.md](../common/voice.md)); a quote or a companion's inclusive "we" is marked `practices-allow voice: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-copy` | each language's grammar between words, by that language's rules file ([common/voice.md](../common/voice.md#each-languages-grammar-is-checked)); a word that points ("one of them") with its noun in the same string ([ui/visual-craft.md](../ui/visual-craft.md#a-screen-says-what-it-is-about)); copy names its language, and the language ships its rules; a `data-fact` reads the same on every board; an exception is marked `data-allow="copy: reason"` or `practices-allow copy: reason`; the ratchet `.practices/copy-baseline` (`--write-baseline`, `--held`) | lint, Claude hook (edits, Stop), pre-commit |
| `check-english` | names in English ([common/english-code.md](../common/english-code.md)): no letter outside ASCII in an identifier or a path; with `.practices/foreign-words`, no listed word in an identifier, a path or a key-shaped string (`akce.title`), a translation's value read as copy; an exception is marked `practices-allow english: reason`; the ratchet `.practices/english-baseline` (`--write-baseline`) | lint, Claude hook (edits, Stop), pre-commit |
| `check-simple` | functions under their ceilings, with early returns, taking what they read ([common/simple-code.md](../common/simple-code.md)); an exception is marked `practices-allow simple: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-types` | types that say what they hold ([common/typed-code.md](../common/typed-code.md)); an outside format's files are listed in `.practices/types-boundary`, an exception is marked `practices-allow types: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-unused` | declarations nobody calls ([common/simple-code.md](../common/simple-code.md)): Swift and Kotlin, Rust's `pub` items, JS and TS exports, every language read together; what a framework or another project calls is marked `practices-allow unused:` with its reason, and `.practices/unused-baseline` holds the known ones | lint, Claude hook on Stop, pre-commit |
| `check-scratch` | what scripts write ([common/scratch.md](../common/scratch.md)); an exception is marked `practices-allow scratch: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-cost` | a changed check was benchmarked (`bench`), within its ceilings, and a model is asked only metered ([common/gates.md](../common/gates.md#a-check-is-benchmarked-before-it-ships)); an exception is marked `practices-allow cost: reason` | lint, pre-commit |
| `check-contracts` | no guard against what the called code rules out ([common/simple-code.md](../common/simple-code.md#trust-the-contract)): the languages' redundant-condition rules on, then the claude CLI reads each file against its callees' docs and the OpenAPI specification it names; cached by content, fails closed | lint (CI: the first layer only), Claude hook (Stop), pre-commit |
| `check-site` | a website's facts in the text it serves ([common/product-site.md](../common/product-site.md)): each price and system version a page's JSON-LD claims, the prices in the `llms.txt` beside it, no search or answer crawler shut out by `robots.txt`; an exception is marked `practices-allow site 14.99: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-permission-words` | no "Allow" on a button before a permission prompt ([mobile/app-review.md](../mobile/app-review.md#a-button-that-leads-to-a-permission-prompt-says-continue)); stale catalog entries skipped; a view that asks for a permission names it in every language the string catalogs ship ([ui/visual-craft.md](../ui/visual-craft.md#a-screen-says-what-it-is-about)); an exception is marked `practices-allow permission: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-cold-read` | every screen in `COLD_READ_SHOTS` (its text from `screen-text`, or its screenshot) has a fresh reader's record in `COLD_READ_RECORDS`, its hash the screen's and its verdict clear ([ui/visual-craft.md](../ui/visual-craft.md#a-screen-says-what-it-is-about)); off, and saying so, while `COLD_READ_SHOTS` is empty | lint, Claude hook (edits, Stop), pre-commit |
| `check-xcode` | each shipped Xcode target built for `DEVICE_FAMILY`, with the entitlement each gated framework it imports needs ([mobile/app-review.md](../mobile/app-review.md)) | lint, Claude hook (edits, Stop), pre-commit |
| `check-ios-artefact` | a built archive or `.ipa`: each bundle's device family, each binary's linked frameworks against its signed entitlements (macOS) | Claude hook (after `xcodebuild archive` or `-exportArchive`), before an upload |
| `check-ui-tests` | XCUITests ([ui/behaviour.md](../ui/behaviour.md), [common/testing.md](../common/testing.md#ui-tests-pin-the-apps-language)) pin the language (`UITEST_LANGUAGE`), run the accessibility audit with exceptions that name their element and a picture of each screen, launch the app offline once (`UITEST_OFFLINE`), pass every screen state the app reads (`UITEST_STATES`, ratchet `.practices/unaudited-states`) to an audited test, run on an iPhone SE at a large text size, and have their pictures measured (a script runs `check-bands`); in an app with more languages than its source, an audited test reads its language from the environment (`UITEST_LANGUAGE_ENV`) and a script runs `check-cutoff` | lint, Claude hook (edits, Stop), pre-commit |
| `check-surface` | `SURFACE_TESTS` passed on these `SURFACE_FILES` (files only, build folders left out; [mobile/devices.md](../mobile/devices.md#what-the-system-draws-is-tried-where-the-system-draws-it)); it reads a stamp, `--run` runs the tests | Claude hook (Stop), pre-commit |
| `check-bands` | the pictures the UI tests keep: no empty band over 48 pt between two pieces of content ([ui/visual-craft.md](../ui/visual-craft.md#a-row-is-as-tall-as-what-it-holds)); `--allow` lists screens meant to be emptier | the project's own script, after its UI tests |
| `check-cutoff` | the pictures of each language's UI test run: no line cut short with "…" that the app's own strings don't end in ([ui/behaviour.md](../ui/behaviour.md#every-shipped-language-is-audited-for-cut-off-text)); macOS's text recognition reads them, `--allow` lists text iOS cuts itself | the project's own script, after each language's UI tests |
| `check-design` | a project with a UI has a `DESIGN.md` whose front matter declares its design: `name:`, `colors:`, `typography:`, `spacing:`, `rounded:` ([ui/design-before-build.md](../ui/design-before-build.md#a-project-with-a-ui-has-a-designmd)); no switch, no baseline; every run says what UI it found; then `DESIGN.md` in Google's format, a Do and a Don't per colour token, Known gaps, and every colour the code declares a token there (less `PALETTE_EXCLUDE`'s parts), every token drawn ([ui/design-before-build.md](../ui/design-before-build.md#designmd-is-in-googles-format-and-holds-every-colour-the-code-draws)); those in the ratchet `.practices/design-baseline` (`--write-baseline`, `--held`) | lint, Claude hook (edits, Stop), every commit |
| `check-scale` | every spacing, padding and radius in Swift and CSS a step of the scale in `DESIGN.md` ([ui/design-before-build.md](../ui/design-before-build.md#every-spacing-and-radius-is-a-step-of-the-one-scale)), and SwiftUI corners concentric ([ui/visual-craft.md](../ui/visual-craft.md#a-rounded-shape-inside-another-is-concentric)); ratchet per file and rule `.practices/scale-baseline` (`--write-baseline`, `--held`); marked `practices-allow scale|concentric: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-motion` | in Swift, no selection animated, so the old and the new choice never cross-fade ([ui/visual-craft.md](../ui/visual-craft.md#a-selection-switches-at-once)), and no screen swapped on a page, step or route state with nothing animating it ([ui/behaviour.md](../ui/behaviour.md#a-change-of-place-moves-in-the-direction-of-travel)), each deliberate one marked `practices-allow motion: reason`; in Swift, Kotlin, TypeScript, JavaScript and CSS, no linear curve on interface motion ([ease](../ui/behaviour.md#motion-starts-fast-and-lands-soft)), nothing entering from scale 0 ([enter](../ui/behaviour.md#nothing-enters-from-scale-0)), no transition over 300 ms ([duration](../ui/behaviour.md#interface-transitions-stay-under-about-300-ms)) and no pressed look that waits or takes over 150 ms ([press](../ui/behaviour.md#a-press-answers-in-the-same-frame)), each deliberate one marked with its rule's name (`practices-allow ease: reason`, `enter`, `duration`, `press`); in Rust with GPUI, SwiftUI, Compose, CSS, React Native and React, no change you can see that swaps in one frame ([pop](../ui/behaviour.md#a-change-you-can-see-moves)), an instant one on purpose marked `practices-allow pop: reason`; repeated motion passes `ease` and `duration`, and `practices-allow continuous: reason` marks continuous motion that doesn't repeat for both, never for `enter` or `press`; reports unresolved jumps in `docs/design/motion.toml` (Python 3.11+); a ratchet per file and rule (`.practices/motion-baseline`, `--write-baseline`, `--held`) | lint, Claude hook (edits, Stop), pre-commit |
| `check-asked` | the agent's last message asks nothing in prose that belonged in the question dialog ([agent working rules](../common/agent-working-rules.md#feedback-is-asked-in-a-questionnaire)); read from the session's transcript | claude-hook, when the turn ends |
| `check-views` | SwiftUI views: no joined line that may wrap at its separator, no alike buttons stacked loose ([ui/visual-craft.md](../ui/visual-craft.md#a-joined-line-breaks-between-its-parts)), no edge swipe as the only way back ([ui/visual-craft.md](../ui/visual-craft.md#a-way-back-is-a-button-you-can-see)), no button that asks the person to load ([common/it-just-works.md](../common/it-just-works.md#the-app-loads-it-by-itself)), no menu built from data ([ui/pickers.md](../ui/pickers.md#a-time-turns-on-a-wheel-a-menu-holds-a-handful)), no stripe down one side of a box ([ui/visual-craft.md](../ui/visual-craft.md#a-box-has-no-stripe-down-one-side)); no Screen Time app name whose height nothing fixes ([ui/visual-craft.md](../ui/visual-craft.md#a-row-is-as-tall-as-what-it-holds)); no ground-coloured ring stroked over a fill ([ui/visual-craft.md](../ui/visual-craft.md#no-background-leaks-at-a-rings-edge)); no scroll ending with its own number above the tab bar ([ui/visual-craft.md](../ui/visual-craft.md#every-scrolling-screen-ends-the-same-distance-above-the-tab-bar)); no text field a tap outside doesn't leave ([ui/behaviour.md](../ui/behaviour.md#a-tap-outside-a-field-ends-typing)); no sheet sized to its content with nothing in it that scrolls ([ui/behaviour.md](../ui/behaviour.md#a-sheet-sized-to-its-content-scrolls-when-it-is-taller-than-the-screen)); no plain button framed larger than what takes its taps ([ui/visual-craft.md](../ui/visual-craft.md#a-plain-style-button-takes-taps-on-its-whole-frame)); no text under its contrast on its background, from the app's colour constants ([ui/visual-craft.md](../ui/visual-craft.md#text-meets-its-contrast-on-boards-and-in-the-apps-code)); no chip left alone at its natural width on a row broken onto two lines ([ui/visual-craft.md](../ui/visual-craft.md#a-line-that-breaks-stays-one-block)); against `DESIGN.md`, the action colour for actions and selection only ([ui/visual-craft.md](../ui/visual-craft.md#the-action-colour-marks-actions-and-selection-only)), the palette's colours ([ui/visual-craft.md](../ui/visual-craft.md#a-palette-of-neutrals-and-the-declared-accents)) and one button shape ([ui/visual-craft.md](../ui/visual-craft.md#one-button-shape-and-one-radius-per-role)); a deliberate one is marked `practices-allow join|stack|menu|stripe|back|load|stretch|tap|ring|end|detent|hit|contrast|lone|action|palette|shape: reason`; the ratchet `.practices/views-baseline` (`--write-baseline`, `--held`) | lint, Claude hook (edits, Stop), pre-commit |
| `check-size` | 700 lines per source file and 1000 per test file, in every language the kit reads; the shrinking allowlist | lint |
| `check-unsafe` | what the compiler can't check only where it's listed ([common/typed-code.md](../common/typed-code.md#an-escape-stays-where-it-is-listed)): Rust's `unsafe` in `UNSAFE_ALLOWED`; Swift's force unwraps, `try!`, `as!` and unsafe memory, Kotlin's `!!`, `as unknown as` and `@ts-` comments there too, or marked `practices-allow unsafe:` with a reason; `.practices/unsafe-baseline` holds the known ones | lint |
| `check-gpui-clip` | in a GPUI app, no element both rounded and clipped: GPUI clips to a rectangle ([rust/gpui.md](../rust/gpui.md#rounded-corners-dont-clip)); a clip kept on purpose is marked `practices-allow clip: reason` | lint |
| `check-coverage` | each folder at or over its floor, per OS: Rust (cargo-llvm-cov), JS and TS (Jest or Vitest), Swift (an `.xcresult`); floors never lowered | pre-commit, CI |
| `check-warnings` | a warning fails, in every stack the project holds (Cargo's lints, ESLint's `--max-warnings 0`, Xcode targets, Swift packages, Kotlin); a stack left out says why in `WARNINGS_OFF` ([common/gates.md](../common/gates.md)) | lint |
| `check-version` | every version the project writes is X.Y.Z, a pre-release as `X.Y.Z-rc.1`, a build only as `+N`, and the product's own (`VERSION_FILES`) agree; a release commit (its changelog gains a version's section; merges, cherry-picks, reverts and rebases aren't judged, or `VERSION_PRODUCT` and a version) has the subject `<Product> X.Y.Z`; a tag that names a version is `vX.Y.Z`, `vX.Y.Z+N` or a major alias `vN`, judged by the remote's name ([common/releases.md](../common/releases.md#every-version-is-semver)) | lint, every commit, commit-msg hook (the subject), pre-push hook (tags) |
| `check-proven` | a commit that adds or changes one of the project's checks (`CHECK_FILES`) says how it was broken once, on a `Proven:` line | commit-msg hook |
| `check-shots` | the same screen, shot after a live switch and after a fresh start, is the same pixel for pixel ([ui/behaviour.md](../ui/behaviour.md#a-live-switch-draws-what-a-fresh-start-draws)) | the project's UI test run |
| `cold-read` | has each screen with no current record read cold by one bare `claude -p` call, its text first and its picture on doubt, and writes the records `check-cold-read` reads ([ui/visual-craft.md](../ui/visual-craft.md#a-screen-says-what-it-is-about)) | by hand, after the screens change |
| `screen-text` | turns an XCUITest hierarchy into the screen's text a cold reader is given ([ui/visual-craft.md](../ui/visual-craft.md#a-screen-says-what-it-is-about)) | by hand or from the UI suite's export |
| `bench` | measures what a check costs and writes its row into the costs file `check-cost` reads | by hand, before a check ships |
| `scratch` | the place a check writes what is big, and removes it when the run passed ([common/scratch.md](../common/scratch.md)) | the checks that render |
| `ci` | CI's gate for a project in any language but Rust: the pushed commits' messages, `lint`, `check-coverage` against the base | `practices-ci.yml` |
| `check-commit-msg` | no session IDs or session links; no private names; a release commit's subject is `<Product> X.Y.Z` (check-version) | commit-msg hook |
| `install-hooks` | points git at `.practices/hooks` (`--check` to verify) | once per clone; lint checks it |
| `check-ui` | design boards rendered in headless Chrome at each width and theme: nothing past its surface, buttons follow their column and name their outcome, 8 px between targets, 11 px text, contrast and the rest of [ui/visual-craft.md](../ui/visual-craft.md)'s measurable rules, and each mark at its smallest size ([ui/identity-pass.md](../ui/identity-pass.md)); against `DESIGN.md`, the action colour, the palette and the button shape; up to 16 eligible controls pressed, plus menu triggers, up to four linked actions and extra disclosures when the wide layout has more, nothing appears, vanishes or changes its look in one frame ([pop](../ui/behaviour.md#a-change-you-can-see-moves)); across boards, a flow's screens keep their header's places; `data-allow="rule: reason"` marks a deliberate exception; the ratchet `.practices/ui-baseline` (`--write-baseline`, `--held`) | Claude hook (edits, Stop), pre-commit |
| `check-page` | proposal and review pages (`UI_PAGES`) at 375 and 390 px, as the owner reads them on a phone: nothing scrolls sideways, no one-letter word ends a line where its language ties it, no image past the screen or blurred past 2x, the doctype, charset and language there ([ui/design-before-build.md](../ui/design-before-build.md#proposal-pages-pass-a-checklist-before-review)); every screen mock carries the record of its critique, unchanged since, the bytes of its pictures included ([the same](../ui/design-before-build.md#every-mock-is-critiqued-before-its-shown-and-again-after-it-changes)) | Claude hook (edits, Stop), pre-commit |
| `check-hooks` | `.claude/settings.json` still runs `claude-hook` after edits and on Stop | pre-commit |
| `claude-hook` | disk floor after every command; lint after a build or a test run in any stack (cargo, npm or npx, xcodebuild, swift, Gradle, go, pytest); check-ui on a board that changed, check-page on a proposal page that changed, check-voice and check-copy on copy that changed, check-permission-words on copy or code, check-cold-read on a screen (its text or screenshot) or a record, check-motion and check-views on Swift, check-motion on Rust, Kotlin, TypeScript, JavaScript and CSS, check-xcode and check-ui-tests on Xcode files, check-english on any file; check-ios-artefact after an archive; on Stop, the turn can't end while a changed file fails a gate | Claude Code; when the turn ends, check-asked on the session's transcript |
| `disk-guard` | keeps `DISK_FLOOR_GB` free (or a third of the disk, where that is less) on every disk the builds write to: cargo's, Xcode's DerivedData, Gradle's, `node_modules` | Claude hook |
| `prune-caches` | deletes GitHub caches a newer one of the same kind replaced | CI on main |
| `sweep-target` | keeps only the build units cargo used, before caching by hand | CI, packaging |

The settings each script reads are in [templates/config](../templates/config),
with their defaults in `scripts/lib.sh`.

### Try a board in use

After an update the agent hook rechecks existing UI inputs on the next
edit or Stop. It fingerprints the kit and the checker. A prior pass on
unchanged code doesn't hide a new rule. Existing baselines still apply.
Run `.practices/bin/check-motion` on the app and
`.practices/bin/check-ui design/example.html` on a board.

`check-motion` reads direct GPUI hover closures, Compose branches and
CSS state changes. A motion contract at `docs/design/motion.toml` adds
known gaps. `check-ui` tries up to six in-view hover styles and 16
presses on the first render. It reserves up to four presses for
disclosures beyond the first 16 controls. If the widest layout exposes
more disclosures than the phone preview, it tries up to four there too.
It checks up to four linked actions separately, including inactive tabs.
It samples hover in both themes, including midway through colour
transitions. It clicks and Tabs into up to six search fields.
It tries focus on list controls and the CSS pressed state
when the board declares one. On each rendered layout and theme, eligible
`aria-haspopup` triggers get a press outside the ordinary sample limit.
The open menu check tries each enabled action it can hit in the viewport.
Use the picker walk for keyboard choice, Escape, outside click, disabled
items and focus restoration. Walk into nested or scroll-hidden menus too.
It checks dropdowns inside product mocks and compares visible
illustrations with the pixels underneath. See the [context rules](../ui/visual-craft.md#neighbouring-controls-explain-their-states-together).
It also compares real crops of visible toolbar buttons, menu actions,
picker arrows, search rings and rounded row highlights. No walk is
needed for the resting view. When a disclosure replaces a visible row,
the checker replays suspect disappearances with the animation clock
stopped. Identical pixels in the original location clear that finding.
`check-page` asks for the interaction and illustration review when a
mock needs a fresh critique.

For example, `<section><h2>No messages yet</h2></section>` gets an
`illustration` finding even without a walk. It fails both gates until
you add a picture or record a reason of at least three words.
Both `check-ui` and
`check-page` ask whether a picture would explain the first action
or give the product character. Compare against words alone. Keep
the words when they win and explain the choice on the section:
`data-allow="illustration: inbox appears briefly during initial sync"`.
`artwork` checks whether a picture paints, a different question.

In GPUI, `check-motion` flags `.when(open, |d| { d.children(rows) })`
and common directional arrow swaps. Try a reversal in the native window:
the arrow, visible rows and expanded state should agree. A web walk
only exercises the proposal.

Read `Interaction coverage` even when there are no findings. For
example, a `button` with `role="switch"` and `aria-checked="false"`
can be sampled after 19 ordinary buttons. Pressing it should change
the value once. A second press halfway should turn the knob around
without moving the row. The automatic cycle then tries both directions
to completion. It repeats in both motion modes. An incomplete cycle
can mean that a confirmation dialog opened. Walk through that decision
and check both answers. Skipped counts include repeated renders of
the same family. They are not counts of distinct defects.

For deeper states copy the [proposal walk](../templates/proposal-walk.md.example)
from `.practices/docs/templates/`. Put its JSON script in the board.
Use one action per step. The sequence runs from a fresh page at each
rendered width and theme, first with reduced motion, then with motion on.
Use `expect` for a visible match, `absent` for none, and `steady` for
a control whose position and size must stay within half a pixel.
Keep navigation and submissions out of the walk. Use simulated data.

```html
<script type="application/json" data-walk>
[
  {"fill":"#reply","value":"Check Friday","caret":5,"remember":{"draft":"#reply","history":"#list"}},
  {"click":"#notice","same":["#notice","#question","#recipient"],"inView":"#question"},
  {"click":"#later","restore":["draft","history"]},
  {"click":"#weekly","expect":"#plan[aria-current=page]","steady":"#weekly","still":"#stepper"},
  {"rapid":["#daily","#weekly"],"text":{"#period":"Weekly"},"attributes":{"#save":{"data-period":"week"}}}
]
</script>
```

Actions take CSS selectors. `key` instead takes a key name. Use
`target` for its field or control. Each step may add the assertions below.

| Action | What to provide |
|---|---|
| `click`, `hover`, `focus` | One local control. `click` checks the centre and calls the DOM click handler. Use `pointer` for the whole mouse sequence. |
| `pointer` | Move, press and release on a local target. Optional `edge` is `top`, `bottom`, `left` or `right`, two pixels inside the target. |
| `drag` | A pointer handle and a `to` selector. Both centres must be reachable together. The mouse travels in eight steps with the left button held. |
| `key` | `Enter`, `Tab`, `Escape`, `Space`, `Home`, `End` or an arrow such as `ArrowDown`, plus `target`. Use `current:true` to require focus there already. |
| `fill`, `select` | A field or sample-data selector and string `value`. `fill` also accepts a numeric `caret`. |
| `rapid` | Two or more button selectors in an array. Press one per frame before settling, or set `via` for mid-fold reversals below. |
| `scroll` | A scroller, `to` set to `start`, `middle` or `end`, and optional minimum `inset` in pixels from visible text to either edge. |
| `copy` | Button, preview `source`, `success` label and `outcome` (`resolve` or `reject`). Optional `change` presses a local button while the write waits. See below for `panel`, `selected` and `reset`. |

| Assertion | How to use it |
|---|---|
| `expect`, `absent`, `disabled`, `focused`, `stopped` | Each names one selector. `stopped` checks running browser animations in the subtree. |
| `inView` | Keep the result inside the viewport, with its top and bottom clear of pinned controls. |
| `unclipped` | Name a text container. Check the content rectangles against every clipping ancestor. Use `inView` too if the whole result must be on screen. |
| `actualSize` | After opening an unscaled view, compare each matching HTML control's drawn width and height with its layout dimensions. Use `inView` separately for the response. |
| `same` | Array of selectors. Their `data-id` values (or ids) must agree. |
| `independent` | The other action's current, selected, expanded, pressed and checked states stay put. |
| `remember`, `restore` | Save named selectors, then give an array of names. Compare value, caret, focus, scroll and direct child identities. Give children stable IDs. |
| `text`, `values`, `count`, `lines` | Maps from selector to exact trimmed text, field value, number of matching nodes or nonempty lines. Counts include hidden matches. `lines` can name a selector instead of a number to match a nonempty set of records. |
| `separate` | Name two or more marks with one selector. Their boxes must not overlap. Every centre must be reachable in the viewport. |
| `snapshot`, `matchesSnapshot` | Save a 1× crop, then repeat its selector on a later step to compare the rendered result. Use a static region under one million CSS pixels. |
| `attributes`, `order`, `exclude` | Map a selector to required attributes (null means absent), ordered child IDs or forbidden literal strings. Use synthetic private details. |
| `align`, `paint` | Give an array. Compare both horizontal edges, or require distinct painted pixels from each named layer. |
| `slide`, `steady` | Name the moving fill and a stationary control. Check bounds at quarter, half and three-quarter time. With normal motion, compare painted islands at start, middle and end. Instant row selections omit `slide`. |
| `still` | With normal motion, name the control to crop at 1× and 2× just before a finite animation finishes and again after cleanup. |

For `rapid`, set `via` to `pointer` or `keyboard`. The first sends
mouse events. The second focuses each named control and presses Enter.
Use individual `key` steps with `current:true` to test focus transfer.
The runner stops the animation clock and advances running finite
animations halfway through their remaining time after each press.
`follow` names a row that should move continuously during each fold.
`rigid` names text whose width and height must stay constant.
`steady` also checks position. `submit` activates a local button
before cleanup. Compare its receipt with the settled choice. With
motion reduced the same commands run without requiring travel.

Use `during` with one assertion object per press. Each runs halfway
through the remaining motion, or just after the press with motion off.
Allowed assertions: `text`, `values`, `count`, `same`, `attributes`,
`focused`, `unclipped`, `inView` and `exclude`. A frame may also
`fill` a field with a `value` or `hover` a chart mark before checking
the result, without waiting for the fold to finish. `travel` names
one horizontal highlight that must move toward each pressed control
from its current position. For example:

```json
{"rapid":["#source","#later"],"via":"pointer","during":[
  {"text":{"#evidence":"Source C"},"unclipped":"#evidence"},
  {"count":{".answer:enabled":0}}
]}
```

`fade` takes the selectors of two or more surfaces whose background
colours should change on **every** press. Compare their existing colour,
the first frame, the midpoint and the last frame against cleanup.
Use it for a reversing pair of highlights. Omit it for an instant
selection, a sliding mark or a gradient.

For product-specific row spacing, set `data-row-inset="10"` on the list
for vertical ink clearance. `data-row-gap="8"` sets the minimum gap
between highlighted neighbours. `data-scroll-clearance="12"` reserves
room beside the scrollport even when its scrollbar is hidden. Values
are CSS pixels. Use the product's own spacing steps.

The walk advances finite browser animations. It cannot rewind timers,
async services or a native app. Use a button to advance a sample clock.
Assert the submitted value on a visible receipt, not just the state
of the input. See [scenario examples](../templates/proposal-walk.md.example).

`copy` replaces the browser's text clipboard with a local double.
It holds a write open, presses twice and compares the one write with
the preview. Early success, movement, success on rejection or a stale
confirmation after `change` fails. Name a `panel` to check its bounds
alongside the button. Use `reset` to press a demo clock control and
require the original label and geometry back. On rejection use
`selected` to require full text selection in the named field or block.
Assert the fallback shortcut separately with `text`.
The host clipboard never supplies the expected result.

### Installed scenarios

Copy a script from `.practices/docs/templates/` into a local board.
Change its selectors, sample values and expected results to match the
product. Each script starts from one initial state. Multiple scripts
on the same page run in order, without resetting between them.

| Starter | Faults to try |
|---|---|
| [choice](../templates/choice.walk.example) | A late preview overwrites the last choice or saves the previous one. |
| [handoff](../templates/handoff.walk.example) | A rejected code survives, a signal keeps moving or Return answers twice. |
| [requests](../templates/requests.walk.example) | A notice opens the first question or replies follow positions after a reorder. |
| [navigation](../templates/navigation.walk.example) | Opening a page folds it, search loses the current item or Weekly selects the wrong plan. |
| [privacy](../templates/privacy.walk.example) | A new preview retains private names or a failed copy gives no manual fallback. |
| [editor](../templates/editor.walk.example) | A worktree opens the main folder or a missing editor still has an enabled launch button. |
| [limits](../templates/limits.walk.example) | Return schedules the draft or a queued message leaves at the earlier reset. |
| [recovery](../templates/recovery.walk.example) | Hiding a notice answers it, cancellation accepts late success or a stale reading survives. |
| [priority](../templates/priority.walk.example) | Dragging changes the fastest route or moves focus away from the reordered item. |
| [picker](../templates/picker.walk.example) | An edge misses, an arrow gets stuck on a disabled choice or Escape loses focus. |
| [finder](../templates/finder.walk.example) | Expanding a search to twenty results puts the selected item below the window. |
| [history](../templates/history.walk.example) | Zoom leaves chart marks touching, keyboard selection gets stuck or a copy omits folded attempts. |
| [reversal](../templates/reversal.walk.example) | A new fold starts at the old endpoint or an immediate submission uses the stale choice. |
| [interrupt](../templates/interrupt.walk.example) | Evidence from the last question remains during the fold, text clips or two answers stay enabled. |
| [highlight](../templates/highlight.walk.example) | The previous highlight stays lit until cleanup while the next selection is already active. |
| [detail](../templates/detail.walk.example) | A scaled overview never opens at full size, a sorted row opens another record or the response lands below the viewport. |

Use the entered value, actual launch receipt or event ID as evidence.
An expected label alone cannot prove where a command went. Test the
real launch and delivery separately in the app.

For diagrams, use `data-baseline`, `data-centred` and `data-mask-once`
as described in [Measure the ink](../ui/visual-craft.md#measure-the-ink-inside-the-box).
Put `data-cap-gap="2"` on a horizontal bar with a right-hand segment
whose left end is round. Mark that child `data-cap` if it isn't second.
The checker changes the surface underneath and checks whether it shows
through along three radii. Use the actual clearance in CSS pixels.

Example: the Weekly row expands smoothly but its checkbox shifts 1 px
when the height animation finishes. The `pop` finding names both the
checkbox and Weekly. Compare the checkbox’s inset with and without the
folding class. Move the inset to the permanent row style. Run the same
board again. No special markup is needed for this check.

Example: a weekly row opens the right panel but the old sidebar
entry stays selected. Assert the new `aria-current` in `expect`.
Update both from the same state, then repeat in the opposite direction.
Use `data-art="badge"` for an essential layer and `data-dot="#route"`
on an SVG circle. The [motion rules](../ui/behaviour.md#a-change-you-can-see-moves)
describe what still needs the app’s window tests.

### Project steps: `lint.d`

A check only one project needs goes in `.practices/lint.d/`, as an
executable file. `lint` runs each one after its own checks and shows its
output only when it fails. Crake's GPUI patch check and its magic-number
linter live there.

## Versions

- `.practices/VERSION` says which commit or tag of this repository the kit
  came from.
- Releases are tags: `v1.2.0` for each release, and a moving `v1` on the
  newest 1.x. A breaking change (a renamed input, a removed script) makes
  `v2`.
- Projects call the actions and workflows as `@v1`. They get fixes without
  a change of their own, and a breaking change only when they move to `@v2`.
- The kit changes only through an update PR (or a `bin/install` run by
  hand), so a project never gets new behaviour without seeing it in a
  diff.

## Updates: each project pulls its own

There is no list of projects here. Each project runs
`.github/workflows/practices.yml` (made by `bin/install`), weekly and by
hand. It calls
[practices-update.yml](../.github/workflows/practices-update.yml), which:
1. reads `.practices/VERSION` and finds the newest `vX.Y.Z` tag of the
   same major;
2. when it is newer, runs that release's `bin/install` on the project;
3. opens (or updates) the pull request `practices-update` with
   `.practices/`, `.claude/skills/` and `CLAUDE.md`;
4. starts the project's CI on it (input `ci-workflow`, default `ci.yml`).

A new major is only named in the log: moving to it is the project's own
change. It needs no token: the project's `GITHUB_TOKEN`, with `contents`,
`pull-requests` and `actions` write. The repository or organisation must
allow GitHub Actions to create pull requests (Settings, Actions,
General). In a private repository it costs about a minute a week.

By hand, anywhere:

```sh
git clone --depth 1 https://github.com/dorhawk-software/practices "$TMPDIR/practices"
"$TMPDIR/practices/bin/install" .
```

## The reusable workflows

### `rust-ci.yml`

The whole Rust gate as one job: setup, lint, tests with coverage, and cache
pruning on the default branch.

```yaml
jobs:
  rust:
    permissions:
      contents: read
      actions: write
    uses: dorhawk-software/practices/.github/workflows/rust-ci.yml@v1
    with:
      gpui: true
    secrets:
      private-terms: ${{ secrets.PRIVATE_TERMS }}
```

| Input | Default | What it does |
| --- | --- | --- |
| `runs-on` | `'"ubuntu-24.04"'` | the runner, as a JSON string: `'["self-hosted", "linux"]'` for your own |
| `apt-packages` | empty | extra Debian packages the build needs |
| `gpui` | `false` | adds GPUI's X11, Wayland, fonts and Vulkan development packages |
| `coverage` | `true` | runs the tests through `check-coverage`; `false` runs plain `cargo test` |
| `coverage-extra` | empty | scripts run after the tests in the same instrumented build |
| `tools` | empty | Cargo tools beyond the gate's own, comma separated |
| `timeout-minutes` | `60` | the check job's limit (a job's default is 6 hours) |
| `prune-caches` | `true` | deletes replaced caches after a run on the default branch |

| Secret | What it does |
| --- | --- |
| `private-terms` | the patterns `check-private` searches for in CI; without it the check says it skipped |

### `practices-ci.yml`

The gate for a project in any language but Rust (a TypeScript app, a
website, an iPhone app): the pushed commits' messages, the lint gate and
the coverage floors (`.practices/bin/ci`), on one Linux runner. With a
`package.json`, Node comes from `.nvmrc` or `.node-version` (else the
current LTS) and `npm ci` runs first. An iPhone app's build and tests stay
in its own macOS job or on the Mac: a Mac minute costs ten Linux ones.

```yaml
jobs:
  practices:
    uses: dorhawk-software/practices/.github/workflows/practices-ci.yml@v1
    secrets:
      private-terms: ${{ secrets.PRIVATE_TERMS }}
```

| Input | Default | What it does |
| --- | --- | --- |
| `runs-on` | `'"ubuntu-24.04"'` | the runner, as a JSON string |
| `timeout-minutes` | `20` | the job's limit |

### `rust-advisories.yml`

`cargo deny check advisories`, on a schedule the project sets (daily is
right). A new advisory then shows up as one failed scheduled run, before it
turns every branch red at once.

### `rust-toolchain-bump.yml`

Weekly. When a newer stable Rust has been out for 14 days, it opens a pull
request that moves `rust-toolchain.toml` to it. It needs `contents: write`,
`pull-requests: write` and `actions: write` (a pull request opened with the
workflow's own token doesn't start CI by itself, so it starts CI on the
branch).

## The composite actions

The workflows are built from these. A project with a CI of its own (Crake,
with 18 jobs) uses them directly.

| Action | What it does |
| --- | --- |
| `actions/rust-setup` | apt packages with a time limit, the pinned toolchain, rust-cache saved by the default branch only, cargo tools |
| `actions/rust-lint` | `.practices/bin/lint`, with the private terms from a secret |
| `actions/rust-coverage` | `.practices/bin/check-coverage`, with the base ref for the never-lower check |
| `actions/prune-caches` | `.practices/bin/prune-caches` |

```yaml
steps:
  - uses: actions/checkout@v5
  - uses: dorhawk-software/practices/actions/rust-setup@v1
    with:
      gpui: true
      tools: cargo-deny,cargo-machete,cargo-llvm-cov
  - uses: dorhawk-software/practices/actions/rust-lint@v1
    with:
      private-terms: ${{ secrets.PRIVATE_TERMS }}
```

Why each step is there (main-only cache saves, the toolchain in the key,
time limits from measurements): [common/ci-caching.md](../common/ci-caching.md).

## The Claude Code hook

The hook lives in each project's own `.claude/settings.json`,
copied from [templates/claude-settings.json](../templates/claude-settings.json)
by `bin/install --templates`:

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [
          {
            "type": "command",
            "command": "\"$CLAUDE_PROJECT_DIR\"/.practices/bin/claude-hook",
            "timeout": 900
          }
        ]
      }
    ],
    "PostToolUse": [
      {
        "matcher": "Bash|Edit|Write|MultiEdit|NotebookEdit",
        "hooks": [
          {
            "type": "command",
            "command": "\"$CLAUDE_PROJECT_DIR\"/.practices/bin/claude-hook",
            "timeout": 900
          }
        ]
      }
    ],
    "Stop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "\"$CLAUDE_PROJECT_DIR\"/.practices/bin/claude-hook",
            "timeout": 900
          }
        ]
      }
    ],
    "SubagentStop": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "\"$CLAUDE_PROJECT_DIR\"/.practices/bin/claude-hook",
            "timeout": 900
          }
        ]
      }
    ]
  }
}
```

After each shell command an agent runs, `claude-hook` checks the disk floor,
and after a cargo build, test, check, clippy, run or nextest, an npm or npx
test, verify, lint, jest, tsc or eslint, an xcodebuild build, test or
archive, a `swift build` or `swift test`, a Gradle build, test, check or
assemble, a `go build`, `test` or `vet`, or pytest, it runs the lint gate. After any edit, it runs `check-ui` on each design board whose content
changed, `check-page` on each proposal page that changed, `check-voice` on
each copy file that changed, and `check-copy` on
each board or copy file that changed, and on any that failed before. A
change to copy or code runs `check-permission-words`; one to a screen (its
text or screenshot) or a cold-read record runs `check-cold-read`; one to Swift runs
`check-motion` and `check-views`, one to Rust, Kotlin, TypeScript,
JavaScript or CSS (`MOTION_OTHER_FILES`) `check-motion`; every call runs `check-design`, as every commit does (a deleted `DESIGN.md` changes no file); one to Swift or CSS runs `check-scale`; one to an Xcode
project, an entitlements file, Swift or a test script runs `check-xcode`
and `check-ui-tests`; any file that changed or was added runs
`check-english` on its path and names; code that changed runs `check-simple` and `check-types`, and `check-unused` before the turn ends;
a script that changed runs `check-scratch`;
a page with JSON-LD, a `robots.txt` or an `llms.txt` runs `check-site`.
Before the turn ends, `check-contracts` also runs its first layer, the
languages' own rules; its model is asked in pre-commit. After `xcodebuild archive` or `-exportArchive`,
`check-ios-artefact` reads what was built. Before a shell command that
uploads a build to App Store Connect (PreToolUse: `-exportArchive` to
`upload`, `altool`, `iTMSTransporter`), it reads that build first and
refuses the upload while it fails. A failure goes back to the
agent as an error to fix before going on (exit 2). On Stop and
SubagentStop it refuses to let the turn end while a board still fails, so
the agent can't tell the person it's done; blocked twice on the same
findings, it lets the turn end and tells the person what is still open.
An install that finds the old template (PostToolUse on Bash only)
replaces it; a project's own settings are left alone, and `check-hooks`
fails its commits until they run the hook.
Because it is in the project, it works for anyone who opens the project in
Claude Code, with or without the plugin, and it never runs twice.

## The Claude Code plugin

This repository is also a Claude Code plugin marketplace,
`dorhawk-practices`, defined in `.claude-plugin/marketplace.json`. Its
plugin `practices` lives in `plugin/` and carries **skills only**. A
project with the kit already has them in `.claude/skills/`; the plugin is
for projects without the kit, and for `fold-in-a-project`, which works on
this repository:

- `adopt-practices`: walks an agent through the
  [adopt guide](adopt-in-a-rust-project.md) in a project.
- `fold-in-a-project`: runs the audit in
  [fold in a project](fold-in-a-project.md) on another codebase.
- `practices-gate`: what to do when the gate fails, and the rules that come
  with it (fix, never silence; the allowlist only shrinks).

Install it in Claude Code:

```text
/plugin marketplace add dorhawk-software/practices
/plugin install practices@dorhawk-practices
```
