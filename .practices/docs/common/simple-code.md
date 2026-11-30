# Simple code

KISS comes first: the fewest lines that do the job, readable at a
glance. SOLID keeps simple from turning into spaghetti: each unit has
one job and takes only what it needs. Both apply to main code and to
tests alike. The owner, 2026-11-28: "KISS still does not mean a
spaghetti code, that is where SOLID comes into play."

Two checks hold it: `check-simple` measures each function, and
`check-contracts` reads each file against the contracts of what it
calls. Both run in pre-commit and in claude-hook, so an agent can't skip
them.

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

**Check.** `check-simple` measures each function. It reads Python through
`ast`, and the brace languages with comments and strings blanked. The
ceilings are settings (`SIMPLE_CCN`, `SIMPLE_NESTING`, `SIMPLE_LINES`,
`SIMPLE_PARAMS`). It runs in lint, in claude-hook after each edit and
before the turn ends, and in pre-commit on the staged code. Generated
code is left out with `SIMPLE_EXCLUDE`.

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
