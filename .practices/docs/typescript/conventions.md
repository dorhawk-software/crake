# TypeScript: code conventions

Braces everywhere, strict types, no stray console calls, heavy modules
loaded late, and every patched dependency carrying its reason. Written
for TypeScript apps, React Native first.

Three rules that began here hold in every language, with TypeScript's
how beside them:
[errors written for people](../common/simple-code.md#errors-are-written-for-people)
(typed codes the UI turns into words),
[platform code behind an interface, with a test double](../common/testing.md#platform-code-behind-an-interface-with-a-test-double)
and [a rule is an error, or it's off with a reason](../common/gates.md#a-rule-is-an-error-or-its-off-with-a-reason)
(ESLint's disables, each counted).

Links point at commits in [Obálka](https://github.com/dorhawk-software/obalka),
a React Native app. Most of its history before 2026-11-10 was squashed
into one commit, so some reasons cite its specs (`specs/NNN-*`) instead.

## Braces around every body

**What.** Every `if`, `else`, `for`, `while` and `do` body has braces, even
a single statement.

**Why.** It was the owner's stated style from the start: a one-line body
invites an edit that adds a second line outside it, and braced bodies keep
diffs to the changed line. Obálka's constitution (v1.1.0) made it a rule.

**Apply.** ESLint: `curly: ['error', 'all']`. Never `if (x) return;`:
```ts
if (x) {
  return;
}
```

**Check.** `npx eslint .` passes with the rule on.

## Strict types, and every escape counted

**What.** `strict: true` at least. New projects also turn on
`noUncheckedIndexedAccess` and `forceConsistentCasingInFileNames`. An
`any` is an untyped value (`check-types`); a `@ts-` comment or an
`as unknown as` is an escape, allowed only where the project lists it
(`check-unsafe`, common/typed-code.md).

**Why.** Obálka inherited only `strict` from React Native's base config,
which sets `forceConsistentCasingInFileNames: false`. A file pair that
differed only by case passed on Linux and failed with 196 errors on a Mac
([3cbb48f](https://github.com/dorhawk-software/obalka/commit/3cbb48f)).
Its UI library's types needed an `any` wrapper, kept with a dated TODO.

**Apply.**
1. Extend the framework's base config, then turn on the flags above.
2. Don't add the `dom` lib to a React Native project. It type-checks
   globals the phone's engine (Hermes) doesn't have.
3. An escape that must stay (a library's wrong types) is marked
   `// practices-allow unsafe: <the library and its issue>`.

**Check.** `check-types` (any) and `check-unsafe` in `lint`.

## No direct console calls in the app

**What.** Code under `src/` never calls `console.*` directly. It logs
through one logger that strips credentials and personal data.

**Why.** A phone's console reaches device logs and crash tooling. Obálka
forbids direct calls with a test (`noPlaintextSecrets`). Its logger then
went unused, which the audit flagged: a rule with an unused tool behind it
is half a rule.

**Apply.** A logger module with a deny-list of credential shapes. An ESLint
`no-console` error (or a source-scan test) in `src/`. Use the logger.

**Check.** `grep -rn 'console\.' src` is empty outside the logger.

## Heavy modules load lazily, with `require`

**What.** A heavy library (a PDF parser, a crypto fallback) is loaded
inside the function that needs it, with `require`, never `await import()`
under Metro.

**Why.** Metro turns `import()` into an async bundle. In Obálka it failed
with "Could not load bundle" and the caller took that for a valid empty
result. Loading at start-up slowed every launch.

**Apply.** `const { parse } = require('heavy-lib');` inside the function.
Long work yields between steps and has a cap, so the UI thread never
freezes.

**Check.** `grep -rn 'await import(' src` is empty.

## Patched dependencies: why, when to remove, pinned exactly

**What.** Every `patch-package` patch has a line in the docs: what it
fixes, the upstream issue, and the version that makes it unneeded. The
patched package is pinned to an exact version. A failed patch fails the
install.

**Why.** In Obálka, `npm audit fix` moved a patched package to a version
the patch no longer applied to, and the app lost per-account cookie
isolation until it was pinned
([83b239d](https://github.com/dorhawk-software/obalka/commit/83b239d)).
Four of its five patches had no written reason or removal condition.

**Apply.**
1. `"postinstall": "patch-package --error-on-fail"`.
2. Pin: `"react-native-blob-util": "0.24.9"`, no caret.
3. A table in `docs/engineering/` per patch: package, why, upstream link,
   remove when.

**Check.** Every file in `patches/` has a row; every patched package has
an exact version in package.json.
