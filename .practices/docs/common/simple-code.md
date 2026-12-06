# Simple code

KISS comes first: the fewest lines that do the job, readable at a
glance. SOLID keeps simple from turning into spaghetti: each unit has
one job and takes only what it needs. Both apply to main code and to
tests alike. The owner, 2026-11-28: "KISS still does not mean a
spaghetti code, that is where SOLID comes into play."

Four checks hold it: `check-simple` measures each function,
`check-size` each file, `check-contracts` reads each file against the
contracts of what it calls, and `check-unused` finds what nobody calls.
They run in pre-commit and in claude-hook, so an agent can't skip them.

## Trust the contract

**What.** Code never guards against a case the called code already rules
out. The contract is what the callee promises: its types, its doc
comment, its specification (an OpenAPI file in the repository), its
body. A method that does X and only X is called for X, with no check
"just to be sure" that it didn't also do Y.

**Why.** A payment back end looked up one transaction by its source and
its ID. The API's OpenAPI specification, in the same repository, calls
that pair the primary key: supply both and you get "at most one record".
The lookup still paged through results under a page limit. It stopped on
blank or repeated cursors, rejected a page larger than its size,
re-checked each row's source and deduplicated the IDs. That was about 60
lines where 10 do the same, each line one more place to debug. The
owner, 2026-11-28: "a specific method does X and only X, yet a caller
method assumed the method does X and might also do Y (and checks just to
be sure beforehand - pointless and it complicates the code further)."

**Apply.**
1. Before you guard against a case, read the callee's contract: its
   types, its doc, its specification, its body.
2. When the contract rules the case out, write the code it allows. In the
   lookup: one request, then "found" or "not found".
3. Follow the contract to its consequences. A unique key means no paging,
   no cursor checks, no deduplication. A non-null return means no null
   check. A filtered request means no re-check of the field it filtered
   on.
4. A case the contract leaves open stays guarded. A polymorphic list
   (`oneOf`) still needs its type check.
5. Turn on each language's own rule against a condition its types
   already settle, as an error:
   - TypeScript: `@typescript-eslint/no-unnecessary-condition`;
   - Kotlin: `allWarningsAsErrors`;
   - Swift: `SWIFT_TREAT_WARNINGS_AS_ERRORS`;
   - Java: Error Prone with NullAway, and `-Werror`;
   - Rust: clippy is already denied in lint ([rust/lints.md](../rust/lints.md)).

**Check.** `check-contracts`, in two layers.
- The first finds a language in the repository whose rule above is off,
  read from its build or lint configuration.
- The second gathers, for each code file, the contracts its calls lead
  to. Those are the OpenAPI schemas and operations it names, the doc
  comments and bodies of the functions it calls elsewhere in the
  repository, and the lines of the project's specification
  (`CONTRACTS_SPECS`) that name what the file names. It asks the claude
  CLI which guards they rule out. The model may read further with Read,
  Grep and Glob, and must quote the contract it relies on.

Every line that could hold a guard gets its own verdict, `CONTRACTS_PART`
(25) a call. A line the answer leaves out is asked again, and then fails
the check. Asked "what do you find?", Sonnet found 20 of the 47 guards
Opus found in six files (2026-11-29); asked line by line, with the
specification, 44. On six files the prompt wasn't written against, it
found 29 of 32.

Asked about named files, as in the hooks, it judges the functions that
differ from HEAD, and nothing else of a big file. The baseline holds each
known guard by its line. One it doesn't hold fails, one whose line is
gone must be removed, and a guard the model misses stays known. Until
1.22.0 the baseline counted per file. A project that changed its model
saw the count fall from 306 to 214 in a day, mostly unfixed.

The answers are cached by content in the git directory, so the same
question is asked once. The check fails closed: without the CLI, past its
timeout, or on an answer that isn't the findings, it fails.

The model is asked in pre-commit on the staged code, and by hand. In
claude-hook, in the lint it runs, and on GitHub Actions outside pre-commit only the
first layer runs. Until 1.24.0 the model was asked at each turn's end too:
in one project Opus was asked about 173 files there, and the owner's usage
limit was gone.

It asks Sonnet (`CONTRACTS_MODEL`), which the owner chose on 2026-11-28.
Until 1.24.0 the kit named no model, so each machine asked its CLI's own
default. A call may take 900 s: with four at once, a part took over
300. The call gets no MCP servers: `--tools` limits only the CLI's own
tools. Until 1.24.1 each call loaded the machine's MCP tools: one file
took 644,632 tokens on one machine, and 130,016 without them
(2026-11-30). A run asks 20 times at most (`CONTRACTS_CALLS`); over it,
nothing is asked, and it says how many. `lint` runs its first layer only.
Thinner calls and less effort were tried on seven known guards. They found
5 and 6 of the 7, for about the same cost; the call as it is found 7. A deliberate exception is
`practices-allow contracts: <the reason>` on the function's line or one of
the three above. Whether a guard the model left alone was needed is
still the reviewer's call.

## Take what you use

**What.** A function takes the values it reads, not the object that holds
them (interface segregation). One that needs a transaction ID takes the
ID, not the whole charge attempt.

**Why.** The same lookup took a whole charge attempt to read one field,
then checked that field for null. Every caller had to build an attempt.
The null check was only needed because the type allowed a null the
function never wanted.

**Apply.**
1. Read the function's body. When it reads one member of a parameter,
   take that member, with a type that can't be null.
2. The null check moves to the one caller that may hold a null, or goes.
3. An override, and a callback whose signature a framework or protocol
   fixes, keep their parameters. A protocol requirement the language
   doesn't mark (Swift's `sizeThatFits`) takes the marker below.

4. A type of one value (`data class NightNumber(val value: Int)`,
   typed-code.md) is that value with its name on: take it whole.

**Check.** `check-simple` finds a parameter whose every use reads the same
one member, unless its type holds that one value only. In Java that is a getter (`getX()`, `isX()`, `hasX()`); in
the other languages, a property read with no call. It reads Java, Kotlin,
Swift, JavaScript, TypeScript, Rust, Go and Python. The language's own
values (strings, numbers, collections, dates) are left out, and so is an
override. The rest is the reviewer's: two members of a big object are as
wrong as one.

## Return early

**What.** A function handles its way out first and does its work
unindented: `if (!ready) return` at the top, not the whole body inside
`if (ready) { … }`. An `if … else return` becomes the return first.

**Why.** The owner, 2026-11-28: "always prefer an early return pattern",
which "reduces nesting by a quite large margin".

**Apply.**
1. Invert the condition and return, throw or `continue` at once.
2. In Swift, `guard … else { return }`; in Kotlin, `?: return`.
3. Then write the work at the body's own level.

**Check.** `check-simple` finds a body whose last statement is an `if`
holding most of the function (5 lines or more), and a body that ends in
`if … else` whose `else` only returns or throws.

## Functions stay under the ceilings

**What.** Per function, in main code and tests:
- complexity at most 10: each `if`, loop, `case`, `catch`, `&&`, `||`,
  ternary and elvis adds one;
- nesting at most 3 control blocks deep;
- at most 60 lines of code;
- at most 4 parameters.

**Why.** The owner, 2026-11-28: "this code bloat makes it much more
difficult to debug, tweak, there are sometimes a million lines when a few
wold literally to the same without reducing readability". On Scops, the
first project measured (1,722 functions), 60 lines held: 12 functions
were over it, 7 over 80. Complexity was the real catch: 79 functions
were over 10.

**Apply.**
1. Split a function by what each part does, each part a function whose
   name says it.
2. Return early before reaching for another level.
3. Too many parameters say they belong together: pass the one value they
   describe, or split the function.
4. A project with functions over the ceilings records them once
   (`check-simple --write-baseline`) and lowers the baseline as it fixes
   them ([gates.md](gates.md), "A ratchet for a rule you can't meet yet").
5. A deliberate exception is `practices-allow simple: <the reason>` on the
   function's line or one of the three above, with three words or more.
6. Rust: clippy's `too_many_lines` also runs in lint, at 200 lines in
   `clippy.toml`. A function waiting to be split carries
   `#[expect(clippy::too_many_lines, reason = "split pending")]`, which
   fails once it is short enough, so the list cleans itself.

**Check.** `check-simple` measures each function. It reads Python through
`ast`, and the brace languages with comments and strings blanked. The
ceilings are settings (`SIMPLE_CCN`, `SIMPLE_NESTING`, `SIMPLE_LINES`,
`SIMPLE_PARAMS`). It runs in lint, in claude-hook after each edit and
before the turn ends, and in pre-commit on the staged code. Generated
code is left out with `SIMPLE_EXCLUDE`.

## Files stay under the size limit

**What.** A source file holds at most 700 lines of code, and a test file
at most 1000. Past a limit, the file is split by topic: a folder module
with one file per part. Each module starts with a line saying what it is.

**Why.** A file a person can't hold in their head hides bugs. The first
split in Crake moved about 6,500 lines across 35 files
([6f74697](https://github.com/dorhawk-software/crake/commit/6f74697)).
Obálka, a React Native app, had 16 files over 700 lines, the largest a
2,200-line screen and a 2,400-line string table. The checker once had a
hole: any `#[cfg(test)]` counted as the start of Rust's tests, so a
`mod tests;` near the top let one file reach 736 lines unseen
([6de1e6a](https://github.com/dorhawk-software/crake/commit/6de1e6a)).

**Apply.**
1. Split by topic, never by trimming what users read
   ([gates.md](gates.md#a-size-limit-is-met-by-splitting-never-by-trimming)).
2. A project already over lists today's offenders in
   `.practices/size-allowlist` (`path max-lines`). An entry may only
   shrink; list each file in the not-now list as work to split.
3. Generated code is left out with `SIZE_EXCLUDE`, or marked
   `linguist-generated` in `.gitattributes`.
4. Rust: a folder module with one file per part, its tests in a sibling
   `tests.rs`, and a `//!` line at the top of each module. An inline
   `#[cfg(test)] mod tests { … }` isn't counted; an integration test
   under `tests/` takes the test limit.
5. TypeScript and JavaScript: a test file is under `__tests__/` or named
   `*.test.*` or `*.spec.*`.

**Check.** `.practices/bin/check-size` reads every code language the kit
knows (Rust, Swift, Kotlin, Java, Go, Python, Dart, JavaScript and
TypeScript), with the limits in `SIZE_CODE` and `SIZE_TESTS`. It fails a
file past its limit, a listed file that grew, and one that shrank
without its entry lowered. It runs in lint (claude-hook after a build or
test run, pre-commit, CI). The `//!` line is review.

## Magic numbers have names

**What.** A number in the code (not its tests) has a name: a constant, a
static or an enum's value. Otherwise it carries `// literal: <reason>`
on its line or the line above. 0, 1 and 2 are free.

**Why.** Asked for 2026-10-12. Clippy has no such lint. Crake named 633
numbers across two crates
([8676f1b](https://github.com/dorhawk-software/crake/commit/8676f1b),
[005c7fc](https://github.com/dorhawk-software/crake/commit/005c7fc),
[aa510d2](https://github.com/dorhawk-software/crake/commit/aa510d2)).

**Apply.**
1. Shared units (`SECS_PER_MINUTE`) go in one units file.
2. Rust: Crake's `lint-literals` tool becomes a published crate in a
   later phase. Until then, adopt it crate by crate through
   `.practices/lint.d/`.

**Check.** The kit ships no literal linter; in Rust, the project's own
step in `.practices/lint.d/`. Other languages: review.

## Errors are written for people

**What.** An error a person may see reads as a finished sentence in the
product's voice. Code below the UI returns a typed error: a code,
whether it's recoverable, and a stable key. The UI turns it into words,
through its translations. Every flow that can fail offers a retry or a
way back. An error that crosses a process keeps its wording; nothing is
put in front of it.

**Why.** zbus 6 put its error name in front of the text Crake's users
saw ([76efb39](https://github.com/dorhawk-software/crake/commit/76efb39)).
Obálka maps the server's error codes to its own keys; an unknown code
falls back to the server's own text. Its constitution requires an error
and a retry path in every flow, after a flow failed at its last step
with nothing to do but start over.

**Apply.**
1. Never build user-facing text below the UI. Never show a raw error
   message.
2. Rust: library crates return error enums whose `Display` is the
   sentence; the daemon or CLI adds context with `anyhow`:
   `bail!("The profile names no server, so there's nothing to connect to.")`.
   In a translated app the UI takes `Result<T, Refusal>` with a `said()`
   or a translation key.
3. TypeScript: services return a union of outcomes, and the UI looks up
   the key:
   ```ts
   type LoginError =
     | { code: 'invalidCredentials'; recoverable: true; messageKey: 'login.invalid' }
     | { code: 'serviceDown'; recoverable: true; messageKey: 'login.down' };
   ```

**Check.** Review: would a person understand this message without the
code? Does every error screen have a retry or a way back? No script
reads it.

## What nobody calls is deleted

**What.** A function, property or type that no main code uses is deleted,
with its tests. What only its tests call is dead too. Git keeps it.

**Why.** The owner, 2026-12-01, on Scops: "i noticed some dead code, which
is not being called, at least according to intellij". Both names asked
about were in use: Swift called them, and IntelliJ doesn't see Swift's
calls to a Kotlin Multiplatform core. So its grey names were ignored, and
three really dead ones lay among them. One had lost its caller that
morning, in a commit every gate passed. Rust has the compiler and cargo
machete for this ([rust/lints.md](../rust/lints.md)); Kotlin called from
Swift had nothing.

**Apply.**
1. A change that removes the last call removes the declaration, in the
   same commit.
2. An IDE's grey name in a shared core is checked against the other
   language's code before anything is said about it.
3. What a framework, the system or another project calls, and no file
   here says so, is marked on its line or one of the three above, with
   three words or more:
   `// practices-allow unused: the reference's port, called by the golden tests`.
4. Generated code is marked `linguist-generated` in `.gitattributes`.
5. A project with dead code records it once (`check-unused
   --write-baseline`) and deletes it as it goes.
6. A library, whose callers are elsewhere, sets `UNUSED_OFF` with that
   reason.

**Check.** `check-unused` reads every Kotlin, Swift, Rust, TypeScript and
JavaScript file together, with the manifests, plists, build files and
pages that may name a declaration. In Rust it reads `pub` items (the
compiler finds the private ones), and an inline `#[cfg(test)]` module is
tests; in TypeScript and JavaScript it reads exports (tsc and ESLint find
the rest). It leaves out what something else calls: overrides,
operators, annotated Kotlin, `@main` and `@objc`, Swift's own protocols
and delegates, App Intents' conformers in a Swift file (an `AppIntent`,
`AppShortcutsProvider`, `AppEntity`, `SetFocusFilterIntent` and the
like) and the requirements iOS calls on them, inside the conformer's
own body (`appShortcuts`, `displayRepresentation`,
`typeDisplayRepresentation`, `perform`, `makeConfiguration`; an
extension that doesn't restate the conformance isn't read as one), a Rust item with an attribute such as `#[no_mangle]` or
`#[uniffi::export]`, a route export a web framework calls by its name
(`generateMetadata`, `GET`, `loader`), default exports, `.d.ts` and
`*.config.*` files. It runs
in lint, in claude-hook before the turn ends (not after each edit: a
function is often written before its caller) and in pre-commit. It reads
names, so two declarations of one name hide each other; the reviewer
still looks at what a change stops calling.

## Simple, not spaghetti

**What.** Short functions are not the goal on their own. Each class and
function has one job, depends on what it needs through interfaces it
owns, and never on how another unit works inside. A split that leaves
the parts calling each other back and forth isn't simpler.

**Why.** KISS without SOLID ends as a few long functions that know
everything, or many small ones tangled together. The owner, 2026-11-28:
"KISS still does not mean a spaghetti code, that is where SOLID comes
into play."

**Apply.**
1. Name each unit's one job in a sentence without "and".
2. Inject what a unit calls; never reach into another unit's state.
3. When a split makes two parts call each other, merge them back or find
   the job they share.

**Check.** The reviewer's: whether a unit has one job, and whether a split
decoupled it, takes a reader. The ceilings and "Take what you use" catch
the mechanical half.
