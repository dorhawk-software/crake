# Code in English

Everything a developer reads is in English, whatever language the
product speaks. The product's own language is a translation: it lives in
the translation files and in the copy people read. Who speaks in that
copy is [voice.md](voice.md).

## Code is in English, even when the product isn't

**What.** Every name in the code is English, even when the product ships
one language only, through i18n. That covers:
- identifiers: types, functions, variables, enum and icon cases;
- file and folder names;
- event names and their fields;
- screen names and design-board names;
- test scenario names (stories, fixtures, launch switches) and test names;
- asset and icon names, and localization keys;
- code comments, and the docs written for developers.

What stays in the product's language: the translations, the copy people
read, and the copy on the design boards. Anything else in another
language is an exception, made explicit, each with its reason.

The test: a programmer who doesn't speak the product's language joins
tomorrow. Every name still tells them what the code does.

**Why.** Scops, a mobile app whose only language is Czech, had piled up
Czech names after a day's build:
- 172 design boards named like `NocJemne.dc.html`, `ZacatekAkce` and
  `TydenTmavy`;
- 94 story scenarios such as `zacatekNarozeni` and `tyden`;
- types such as `AkceStep` and `DraftAkce`, icon cases such as `.den`,
  and localization keys such as `akce.title`;
- proposed event names, `akce_set` and `akce_remove`.

The owner caught it only while answering a questionnaire, and had all of
it renamed before the first TestFlight build. A rename after release
touches stored events and synced data; before it, only code. The owner,
2026-11-28: "Czech is merely a translation, everything programmed in the
app must be in English, even if Czech is the only language the app
supports (through i18n). We must treat the code as if a foreign
programmer would like to join the project in the future."

**Apply.**
1. Name in English from the first line: a screen is `NightGentle`, not
   `NocJemne`; an event is `activity_set`, not `akce_set`.
2. A word with no English twin (a dish, a legal term) gets an English
   name that says what it is. The word itself goes in the copy.
3. A key names what it shows, in English (`activity.title`); its value in
   the translation file is the product's language.
4. Give the check the product's language: copy a starter list to
   `.practices/foreign-words` (Czech:
   `.practices/docs/templates/foreign-words.cs.example`), then add the
   words the project's names tend to borrow. One lowercase word per line;
   a trailing `*` makes a stem (`narozen*`).
5. A deliberate exception is marked on its line or the line above, with
   a reason of three words or more:
   `// practices-allow english: the statute's own term`. A path that must
   keep its name is left out with `ENGLISH_EXCLUDE`, its reason in a
   comment beside it.
6. A project with names to rename keeps a ratchet: run
   `.practices/bin/check-english --write-baseline` once, commit
   `.practices/english-baseline`, and lower it with each rename. At zero,
   delete it (common/gates.md, "A ratchet for a rule you can't meet yet").

**Check.** `check-english` reads every tracked and new file: each
folder's and file's name, and in code its identifiers and string
literals. Code is Swift, Kotlin, Java, Python, JavaScript, TypeScript,
Rust, Go, shell, JSON's keys and values, and an Xcode string catalog's
keys. It finds:
- a name with a letter outside ASCII ("nočníRežim", `Noční.swift`);
- with the word list, a name holding a listed word. Names split at
  camelCase, snake_case, kebab-case, dots and slashes. A word matches
  whole, so "den" never hits "hidden"; diacritics don't matter.

A string literal with no whitespace is a name too: a key (`akce.title`),
a story (`zacatekNarozeni`), an event (`akce_set`). It is copy when it
equals a value in the translation files (`ENGLISH_TRANSLATIONS`): a UI
test that taps "Noc" names a label. A string with whitespace is copy.
Comments and regex literals aren't read, nor the translation files'
values.

Without the word list only the first rule runs, and the check says so.
`ENGLISH_OFF='<reason>'` turns it off, and the reason is printed.

It runs in lint (so CI), in claude-hook after each edit and before the
turn ends, and in pre-commit on what is staged. Whether comments and the
developers' docs are English is the reviewer's, as is whether a name
says what the code does.
