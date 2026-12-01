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
Other languages have no checks in the kit yet ([ROADMAP.md](../ROADMAP.md),
phase 7).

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
(claude-hook not in `.claude/settings.json`) or the git hooks. Until they
are on, the rules are read and nothing checks them.

Commit `.practices/` whole. The project then works offline, on a fresh
clone, and in CI with no extra download, and an update PR shows exactly what
changed in the scripts and the rules.

**Never edit `.practices/bin`, `docs` or `rules.md` in a project.** The
next update replaces them. Change them here, with a test in `tests/run`,
and release.

### What an agent gets

After `bin/install`, a new agent session in the project has:
1. **Every rule, every session.** CLAUDE.md loads `.practices/rules.md`:
   a line per rule (about 120, under 6k characters), each group naming its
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
| `check-copy` | each language's grammar between words, by that language's rules file ([common/voice.md](../common/voice.md#each-languages-grammar-is-checked)); copy names its language, and the language ships its rules; a `data-fact` reads the same on every board; an exception is marked `data-allow="copy: reason"` or `practices-allow copy: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-english` | names in English ([common/english-code.md](../common/english-code.md)): no letter outside ASCII in an identifier or a path; with `.practices/foreign-words`, no listed word in an identifier, a path or a key-shaped string (`akce.title`), a translation's value read as copy; an exception is marked `practices-allow english: reason`; the ratchet `.practices/english-baseline` (`--write-baseline`) | lint, Claude hook (edits, Stop), pre-commit |
| `check-simple` | functions under their ceilings, with early returns, taking what they read ([common/simple-code.md](../common/simple-code.md)); an exception is marked `practices-allow simple: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-types` | types that say what they hold ([common/typed-code.md](../common/typed-code.md)); an outside format's files are listed in `.practices/types-boundary`, an exception is marked `practices-allow types: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-scratch` | what scripts write ([common/scratch.md](../common/scratch.md)); an exception is marked `practices-allow scratch: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-cost` | a changed check was benchmarked (`bench`), within its ceilings, and a model is asked only metered ([common/gates.md](../common/gates.md#a-check-is-benchmarked-before-it-ships)); an exception is marked `practices-allow cost: reason` | lint, pre-commit |
| `check-contracts` | no guard against what the called code rules out ([common/simple-code.md](../common/simple-code.md#trust-the-contract)): the languages' redundant-condition rules on, then the claude CLI reads each file against its callees' docs and the OpenAPI specification it names; cached by content, fails closed | lint (CI: the first layer only), Claude hook (Stop), pre-commit |
| `check-site` | a website's facts in the text it serves ([common/product-site.md](../common/product-site.md)): each price and system version a page's JSON-LD claims, the prices in the `llms.txt` beside it, no search or answer crawler shut out by `robots.txt`; an exception is marked `practices-allow site 14.99: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-permission-words` | no "Allow" on a button before a permission prompt ([mobile/app-review.md](../mobile/app-review.md#a-button-that-leads-to-a-permission-prompt-says-continue)); stale catalog entries skipped; an exception is marked `practices-allow permission: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-xcode` | each shipped Xcode target built for `DEVICE_FAMILY`, with the entitlement each gated framework it imports needs ([mobile/app-review.md](../mobile/app-review.md)) | lint, Claude hook (edits, Stop), pre-commit |
| `check-ios-artefact` | a built archive or `.ipa`: each bundle's device family, each binary's linked frameworks against its signed entitlements (macOS) | Claude hook (after `xcodebuild archive` or `-exportArchive`), before an upload |
| `check-ui-tests` | XCUITests pin the language (`UITEST_LANGUAGE`), run the accessibility audit with exceptions that name their element and a picture of each screen, launch the app offline once (`UITEST_OFFLINE`), pass every screen state the app reads (`UITEST_STATES`, ratchet `.practices/unaudited-states`) to an audited test, run on an iPhone SE at a large text size, and have their pictures measured (a script runs `check-bands`) | lint, Claude hook (edits, Stop), pre-commit |
| `check-bands` | the pictures the UI tests keep: no empty band over 48 pt between two pieces of content ([ui/visual-craft.md](../ui/visual-craft.md#a-row-is-as-tall-as-what-it-holds)); `--allow` lists screens meant to be emptier | the project's own script, after its UI tests |
| `check-motion` | no selection animated in Swift, so the old and the new choice never cross-fade ([ui/visual-craft.md](../ui/visual-craft.md#a-selection-switches-at-once)); a deliberate slide is marked `practices-allow motion: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-asked` | the agent's last message asks nothing in prose that belonged in the question dialog ([agent working rules](../common/agent-working-rules.md#feedback-is-asked-in-a-questionnaire)); read from the session's transcript when the turn ends |
| `check-views` | SwiftUI views: no joined line that may wrap at its separator, no alike buttons stacked loose ([ui/visual-craft.md](../ui/visual-craft.md#a-joined-line-breaks-between-its-parts)), no edge swipe as the only way back ([ui/visual-craft.md](../ui/visual-craft.md#a-way-back-is-a-button-you-can-see)), no button that asks the person to load ([common/it-just-works.md](../common/it-just-works.md#the-app-loads-it-by-itself)), no menu built from data ([ui/pickers.md](../ui/pickers.md#a-time-turns-on-a-wheel-a-menu-holds-a-handful)), no stripe down one side of a box ([ui/visual-craft.md](../ui/visual-craft.md#a-box-has-no-stripe-down-one-side)); no Screen Time app name whose height nothing fixes ([ui/visual-craft.md](../ui/visual-craft.md#a-row-is-as-tall-as-what-it-holds)); a deliberate one is marked `practices-allow join|stack|menu|stripe|back|load|stretch: reason` | lint, Claude hook (edits, Stop), pre-commit |
| `check-size` | 700 lines per file, 1000 per integration test, the shrinking allowlist | lint |
| `check-unsafe` | `unsafe` only in `UNSAFE_ALLOWED` | lint |
| `check-gpui-clip` | in a GPUI app, no element both rounded and clipped: GPUI clips to a rectangle ([rust/gpui.md](../rust/gpui.md#rounded-corners-dont-clip)); a clip kept on purpose is marked `practices-allow clip: reason` | lint |
| `check-coverage` | each crate at or over its floor, per OS; floors never lowered | pre-commit, CI |
| `check-commit-msg` | no session IDs or session links; no private names | commit-msg hook |
| `install-hooks` | points git at `.practices/hooks` (`--check` to verify) | once per clone; lint checks it |
| `check-ui` | design boards rendered in headless Chrome at each width and theme: nothing past its surface, buttons follow their column and name their outcome, 8 px between targets, 11 px text, contrast and the rest of [ui/visual-craft.md](../ui/visual-craft.md)'s measurable rules, and each mark at its smallest size ([ui/identity-pass.md](../ui/identity-pass.md)); `data-allow="rule: reason"` marks a deliberate exception | Claude hook (edits, Stop), pre-commit |
| `check-page` | proposal and review pages (`UI_PAGES`) at 375 and 390 px, as the owner reads them on a phone: nothing scrolls sideways, no one-letter word ends a line where its language ties it, no image past the screen or blurred past 2x, the doctype, charset and language there ([ui/design-before-build.md](../ui/design-before-build.md#proposal-pages-pass-a-checklist-before-review)); every screen mock carries the record of its critique, unchanged since ([the same](../ui/design-before-build.md#every-mock-is-critiqued-before-its-shown-and-again-after-it-changes)) | Claude hook (edits, Stop), pre-commit |
| `check-hooks` | `.claude/settings.json` still runs `claude-hook` after edits and on Stop | pre-commit |
| `claude-hook` | disk floor after every command; lint after cargo builds; check-ui on a board that changed, check-page on a proposal page that changed, check-voice and check-copy on copy that changed, check-permission-words on copy or code, check-motion and check-views on Swift, check-xcode and check-ui-tests on Xcode files, check-english on any file; check-ios-artefact after an archive; on Stop, the turn can't end while a changed file fails a gate | Claude Code; when the turn ends, check-asked on the session's transcript |
| `disk-guard` | keeps `DISK_FLOOR_GB` free where cargo builds | Claude hook |
| `prune-caches` | deletes GitHub caches a newer one of the same kind replaced | CI on main |
| `sweep-target` | keeps only the build units cargo used, before caching by hand | CI, packaging |

The settings each script reads are in [templates/config](../templates/config),
with their defaults in `scripts/lib.sh`.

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
| `prune-caches` | `true` | deletes replaced caches after a run on the default branch |

| Secret | What it does |
| --- | --- |
| `private-terms` | the patterns `check-private` searches for in CI; without it the check says it skipped |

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
and after a cargo build, test, check, clippy, run or nextest it runs the lint
gate. After any edit, it runs `check-ui` on each design board whose content
changed, `check-page` on each proposal page that changed, `check-voice` on
each copy file that changed, and `check-copy` on
each board or copy file that changed, and on any that failed before. A
change to copy or code runs `check-permission-words`; one to Swift runs
`check-motion` and `check-views`; one to an Xcode
project, an entitlements file, Swift or a test script runs `check-xcode`
and `check-ui-tests`; any file that changed or was added runs
`check-english` on its path and names; code that changed runs `check-simple` and `check-types`;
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
