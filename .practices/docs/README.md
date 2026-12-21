# Practices

Development practices that held up shipping real software. For each one
you get what it is, the incident that taught it, how to apply it, and how
to check it's applied. Alongside them is a kit that enforces them in a
project: scripts, git hooks, GitHub Actions and a Claude Code plugin.

Everything here was first learned the hard way in
[Crake](https://github.com/dorhawk-software/crake), a Rust VPN client
built for Linux, Windows and macOS in about a month (564 commits). Every
"why" links to the Crake commit where the lesson was paid for. It is
written for anyone starting or running a project, and for the people who
wrote it, the next time they start one.

> Status: the common practices and their checks hold for every stack (Rust,
> Swift, Kotlin, TypeScript and React Native, websites); Rust has the most
> setup, and the rest is in [ROADMAP.md](ROADMAP.md).

## Start here

| You want to | Read |
| --- | --- |
| Know what's here and why it's built this way | [guides/how-it-works.md](guides/how-it-works.md) |
| Start a new project, in any language | [guides/start-a-new-project.md](guides/start-a-new-project.md) |
| Then set up a new Rust project | [guides/start-a-rust-project.md](guides/start-a-rust-project.md) |
| Bring it into an existing Rust project | [guides/adopt-in-a-rust-project.md](guides/adopt-in-a-rust-project.md) |
| See a project that uses everything | [examples/rust-workspace](examples/rust-workspace) |
| Try a design review | Open [three interactive exercises](https://github.com/dorhawk-software/practices/tree/main/examples) locally with `outing.jpg` beside it. |
| Add another project's practices (or a language) | [guides/fold-in-a-project.md](guides/fold-in-a-project.md) |
| See what's planned and what's missing | [ROADMAP.md](ROADMAP.md) |

Any project gets the git hooks that keep private names and session links
out of its commits, and the lint gate on the code it commits; a Rust,
JavaScript, TypeScript or Swift project also gets coverage floors. The short version for a Rust workspace:

```sh
git clone https://github.com/dorhawk-software/practices
practices/bin/install --templates path/to/your-project
cd path/to/your-project && .practices/bin/install-hooks && .practices/bin/lint
```

Then restart your agent session. Every new session loads the rules (a line
each, from `.practices/rules.md`), reads the detail in `.practices/docs/`,
and has the practices' skills in `.claude/skills/`. Updates arrive weekly
as a pull request the project's own workflow opens.

## The practices

### Any project ([common/](common))

| Practice | In one line |
| --- | --- |
| [It just works](common/it-just-works.md) | Install it and it works: the product decides from signals, says why, and can undo; settings are preferences, never workarounds. |
| [Commits](common/commits.md) | The subject is the outcome; the body says why, with numbers and proof; never a session ID. |
| [Changelog](common/changelog.md) | Written by hand for users, in five kinds, in the same commit as the change. |
| [Releases](common/releases.md) | Only a green main is released, by one command; a rehearsal publishes nothing; build numbers from the CI run; the artefact checked before a store or registry sees it. |
| [The product's voice](common/voice.md) | The product speaks as itself or names who acts, never "we" (a companion's inclusive "we" is marked); each language's grammar checked by its own rules (`check-voice`, `check-copy`). |
| [Code in English](common/english-code.md) | Every name a developer reads is English (identifiers, files, events, screens, boards, stories, keys, tests), even when the product speaks one other language; the copy stays in its language (`check-english`). |
| [Simple code](common/simple-code.md) | KISS first, SOLID so it never turns to spaghetti, in main code and tests: trust the contract (no guard against what the callee, its doc or its OpenAPI specification rules out), take what you use, return early, functions under their ceilings, files under 700 lines, numbers with names, errors written for people |
| [Typed code](common/typed-code.md) | A type says what it holds: no map for a structure, no string for a closed set, no bare number for a time or an ID, no pair or packed string for a record; the outside format is turned into types in one named file (`check-types`). |
| [What a check writes](common/scratch.md) | Big output goes to one scratch place, the machine's external disk when it has one; a run removes what it wrote; a headless Chrome downloads nothing (`check-scratch`). |
| [A product's website](common/product-site.md) | The site states its facts (price, system, who it's for) in the text it serves, the same everywhere, and shuts out no answer crawler (`check-site`). |
| [Someone else's project](common/outside-projects.md) | The identity is the maintainer's; faults first, then two drawn options; account, email and fork agreed before the push; their rules win, and the kit stays out of their repository. |
| [Not now](common/not-now.md) | Whatever is deferred is written down in the same commit; stubs fail loudly. |
| [Testing](common/testing.md) | Nothing touches your machine; a journey suite is the regression suite; red before green; no retries, except a renderer that gave no answer, asked once more; no real network; platform code behind an interface; UI tests in a pinned language; done means walked in the real app. |
| [CI and caching](common/ci-caching.md) | GitHub's 10 GB cache and private repos' minutes are budgets, spent on purpose; toolchains from the project's own files; a check build publishes nothing. |
| [CLAUDE.md and docs](common/claude-md.md) | Rules and pointers in CLAUDE.md, detail in docs/engineering, every rule dated. |
| [Privacy in public repos](common/privacy-public-repos.md) | Made-up names, documentation addresses, and a denylist the hooks refuse. |
| [Working rules for coding agents](common/agent-working-rules.md) | Low CPU priority, a disk floor, rebuild before "restart", keep going on a plan; one simulator at a time until the machine is measured; no edits to a script while it runs. |
| [Gates that can fail](common/gates.md) | A canary proves each check works; findings say how to fix them; a subset iterates and only the full run gates; caches keyed by content; each phase timed; a size limit is met by splitting; audit and list licences from what ships. |
| [Crash reports and logs](common/crash-reports.md) | Consent before the SDK starts; every hook checked in the vendor's code; an allow-list scrubber; expected refusals unreported; a crash from the field becomes a test. |

### UI design ([ui/](ui))

| Practice | In one line |
| --- | --- |
| [Design before build](ui/design-before-build.md) | Proposals with options first, each page through a checklist before review (`check-page`); build what was chosen, one to one, measured and checked pixel by pixel, shot in one launch; off-scale values go to the owner; every fact a screen uses was entered earlier. |
| [Window buttons](ui/window-buttons.md) | macOS draws its own on the left and the header makes room; the app's own on the right elsewhere. |
| [Drag and drop](ui/drag-and-drop.md) | One calm panel over the target says what dropping does; the resting hint fades; nothing glows. |
| [Feedback while it works](ui/feedback.md) | Work over a second shows the product's own motion until its result shows, and rests with reduced motion; a pressed control says what is happening ("Opening…"), shows the motion and takes no more presses until the outcome shows. |
| [Keyboard shortcuts](ui/keyboard-shortcuts.md) | Bind the system's main modifier (⌘ on a Mac), and show shortcuts the way the system writes them. |
| [An identity pass](ui/identity-pass.md) | Research the identity first (audience and their emotional state, job, inspiration, market, facts); then three agreed iterations: the identity, a few parts, the whole app re-audited from an inventory proven complete. |
| [Visual craft](ui/visual-craft.md) | Tone, not outlines; depth from the product's own concept; one reading only; 8 px between targets; labels on one line; both safe areas in the frame; a sheet's page inert; compact; facts ranked; an 11 px floor; no frame of a resize shows squashed words. |
| [Dates, times and numbers](ui/pickers.md) | Picked, never typed, with what's derived recomputed; calendars jump to a year and show neighbouring days; suggestions never fence. |
| [Consent without pressure](ui/consent.md) | Never pre-selected; two equal answers, no guilt; what is sent, said next to them; one tap to change your mind; a permission explained first, asked once. |
| [How an app behaves](ui/behaviour.md) | On every platform: no layout jumps; the largest text size, reduced motion and the smallest window; an accessibility audit of every screen and state, in every language; a live switch draws what a fresh start draws; the first screen never waits on the network. |

### Rust ([rust/](rust))

| Practice | In one line | Enforced by |
| --- | --- | --- |
| [Lints are errors](rust/lints.md) | Every rustc and clippy lint denied; deny, machete and unsafe checks; a pinned toolchain. | `.practices/bin/lint` |
| [Coverage floors](rust/coverage.md) | A floor per crate and OS that only rises; under it, the lines no test ran. | `.practices/bin/check-coverage` |
| [Code conventions](rust/conventions.md) | One workspace; unsafe in one crate; logs to stderr; config that refuses unknown keys; the C runtime linked in on Windows. | review, `check-unsafe` |
| [GPUI desktop apps](rust/gpui.md) | Headless window tests, a journey kit, a pop watcher, a still check, room measured in the window, demo switches, frame timing, macOS window buttons, rounded corners GPUI doesn't clip, a patched GPUI kept current. | tests, CI, `check-gpui-clip` |

### TypeScript ([typescript/](typescript))

| Practice | In one line | Enforced by |
| --- | --- | --- |
| [Lints are errors](typescript/lints.md) | tsc and ESLint, errors only, every file visited; no names that clash by case. | `.practices/bin/lint` |
| [Testing with Jest](typescript/testing.md) | Native modules as in-memory fakes; fakes refuse unset calls; Jest sees only the project's tests; coverage measured. | tests |
| [Code conventions](typescript/conventions.md) | Braces always; strict types; no direct console; heavy modules loaded late; patches with a reason, pinned. | ESLint, review |

### Mobile apps ([mobile/](mobile))

| Practice | In one line |
| --- | --- |
| [Releases and the stores](mobile/releases.md) | Version from the tag; `+N` builds; uploads never cancelled; a throwaway signing keychain; promotion by hand. |
| [CI for iOS and Android](mobile/ci.md) | Every platform built before every release; an unsigned device-SDK compile check; the runner image and Xcode pinned. |
| [Devices and walks](mobile/devices.md) | Never test on a device with real data; what the system draws is tried where it draws it; config native tools rewrite held by tests. |
| [App Review](mobile/app-review.md) | Each rejection becomes a rule and a check before resubmitting; every binary carries the entitlements its frameworks need; one device family; "Continue", never "Allow", before a permission prompt; an audit exception names its element. |
| [Lifecycle and screens](mobile/lifecycle.md) | Modals close on background; the privacy cover where the OS calls it; single-flight actions; every string names its face, checked on Android. |

Coming: `web/` (from the dorhawk.software website). The roadmap lists it.

## What's in the repository

```text
common/            practices for any project
ui/                UI design practices, for any toolkit
rust/              Rust practices, and templates/ to copy into a project
typescript/        TypeScript and JavaScript practices
mobile/            iOS and Android app practices
guides/            how to use all of it, step by step
examples/          a Rust workspace and an interactive design review
scripts/, hooks/   the kit: synced into a project's .practices/
bin/install        puts the kit into a project, or updates it
templates/         files install copies into any project (update workflow, settings), and starters (a word list, a DESIGN.md)
actions/           composite GitHub Actions (rust-setup, rust-lint, ...)
.github/workflows/ reusable workflows (rust-ci, practices-update, ...)
plugin/            the Claude Code plugin (skills)
.claude-plugin/    the plugin's marketplace entry
tests/             the kit's own tests and this repository's gate
.githooks/         runs tests/check before each commit
CHANGELOG.md       what changed, per release
ROADMAP.md         what's planned and what's missing
ENFORCEMENT.md     every rule, and the gate that enforces it (or why none can)
FROM-*.md          what each project brought in, and what's left
CLAUDE.md          how agents work on this repository
```

## The kit, in a project

`bin/install` puts the scripts in the project's `.practices/bin/`. The
same files then run in four places:
- Claude Code's hook, after a build or a test run in any stack and after
  edits, where findings go back to the agent to fix;
- Claude Code's Stop hook, so an agent can't end its turn while a gate
  fails;
- the git hooks, before every commit;
- CI.

Every rule a script can check is enforced this way, so no agent can skip
it; [ENFORCEMENT.md](ENFORCEMENT.md) says where each rule stands.

Whatever passes locally passes in CI. What the project owns stays its
own: `.practices/config`, its coverage floors and size allowlist, and its
own extra checks in `.practices/lint.d/`.

| Script | Checks |
| --- | --- |
| `lint` | Rust: rustfmt, clippy (all lints errors), cargo deny, cargo machete; JS/TS: `tsc --noEmit` and the npm scripts in `NPM_CHECKS`; then the checks below and `lint.d/` |
| `check-private` | no client names, hosts or addresses in files or messages (fails closed) |
| `check-voice` | no "we" in the copy people see (`VOICE_FILES`), English and Czech; reads strings, not comments or keys |
| `voice-audit.py` | check-voice's reading half (python3, no packages); with `--strings`, every string for check-copy |
| `check-copy` | each language's grammar in the copy (boards and `VOICE_FILES`): "V 10:20", "ve středu", "al", "an hour"; a word that points ("one of them", "jeden z nich", "una de ellas") with its noun in the same string (`copy-rules/pointer.mjs`); copy that names no language, or a language with no rules file, fails; a fact (`data-fact`) reads the same on every board; a ratchet per file and rule, `.practices/copy-baseline` (`--write-baseline`), whose held findings every run counts and `--held` lists |
| `copy-audit.mjs` | check-copy's reading half (Node, no packages) |
| `copy-rules` | the rules per language, `<lang>.mjs` (cs, en, es): checks of the grammar between words, and the words no button may say alone; a project adds its own in `.practices/copy-rules/` |
| `check-english` | names in English: no letter outside ASCII in an identifier or a path, and no word from the project's list (`.practices/foreign-words`) in an identifier, a path or a key-shaped string; a string equal to a translation's value is copy; `practices-allow english: reason`; a ratchet, `.practices/english-baseline` |
| `english-audit.py` | check-english's reading half (python3, no packages; reads translation values with voice-audit.py) |
| `check-simple` | each function under its ceilings (complexity 10, nesting 3, 60 lines, 4 parameters), with early returns, taking the values it reads rather than the object holding them; Java, Kotlin, Swift, JS/TS, Rust, Go, Python; a ratchet for today's code |
| `simple-audit.py` | check-simple's reading half (python3, no packages) |
| `code_scan.py` | the functions in source code and what check-simple measures (Python through ast, the brace languages with comments and strings blanked); shared by the three audits |
| `check-types` | strings, numbers, maps, lists and pairs where a type of the program's own belongs; Kotlin, Java, Swift, JavaScript, TypeScript, Rust |
| `types-audit.py` | check-types' reading half (python3, no packages) |
| `check-unused` | what Kotlin and Swift declare, a Rust `pub` item and a TypeScript or JavaScript export, that no main code names, all read together (Swift calls a Kotlin or Rust core, and no IDE sees it) |
| `unused-audit.py` | check-unused's reading half (python3, no packages) |
| `unsafe-audit.py` | check-unsafe's reading half (python3, no packages) |
| `check-scratch` | scripts that leave temp folders, put big output on the internal disk, or start a Chrome that downloads |
| `scratch-audit.py` | check-scratch's reading half (python3, no packages) |
| `bench` | what a check costs: its time, and each model call, turn and token; writes the costs file |
| `check-cost` | checks changed without a benchmark or over a ceiling, and model calls that can't be metered |
| `cost-audit.py` | check-cost's reading half (python3, no packages) |
| `cost_scan.py` | which files a check runs and which of their lines ask a model; shared by bench and check-cost |
| `scratch` | a new folder for a run's big output, on the machine's scratch disk; sweeps the ended runs |
| `chrome-quiet.mjs` | the flags of a headless Chrome that downloads nothing |
| `check-contracts` | no guard against what the called code rules out: each language's redundant-condition rule on as an error, then the claude CLI reads each file against its callees' docs and the OpenAPI specification it names; cached by content, fails closed |
| `contracts-audit.py` | check-contracts' reading half: the contracts gathered, the model asked, the verdicts cached (python3, no packages) |
| `check-site` | a website's facts in the text it serves: each price and system version of a page's JSON-LD, the prices in the `llms.txt` beside it, and no search or answer crawler shut out by `robots.txt` |
| `site-audit.py` | check-site's reading half (python3, no packages) |
| `check-permission-words` | no "Allow", "Enable" or "Turn on" on a button before a permission prompt, in the copy and the code (English, Czech, Spanish, Vietnamese); a string catalog's stale entries skipped; a view that asks for a permission names it ("notifications", "upozornění", "notificaciones") in every language the string catalogs ship |
| `permission-audit.py` | check-permission-words' reading half (python3, no packages; reads strings with voice-audit.py) |
| `check-cold-read` | every screen of the app (`COLD_READ_SHOTS`, a folder per language: its text from `screen-text`, or its screenshot) has a fresh reader's record in `COLD_READ_RECORDS`: the screen's hash, the date, the reader, the answer, the pointers, the verdict clear; off, and saying so, while `COLD_READ_SHOTS` is empty |
| `cold-read-audit.py` | check-cold-read's reading half (python3, no packages) |
| `cold-read` | has each screen with no current record read cold, one bare `claude -p` call each (no project, no tools), its text first and its picture on doubt, and writes the records; by hand, never in a gate |
| `cold-read.py` | cold-read's reading half (python3, no packages; the claude CLI) |
| `screen-text` | an XCUITest hierarchy as the screen's text a cold reader is given: one line per thing on the screen, its kind and its words |
| `screen-text.py` | screen-text's reading half (python3, no packages) |
| `check-xcode` | each Xcode target that ships: built for the declared device family, and the entitlement for every gated framework its sources import (Family Controls, HealthKit, HomeKit); reads `project.pbxproj`, no Xcode needed |
| `check-ios-artefact` | a built `.ipa`, `.app` or `.xcarchive`: each bundle's `UIDeviceFamily`, and each binary's linked frameworks (`otool -L`) against its signed entitlements (macOS) |
| `xcode-audit.py` | check-xcode's and check-ios-artefact's reading half (python3, no packages) |
| `warnings-audit.py` | check-warnings' reading half (python3, no packages; it reads Xcode projects through xcode-audit.py) |
| `check-ui-tests` | XCUITests that pin the app's language, run Xcode's accessibility audit (exceptions name their element, each screen keeps its picture) on every screen state the app can be launched in, launch the app offline once, run on an iPhone SE simulator at a large text size, and have their pictures measured by check-bands; an app in more than one language runs them in each (the language from the environment) and reads their pictures with check-cutoff; an app with a Dynamic Island holds it open in a test and measures it |
| `check-surface` | the tests of what the system draws (the island, the lock screen, a widget: `SURFACE_TESTS`) passed on these very sources (`SURFACE_FILES`, files only, build folders left out); the hooks read a stamp, `--run` runs the tests and stamps |
| `check-motion` | in Swift: no selection animated (`withAnimation` setting it, `.animation(_:value:)` following it), so the old and the new choice never cross-fade, and no screen swapped on a page, step or route state with nothing animating it (a hard cut), each deliberate one marked `practices-allow motion: reason`. In Swift, Kotlin, TypeScript, JavaScript and CSS (`MOTION_OTHER_FILES`): no linear curve on interface motion (`ease`), nothing entering from scale 0 (`enter`), no transition over 300 ms (`duration`), and no pressed look that waits or takes over 150 ms (`press`, SwiftUI and Compose), each deliberate one marked with its rule's name (`practices-allow ease: reason`, `enter`, `duration`, `press`). In Rust with GPUI, SwiftUI, Compose, CSS, React Native and React: no change you can see that swaps in one frame (`pop`: a style switched on a state, a view or element shown on a flag, with nothing animating it), an instant one on purpose marked `practices-allow pop: reason`. Repeated motion (a spinner) passes `ease` and `duration`, and `practices-allow continuous: reason` marks continuous motion that doesn't repeat for both; neither excuses `enter` or `press`. Reports unresolved jumps in `docs/design/motion.toml` (Python 3.11+). A ratchet per file and rule, `.practices/motion-baseline` (`--write-baseline`), whose held findings every run counts and `--held` lists |
| `motion-audit.py` | check-motion's reading half (python3, no packages) |
| `motion_timing.py` | check-motion's reading of how motion moves, enters, how long it takes and how a press answers, in Swift, Kotlin, TypeScript, JavaScript and CSS |
| `motion_pop.py` | check-motion's reading of whether a visible change moves, in Rust with GPUI, SwiftUI, Compose, React Native, React and CSS |
| `check-asked` | the questionnaire gate: a turn whose last message asks the person in prose, with no question-dialog call, is sent back to ask there; run by claude-hook when the agent's turn ends, on the session's transcript |
| `asked-audit.py` | check-asked's reading half (python3, no packages) |
| `check-views` | SwiftUI views: no joined line (`Text("this week · 18 in all")`) that may wrap at its separator, no two alike buttons stacked loose, no `Menu` or menu-style `Picker` built from a `ForEach`, no stripe down one side of a box, no edge swipe as the only way back, no button that asks the person to load, no Screen Time app name whose height nothing fixes, no text field a tap outside doesn't leave, no ground-coloured ring stroked over a fill, no scroll that ends with its own number above the tab bar, no sheet sized to its content with nothing in it that scrolls, no plain button framed larger than what takes its taps, no text under WCAG's contrast on its background in either theme, from the app's colour constants (every run counts the pairs measured and left unread), no chip left at its natural width beside a line of chips that spans the row it broke from, no text in the action colour outside a control nor the action colour filling a screen nor two primary buttons side by side, no colour with a hue that `DESIGN.md` doesn't hold nor pure white or black text it holds no token for (pictures drawn in code, `#if DEBUG` code and `PALETTE_EXCLUDE`'s files left out), no button or sheet off `DESIGN.md`'s one shape; a deliberate one is marked `practices-allow join|stack|menu|stripe|back|load|stretch|tap|ring|end|detent|hit|contrast|lone|action|palette|shape: reason`; a ratchet per file and rule, `.practices/views-baseline` (`--write-baseline`, `--held`) |
| `view-audit.py` | check-views' reading half (python3, no packages): the run, the rules' fixes and the ratchet; the rules are read in `view_words.py`, `view_shapes.py`, `view_lines.py`, `view_design.py` and `contrast-audit.py`, and `view_read.py` is their shared reading |
| `view_read.py` | check-views' shared reading of SwiftUI: a view's modifier chain, where it starts, what holds it, a Button's label and calls, the practices-allow marks |
| `view_words.py` | check-views' rules on words and buttons: join, stack, menu, back, load, tap |
| `view_shapes.py` | check-views' rules on shapes and sizes: stripe, stretch, ring, end, detent, hit |
| `view_design.py` | check-views' design-system rules, against `DESIGN.md` (`design_md.py`): the action colour (action), the palette (palette), one button shape and one radius per role (shape) |
| `view_lines.py` | check-views' lone rule: a row of chips broken onto two lines, one line's chips at their natural width beside the other's |
| `contrast-audit.py` | check-views' contrast: the app's colour constants resolved in both themes, each text paired with its background, WCAG 2.x ratios (python3, no packages; loaded by view-audit.py) |
| `check-design` | a project with a UI (Swift importing SwiftUI, UIKit or AppKit, Compose, components, HTML, CSS, boards) has a `DESIGN.md` whose front matter holds `name:`, `colors:`, `typography:`, `spacing:` and `rounded:`; on every commit, with no switch and no baseline; every run says how many UI files it found, or "no UI found (…): DESIGN.md not required"; in a commit, the file must be in git (`DESIGN_FILE`, `DESIGN_EXCLUDE`); then `DESIGN.md` in Google's DESIGN.md format (front matter, the format's keys, colours, dimensions, references, a `primary`, the sections in order) with a Do and a Don't line per colour token and a Known gaps section, and every colour the Swift and CSS declare a token there (less `PALETTE_EXCLUDE`'s parts), every token drawn; those two in a ratchet per file and rule, `.practices/design-baseline` (`--write-baseline`, `--held`); marked `practices-allow format|drift: reason` |
| `design-audit.py` | check-design's reading half (python3, no packages) |
| `check-version` | every version the project writes is MAJOR.MINOR.PATCH (Cargo.toml, pyproject.toml, package.json, plugin.json, app.json, `MARKETING_VERSION` (an Xcode project, an .xcconfig), project.yml, `*Info.plist`, `versionName`, pubspec.yaml, the changelog's headings), and the files in `VERSION_FILES` agree (`VERSION_EXCLUDE`; marked `practices-allow version: reason`); `--list` shows each with where; each X.Y.Z, a pre-release as `X.Y.Z-rc.1`, a build only as `+N`; `--message FILE`, a release commit's subject (its changelog gains a version's section; merges, cherry-picks, reverts and rebases aren't judged, or `VERSION_PRODUCT` and a version) is `<Product> X.Y.Z`; `--tag NAME`, a tag that names a version is `vX.Y.Z`, `vX.Y.Z+N` or a major alias `vN` |
| `version-audit.py` | check-version's reading half (python3, no packages) |
| `check-scale` | every spacing, padding and radius in Swift and CSS a step of the scale in `DESIGN.md`'s front matter, and SwiftUI corners concentric around their padding; a ratchet per file and rule, `.practices/scale-baseline` (`--write-baseline`), whose held findings every run counts per rule and `--held` lists; a deliberate one is marked `practices-allow scale|concentric: reason` |
| `scale-audit.py` | check-scale's reading half (python3, no packages) |
| `design_md.py` | a `DESIGN.md` read as Google's format writes it: its tokens by dot path, the action colour, the radius per role, the sections (block scalars, flow maps, references, a BOM); check-design and check-views use it, and check-ui through `design_md.py --boards`, its JSON |
| `ratchet.py` | the Python checks' ratchet, as `ratchet.mjs` is check-ui's: a count per file and rule that may only fall; what it holds is counted per rule on every run and listed by `--held` (check-scale, check-views) |
| `check-cutoff` | the pictures an app's UI tests keep, once per shipped language: no line cut short with "…" that the app's own strings don't end in (macOS's text recognition reads them); `cutoff-audit.py` judges, `ocr-lines.swift` reads |
| `cutoff-audit.py` | check-cutoff's judging half (Python, standard library), and the String Catalogs' languages for check-ui-tests |
| `ocr-lines.swift` | check-cutoff's reading half: each picture's lines through Vision, corrections off |
| `check-bands` | the pictures an app's UI tests keep: no empty band between two pieces of content taller than 48 pt (a stretched row, a padded sheet), screens meant to be emptier listed with a reason; `bands-audit.mjs` measures |
| `bands-audit.mjs` | check-bands' measuring half (Node, no packages) |
| `check-shots` | a screen shot after a live switch (theme, language, text size) against the same screen after a fresh start: every region that differs, with `--skip-top` for the status bar; with `--only-top PX`, a placeholder against its loaded page over the top band; `shots-diff.mjs` measures |
| `shots-diff.mjs` | check-shots' measuring half (Node, no packages) |
| `check-warnings` | a warning fails, read from each stack's settings: Cargo's workspace lints, ESLint's `--max-warnings 0`, Xcode and Swift packages' warnings as errors, Kotlin's `allWarningsAsErrors` |
| `check-size` | 700 lines per source file in every code language, 1000 per test file, a shrinking allowlist |
| `check-unsafe` | what the compiler can't check (Rust's `unsafe`, Swift's force unwraps and unsafe memory, Kotlin's `!!`, `as unknown as` and `@ts-` comments) only where the project lists it, with a ratchet |
| `check-gpui-clip` | in a GPUI app, no element that both rounds its corners and clips its children (GPUI clips square); `// practices-allow clip: <reason>` for a clip kept on purpose |
| `gpui-clip-audit.py` | check-gpui-clip's reading half (python3, no packages): Rust read as builder chains, comments and strings skipped |
| `ci` | CI's gate outside Rust (practices-ci.yml): the pushed commits' messages, the lint gate, the coverage floors against the base |
| `check-coverage` | tests, measured, against per-folder per-OS floors (Rust, JS/TS through Jest or Vitest, Swift through an .xcresult); never lowered |
| `check-commit-msg` | no session IDs or session links in commit messages; a commit that changes a design board names its before/after page; a commit that changes a check says how it was proven (`check-proven`) |
| `check-proven` | a commit that adds or changes one of the project's checks (`CHECK_FILES`) has a `Proven:` line: the check broken once, its case seen failing |
| `check-ui` | design boards (`design/**/*.html`), rendered in headless Chrome at each width, light and dark (a `width=device-width` page also at `UI_PHONE_WIDTHS`, 375 and 390 px): nothing past its surface or cut off, buttons that follow their column and name their outcome, 8 px between targets, 11 px text, rings drawn with outline, shadows away from the light, 16 px from a ring to text's ink, centring, states that don't move content, icons on buttons, like controls alike, labels on one line, a word 6 px from its shape's left and right edges (room), a row of chips that breaks keeping both lines' edges, both safe areas of a phone frame, a page behind an open sheet marked inert, contrast against the pixels behind the text, and each mark (`data-mark`) at its smallest size: no stroke under 1 px, no leftover piece of a cut, the brand element 10 px or taller; a busy control (`aria-busy="true"`) disabled, without a pointer cursor, its words ending in "…" and something in it moving; nothing still looping with reduced motion; no words scaled out of their shape, now or by a `@keyframes` rule; the screens of one flow ("Step 2 of 5", or `data-flow`) with their picture, step line and heading at the same place; against `DESIGN.md`, the action colour kept for actions and the palette's colours only, inside the product's screens (`data-frame`, or a `.phone` or `.device`), one button shape and a radius per role; up to 16 eligible controls pressed, plus menu triggers, up to four linked actions and extra disclosures when the wide layout has more with motion allowed, and nothing that appears, vanishes or changes its look in one frame (`pop`); a ratchet per board and rule, `.practices/ui-baseline` (`--write-baseline`), whose held findings every run counts and `--held` lists |
| `check-page` | proposal and review pages (`design/proposals/`, `design/changes/`), read at 375 and 390 px as the owner reads them on a phone: nothing scrolls sideways, no one-letter word ends a line where its language ties it (an option's letter too), no image past the screen or drawn wider than its pixels at 2x, the doctype, the charset and the language there, and every screen mock (`data-mock`) carrying the record of its critique, unchanged since, the bytes of its pictures included |
| `page-audit.mjs` | check-page's measuring half (Node, no packages; drives Chrome with ui-chrome.mjs) |
| `ui-audit.mjs` | check-ui's measuring half (Node, no packages; drives Chrome over a pipe) |
| `ui-artwork.mjs` | `check-ui` compares painted illustrations, masks and badges with the pixels underneath. Both `check-ui` and `check-page` flag text-only states for illustration review. |
| `ui-context.mjs` | check-ui's comparisons between rows, linked views, search outlines, icons and labels |
| `ui-control-ink.mjs` | check-ui's pixel measurements of toolbar and picker insets, monochrome actions, row fills, separators and focus rings |
| `ui-ink.mjs` | check-ui's pixel comparisons of centred marks, continuous baselines, curved gaps and single-mask corners at 1× and 2×, plus returning preview crops |
| `ui-journey.mjs` | check-ui's pointer, drag, keyboard, field, reversal, return and simulated clipboard steps, with [installed scenarios](guides/how-it-works.md#installed-scenarios) |
| `ui-chrome.mjs` | check-ui's Chrome: started headless, spoken to over a pipe, its first page opened or retried, each board loaded under the media features asked for |
| `ui-serve.mjs` | check-ui's and check-page's server for `UI_ROOT`: on this machine only, and nothing outside that folder |
| `ui-report.mjs` | check-ui's report: its findings grouped by rule, one line per fault with every render it showed in |
| `ratchet.mjs` | check-ui's and check-copy's ratchet: a count per file and rule that may only fall; what it holds is counted on every run and listed by `--held` |
| `ui-board.mjs` | check-ui's tables: each rule's doc and fix, a board's own width, whether it has dark rules |
| `ui-pixels.mjs` | check-ui's pixels: Chrome's screenshots decoded, contrast measured on gradients and drawings |
| `ui-mark.mjs` | check-ui's mark check: each `svg[data-mark]` drawn alone and large, measured from its pixels at the smallest size the board shows |
| `ui-type.mjs` | check-ui's type checks: each text drawn in the face it asks for, never a fallback (Chrome's own report of the fonts it used), and times and counts in tabular figures |
| `ui-controls.mjs` | check-ui's control checks, at every width: two alike buttons one under the other with nothing between, a menu of more than 12 choices, and a box with a stripe down one side |
| `ui-concentric.mjs` | check-ui's concentric check, at every width: a rounded box's radius is the inner shape's plus the inset (around content, at most the inset), with the same padding on both axes under the corner |
| `ui-near.mjs` | check-ui's near-edge check, at every width: starts of text and pictures 1 to 4 px apart on neighbouring rows of one container |
| `ui-design.mjs` | check-ui's design-system checks, at every width, against `DESIGN.md`: text or a large fill in the action colour and a second primary button on a screen (action), a colour with a hue no token holds and pure white or black text or page (palette), buttons in one shape and each role in its radius (shape) |
| `ui-lone.mjs` | check-ui's broken-row check, at every width: a group of chips or buttons on two lines or more, one line under two thirds of the width beside one that spans nearly all of it |
| `ui-object.mjs` | check-ui's object check: every appearance of a `data-object`, on one board or across boards, drawn with the same line weight, proportions and corners for its size |
| `ui-flow.mjs` | check-ui's flow check: the screens of one flow, compared across boards, with the last full measure of each kept by its content |
| `ui-family.mjs` | check-ui's icon family check: an icon font's glyph, a drawing that names its stock set, and, on a board that declares its family (`data-family`), a glyph from anywhere else |
| `ui-each.mjs` | check-ui's checks that run in the page at every width, called together: the join, corner, concentric, near-edge, broken-row and control checks |
| `ui-join.mjs` | check-ui's join check, at every width: a separator joining parts on one line (" · ", " \| ") never ends or starts a line |
| `ui-scale.mjs` | check-ui's scale check, at every width: every margin, padding, gap and radius a board computes is a step of the scale in DESIGN.md's front matter (the one check-scale reads) |
| `ui-corner.mjs` | check-ui's corner check, at every width: a piece of a block is square where it meets the next piece, so the block has no notch in its side |
| `ui-pop.mjs` | check-ui's pop check: sampled controls pressed with motion allowed, every element compared before, two frames after and settled |
| `ui-lifecycle.mjs` | check-ui's independent switch, checkbox and fold presses, reversal and cleanup in both motion modes |
| `ui-walk.mjs` | check-ui's pointer samples, picker and diagram checks and [repeatable interaction steps](guides/how-it-works.md#try-a-board-in-use) |
| `ui-motion.mjs` | check-ui's motion check: busy controls, with reduced motion and again with motion allowed, loops that don't stop for reduced motion, and words scaled out of their shape |
| `check-hooks` | `.claude/settings.json` still runs `claude-hook` before Bash, after edits and when a turn ends |
| `disk-guard` | every disk the builds write to (cargo's, Xcode's DerivedData, Gradle's, `node_modules`) keeps a free-space floor |
| `claude-hook` | Claude Code's hooks. After Bash, Edit and Write: disk-guard; the lint gate after a build or a test run in any stack (cargo, npm or npx, xcodebuild, swift, Gradle, go, pytest); check-ui on any board that changed, check-page on any proposal page that changed, check-voice and check-copy on any copy that changed, check-permission-words on copy or code, check-cold-read on a screen (its text or screenshot) or a cold-read record, check-xcode and check-ui-tests on an Xcode project, entitlements or Swift, check-english on any file that changed; check-ios-artefact after `xcodebuild archive` or `-exportArchive`. Before Bash: an upload to App Store Connect waits for check-ios-artefact on its build. On Stop: the turn can't end while a changed file fails a gate |
| `install-hooks` | points git at `.practices/hooks` (pre-commit, commit-msg, pre-push) |
| `prune-caches`, `sweep-target` | keep GitHub's 10 GB cache budget for what jobs restore |

In CI, one call does it:

```yaml
jobs:
  rust:
    uses: dorhawk-software/practices/.github/workflows/rust-ci.yml@v1
    permissions: { contents: read, actions: write }
    with: { gpui: true }
    secrets: { private-terms: "${{ secrets.PRIVATE_TERMS }}" }
```

Any other language (TypeScript, a website, an iPhone app):
`practices-ci.yml@v1`, the commit messages, the lint gate and the coverage
floors on one Linux runner.

For Claude Code, the plugin brings skills to adopt the kit, fix what the
gate finds, and fold in another project:

```text
/plugin marketplace add dorhawk-software/practices
/plugin install practices@dorhawk-practices
```

## Versions

Tags follow semantic versioning: `v1.2.3`, plus a moving `v1` for the
newest 1.x. Projects reference actions and workflows `@v1` and get
non-breaking changes. Each project pulls kit updates itself, weekly, as a
pull request ([how it works](guides/how-it-works.md#updates-each-project-pulls-its-own)). Changes are in [CHANGELOG.md](CHANGELOG.md).

## Licence

MIT ([LICENSE](LICENSE)). Copy anything into anything.
