# Rust: code conventions

One workspace, lints and versions set once at the top, all unsafe code behind one safe layer, logs on stderr and config that refuses what it doesn't know.

Four rules that began here hold in every language, with Rust's how beside them: [platform code behind an interface](../common/testing.md#platform-code-behind-an-interface-with-a-test-double) (the `sys/` modules), [errors written for people](../common/simple-code.md#errors-are-written-for-people), [magic numbers have names](../common/simple-code.md#magic-numbers-have-names) and [files stay under the size limit](../common/simple-code.md#files-stay-under-the-size-limit) (a folder module split by topic, a sibling `tests.rs`, a `//!` line at the top of each module).

Links point at commits in [Crake](https://github.com/dorhawk-software/crake).

## One workspace, set once

**What.**
- The workspace uses resolver 3 and edition 2024.
- `[workspace.package]` sets `version`, `edition`, `license` and `publish = false`, and every crate inherits them.
- Third-party versions live once, in `[workspace.dependencies]`.
- `[workspace.lints]` is shared (see [lints.md](lints.md)).
- Each dependency gets a comment saying why it's there.

**Why.** A version repeated in several crates drifts. An app's crates aren't published, so `publish = false` prevents an accident ([0b63fbb](https://github.com/dorhawk-software/crake/commit/0b63fbb)).

**Apply.**
```toml
[workspace]
resolver = "3"
members = ["crates/*"]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "GPL-3.0-or-later"
publish = false

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
```
In a crate: `serde.workspace = true`.

**Check.** `grep -h '^[a-z_-]* = "' crates/*/Cargo.toml | sort | uniq -d` finds no third-party crate versioned in two crates.

## Unsafe code in one crate

**What.**
- Every `unsafe` block lives in one crate (for example `<app>-os`), behind safe functions, each with a `// SAFETY:` comment.
- Every other crate root says `#![forbid(unsafe_code)]`.
- `.practices/bin/check-unsafe` also catches what a `cfg` hides from the compiler, as well as tests and build scripts.
- Rust's case of a rule for every stack: [an escape stays where it is listed](../common/typed-code.md#an-escape-stays-where-it-is-listed).

**Why.** "A review of what could break memory safety is a review of this crate" (asked for 2026-10-14; [91388a7](https://github.com/dorhawk-software/crake/commit/91388a7), [ffff883](https://github.com/dorhawk-software/crake/commit/ffff883)). A crate can't partly override workspace lints, so the attribute plus the grep is the design.

**Apply.**
- Set `UNSAFE_ALLOWED="crates/app-os"` in `.practices/config`; leave it empty for "no unsafe anywhere".
- `std::env::set_var` is unsafe in edition 2024. It goes in the OS crate too. Tests stop setting environment variables, because that races with the test threads; pass the value in instead.

**Check.** `.practices/bin/check-unsafe` in `lint`.

## Logs to stderr

**What.** Use `tracing` with `EnvFilter`, defaulting to `info`. Write to stderr, with ANSI colours only when stderr is a terminal.

**Why.** launchd keeps only stderr, and a Mac's logs were empty for days. The systemd journal showed escape codes around every level ([450bf93](https://github.com/dorhawk-software/crake/commit/450bf93)).

**Apply.**
```rust
tracing_subscriber::fmt()
    .with_writer(std::io::stderr)
    .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stderr()))
    .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
    .init();
```

**Check.** Run the service under the OS's supervisor and read its log.

## Config refuses what it doesn't know

**What.** Config structs use `#[serde(deny_unknown_fields)]`. Defaults come through `#[serde(default = "fn")]`. Paths per OS are constants under `#[cfg(unix)]` / `#[cfg(windows)]`.

**Why.** A misspelled key that is silently ignored looks like a bug in the app.

**Apply.** Put the attribute on every struct read from a file.

**Check.** A test reads a file with an unknown key and expects a refusal that names it.

## Windows: the C runtime linked in

**What.** `.cargo/config.toml` sets `+crt-static` for both MSVC targets, and CI fails if a built `.exe` still names `VCRUNTIME140`.

**Why.** A fresh Windows 11 has no VCRUNTIME140.dll, and the app didn't start ([897d900](https://github.com/dorhawk-software/crake/commit/897d900)). CI runners have the runtime installed, so running the programs there doesn't catch it.

**Apply.**
```toml
[target.x86_64-pc-windows-msvc]
rustflags = ["-C", "target-feature=+crt-static"]
[target.aarch64-pc-windows-msvc]
rustflags = ["-C", "target-feature=+crt-static"]
```

**Check.** In CI: `Select-String -Path *.exe -Pattern VCRUNTIME140` finds nothing.

## Measure before claiming numbers

**What.** Performance claims come with a measurement and how it was taken.

**Why.** Crake recorded "performance: never measured" as an open item rather than guess. Its measured fixes come with numbers: 500 rows went from 20 ms a frame to under 2 ms.

**Apply.** See [gpui.md](gpui.md#frame-timing) for the frame-timing recipe. Expect about ±30% noise between runs; compare medians of several.

**Check.** A commit that claims "faster" has a number in it.
