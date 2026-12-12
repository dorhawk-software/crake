---
name: practices-gate
description: Run a project's practices lint gate (.practices/bin/lint) and coverage floors, and fix what they find the way the practices require. Use when the Claude Code hook reports "Lint gate failed", when a commit is refused by the pre-commit or commit-msg hook, when CI's lint or coverage step fails, or before handing work back in a project that has a .practices folder.
---

# The practices gate

A project with a `.practices/` folder treats every lint as an error. The
gate is the same everywhere: the Claude Code hook after a build or a test
run in any stack (cargo, npm or npx, xcodebuild, swift, Gradle, go, pytest),
the pre-commit hook when code is committed, and CI all run
`.practices/bin/lint`.

## Run it

```sh
nice -n 19 .practices/bin/lint            # quiet when it passes
nice -n 19 .practices/bin/check-coverage  # about a minute: tests, measured
```

Run at the lowest CPU priority: the person is usually working on the same
machine.

## Fix what it finds: never silence it

| It says | Do |
| --- | --- |
| rustfmt failed | `cargo fmt`, then run the gate again. |
| clippy failed | Fix the code. No `#[allow]`. The one exception is a function over the length limit that the project is working down: `#[expect(clippy::too_many_lines, reason = "...")]`, which fails once it's no longer needed. Ask before adding one. |
| cargo deny failed | An advisory: update the crate (a security fix also gets a CHANGELOG line under Fixed, and the person should hear that a hotfix release is worth considering). A licence: don't widen deny.toml's list without asking; find another crate. |
| cargo machete failed | Remove the unused dependency. |
| private names | A client's name, host or address is in a file or message. Replace it with a made-up one (ACME, Globex, `*.example`, 192.0.2.x). Never quote the matched text back anywhere. |
| file sizes | Split the file by topic: a folder module with one file per part. A file in `.practices/size-allowlist` that shrank: lower its number there. |
| unsafe code | Rust `unsafe`: move it behind a safe function in the crate the project allows it in (UNSAFE_ALLOWED in `.practices/config`). Swift: `guard let`/`if let`/`??` for a force unwrap, `try?` or `do`/`catch` for `try!`, `as?` for `as!`; Kotlin `?.let`/`?:` for `!!`; TypeScript a type guard for `as unknown as`, and fix what a `@ts-` comment hid. A value that can't fail: `// practices-allow unsafe: <why, three words or more>` on its line or a comment line above (not for Rust). A count over `.practices/unsafe-baseline`: remove the new one; a count that fell: lower it (it may only fall). |
| GPUI clipping (rounded corners) | Round the child that fills each corner with the parent's radius minus its border, and drop `overflow_hidden`. Only when the clip does other work and every corner child rounds itself: `// practices-allow clip: <reason, three words or more>` on the clip's line or the one above. |
| git hooks | Run `.practices/bin/install-hooks` once in this clone. |
| the design source (check-design) | The project has a UI and no `DESIGN.md`, or its front matter lacks `name:`, `colors:`, `typography:`, `spacing:` or `rounded:`, or leaves one empty. Write it from the product's real code (every colour, type style, spacing and radius, by the code's names), with the person, in the format of `.practices/docs/templates/DESIGN.md.example`; never its placeholder values. In a commit it must be in git. Nothing turns it off and no baseline holds it. |
| warnings are errors | Make the stack it names fail on a warning, as its line says (Cargo's `[workspace.lints]`, `--max-warnings 0`, `SWIFT_TREAT_WARNINGS_AS_ERRORS`, `.treatAllWarnings(as: .error)`, `allWarningsAsErrors`), then fix the warnings that surface. A stack that can't: a `WARNINGS_OFF` line in `.practices/config` with its reason; ask first. |
| dead code | Delete what nobody calls. What a framework or another project calls: `practices-allow unused: <reason>` on its line. |
| findings held (check-ui, check-copy, check-scale, check-views, check-motion, check-design) | Not a failure: the line counts what `.practices/ui-baseline`, `.practices/copy-baseline`, `.practices/scale-baseline`, `.practices/views-baseline`, `.practices/motion-baseline` or `.practices/design-baseline` holds (the Python checks per rule), and `--held` lists each with its fix. A line for a file that isn't there any more: remove it. It is debt: fix it when you touch that file, then lower its count. More than the baseline: fix the new ones. Fewer: lower the count (it may only fall). Write a baseline only when the person agrees. |
| coverage under a floor | Add tests for the lines it lists. Never lower a floor. When a crate is well over its floor, raise the floor in `.practices/coverage-floors`. |
| permission buttons | A button before a system permission prompt says "Continue" ("Pokračovat", "Continuar"), never "Allow" or "Turn on"; the line above it says why. A catalog entry no code uses: delete it. A guide step that names a setting: mark it `practices-allow permission: <reason>`. `[primer]`: name the permission in the title or body, in every shipped language; a view that asks but isn't the primer: mark it. |
| cold reads | Run `.practices/bin/cold-read`: it reads each screen with no current record (its text from `screen-text`, its picture on doubt) against the brief in `ui/visual-craft.md` ("A screen says what it is about"), and writes the record at the path the finding names. A stale hash: the screen changed, read it again. An unclear verdict is fixed on the screen, never in the record. |
| Xcode targets | A target built for the wrong devices: set `TARGETED_DEVICE_FAMILY` on that target (XcodeGen sets "1,2" on each). A gated framework without its entitlement: add the entitlement to that target, or keep the framework out of its sources. |
| UI tests | Pin the language in the launch helper (`-AppleLanguages (en)`); audit every screen with `performAccessibilityAudit()`; run on an iPhone SE simulator at `content_size extra-extra-large`. |
| check-ios-artefact (after an archive) | Fix the target, archive again, and check again before it is uploaded. Never upload an archive that fails. |
| disk under its floor | Stop building. Tell the person what takes the room (the message lists it) and ask before going on. |
| session IDs in a commit message | Remove the trailer or link. A Co-Authored-By line is fine. |

## Before handing work back

- The gate passes, and the coverage floors hold when Rust, JS/TS or Swift
  files under a floor changed.
- If the person runs the app from the build folder, build it last
  (`cargo build`), so what they start is what you changed.
- Anything decided "not now" is written down in the project (its
  not-now list), in the same commit.

The practices behind each rule, with the incident that taught it:
https://github.com/dorhawk-software/practices (rust/lints.md,
rust/coverage.md, common/simple-code.md, common/agent-working-rules.md).
