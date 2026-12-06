# Typed code

A type says what it holds. A reader who sees only a signature knows what
may arrive, and the compiler refuses the rest. Strings, numbers, maps,
lists and pairs are how a value is stored; they don't say what it is.

`check-types` holds these rules in Kotlin, Java, Swift, JavaScript,
TypeScript and Rust. It runs in lint, in claude-hook after each edit and
before the turn ends, and in pre-commit, so an agent can't skip it.

## A structure is a type, never a map

**What.** A fixed set of fields is a class, a struct or an interface. No
`Map<String, String>`, `[String: Any]`, `Record<string, unknown>` or
`HashMap<String, Value>` is passed, returned or kept. No field is read by
its name in a string.

**Why.** A core passed a child between its functions as
`Map<String, String>`. Nothing said which fields it holds, which may be
missing, or which are numbers. The owner, 2026-11-30: it "says absolutely
nothing, nothing at all, about the childs structure and a person can only
guess what will arrive in the map". The core had 22 such declarations in
4,891 lines, and the app read `["born"]` from one.

**Apply.**
1. Write the class: each field with its own type, an optional one marked.
2. Read the outside format once, at the edge, into that class. Past that
   file nothing sees the map.
3. A real lookup (many entries, keys known only at run time) is keyed by
   an ID type or an enum.
4. `Any`, `Object`, `any`, `dynamic` and `serde_json::Value` are the same
   fault: name the type, or a closed hierarchy of the cases.
5. JavaScript has no types to read: set `checkJs`, or write TypeScript.

**Check.** `check-types` (map, any, key, unchecked): a map keyed by
strings, an untyped value, a field read by a string literal, and a
JavaScript file nobody type-checks.

## A closed set is an enum

**What.** A value that is one of a known few is an enum, a sealed
hierarchy, or a union in TypeScript. No string is compared to a literal
or told apart by how it starts. No table is keyed by strings. No row of
string constants stands for an enum. No meaning hangs on a map's order.

**Why.** The same core kept its age bands as `"8–10" to band(…)`. The key
was also what the band function returned and the words on a screen, so a
hyphen for the dash compiled and crashed. The nearest band was found by
its place in the map: reordering the lines changed a child's naps. The
app held a second copy, `case "6–8": 3`. The owner: "this information is
completely lost and everything works only 'by accident'". And
`if (gender == "f") "ji" else "ho"` gave every other text the boy's word.

**Apply.**
1. One enum; each case carries its values
   (`M8_10(months = 8..9, day = …)`).
2. Branch over the enum without `else`, so a new case fails to compile.
3. What the person reads comes from the case, never the other way round.
4. Order that means something is a field, or the enum's declared order.
5. A stored value the program doesn't know is a case of its own
   (`Unknown(raw)`).

**Check.** `check-types` (closed, literal, table, const, order). A name
that is a closed set (`gender`, `kind`, `status`) typed as text; a string
compared to a literal, or tested by its start; entries keyed by strings;
three string constants in a file; a map's order. `TYPES_CLOSED` adds the
project's own names. TypeScript's own unions pass, as the compiler holds
them.

## A value has its own type

**What.** A date is a date, a moment a moment, a length of time a
duration. Each kind of ID is a type of its own, and so are an amount and
a currency. A bare number or text stands alone only when its name says
what it counts or that it is wording.

**Why.** `typealias Minutes = Int` made a clock time and a length of time
one type, so either passed for the other. `chosen(count: Int, bornIso:
String, writtenIso: String)` took its two dates in either order. A
setting's `limits(field: String)` gave any misspelt name "30 min to 8 h".

**Apply.**
1. Use the platform's type: `LocalDate`, `Instant`, `Duration`, `Date`,
   `TimeZone`, `URL`, `UUID`.
2. Otherwise wrap it: Kotlin `@JvmInline value class` or a data class,
   Java `record`, Swift `struct`, Rust newtype, a branded type in
   TypeScript. An alias is not a type.
3. Two parameters in a row of one primitive type can be swapped. Give
   each its type, or pass the one value they describe.

**Check.** `check-types` (id, date, unit, alias, swap, number, text). The
declared name is read against its primitive type. Swift's labelled
arguments can't be swapped, so only its unlabelled ones count.

## A record is not a list or a pair

**What.** Values that belong together are a class whose fields have names.
No `Pair`, tuple, or list read by position. No structure packed into a
string and split again.

**Why.** The waits before each visit travelled as `"3,5,10;5,10,12"`, were
split wherever they were needed, and were read as `waits[0]`, `waits[1]`
and `waits[2]`. A class for them existed, and nobody had to use it.

**Apply.**
1. A class with a field each, even for two.
2. A list holds any number of one type of thing.
3. One file writes and reads the stored text.

**Check.** `check-types` (pair, list, index, parse). Text built for
people, and a position 0, are left alone.

## An escape stays where it is listed

**What.** Every way code steps past what its compiler checks is allowed
only where the project lists it: a folder named in `UNSAFE_ALLOWED`, or
one line marked with why it can't fail. The escapes:
- Rust: `unsafe`, in one crate behind safe functions
  ([rust/conventions.md](../rust/conventions.md#unsafe-code-in-one-crate));
  a marker doesn't excuse it.
- Swift: a force unwrap (`x!`, an implicitly unwrapped `Foo!`), `try!`,
  `as!`, and unsafe memory (`Unsafe…Pointer`, `withUnsafe…`,
  `unsafeBitCast`, `unowned(unsafe)`, `nonisolated(unsafe)`,
  `@unchecked Sendable`).
- Kotlin: `!!`.
- TypeScript and JavaScript: `as unknown as`, `@ts-ignore`, `@ts-nocheck`,
  `@ts-expect-error`. (`any` is an untyped value: "A structure is a type,
  never a map".)

**Why.** Crake kept all its `unsafe` in one crate, so a review of what
could break memory safety was a review of that crate, and
`check-unsafe` held it there. The other stacks had the same escapes with
nothing counting them: on 4 Dec 2026 an iPhone app held 24 (force
unwraps, `nonisolated(unsafe)` statics, `@unchecked Sendable`), a
Kotlin Multiplatform app 163, and a React Native app 33 `as unknown as`
casts. Each is a crash or a type error the compiler was told not to see.

**Apply.**
1. Unwrap with `guard let`, `if let` or `??`; `try?` or `do`/`catch`;
   `as?` with a guard; Kotlin's `?.let`, `?:` or `requireNotNull(x) { "why" }`;
   a type guard or a parser in place of `as unknown as`; fix the type
   error a `@ts-` comment hides.
2. Unsafe memory goes behind a safe function in one folder, named in
   `UNSAFE_ALLOWED`.
3. A value that can't fail (a literal URL, a key the code just set) is
   marked on its line, or on a comment line just above:
   `// practices-allow unsafe: a literal that always parses`.
4. A project that already has escapes: `check-unsafe --write-baseline`
   holds each file's count per kind, and a count may only fall.

**Check.** `check-unsafe` in `lint`: every escape outside the listed
folders, unmarked, past the ratchet's count. Test code is left out but
for Rust's `unsafe`: a crash in a test is a failing test.

## The boundary is one file, named

**What.** An outside format (a stored log, an API, a file) is read and
written in files listed in `.practices/types-boundary`, each with the
format it reads. Only they may hold its values raw: an ID, a date, a number
as its text. A table keyed by strings, a map, names compared as strings and
pairs are the project's own structure, and are found there as anywhere.

**Why.** The maps of that core began as the stored events' arguments, a
format it must keep. Nothing turned them into types at the door, so the
whole core read the format.

Until 2026-11-30 a boundary line skipped the whole file. One project listed
its codecs and wrote `val readers: Map<String, Reader>` in them, public, with
every event's name as a literal. The list hid 146 findings in four files,
and the check had said zero. A generated file hid 170 more: a table keyed by
`"ui/16/665/F3E9DC/clock"`, left out by its name alone. Both are enums and
small types now, which the compiler reads both ways.

**Apply.**
1. "path reason" a line, the reason three words or more.
2. The file exposes types only. Split it when it does anything else.
3. A deliberate exception elsewhere is `practices-allow types: <the
   reason>` on its line, or alone on the one above. One that covers
   nothing is removed.
4. Generated code is read like any other: its generator writes the types.
   Code that isn't the project's own is named in `.gitattributes`
   (`linguist-vendored`, `linguist-generated`). `EXCLUDE` and
   `SIMPLE_EXCLUDE` hide nothing from check-types.
5. A project with findings records them once (`check-types
   --write-baseline`) and lowers the baseline as it fixes them
   ([gates.md](gates.md), "A ratchet for a rule you can't meet yet").
   The baseline holds each line, so a new finding can't hide behind a
   fixed one, and it grows only in the change that brings a newer kit.

**Check.** `check-types` fails on a boundary line without its reason or
its file, or that no raw value needs, on a marker that covers nothing, and
on a baseline that grew. Its last line counts what was left out: read it
before you say "zero". Whether a raw value belongs there is the
reviewer's.
