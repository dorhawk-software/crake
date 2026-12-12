// A word that points ("one of them", "jeden z nich", "una de ellas") has its noun in the same
// string (ui/visual-craft.md, "A screen says what it is about"). Each language's rules file builds
// its rule here from its own words: what points, and what counts as the noun it points at. Not a
// language itself: check-copy loads only the files named for a language (en.mjs, cs.mjs).
//
// The noun counts when the string, before the pointer, holds one of these: a number or a
// placeholder with a word after it ("3 goals", "%lld apps"); a plural word after a determiner ("your
// goals", "las metas"); a plural word that starts a sentence ("Days nothing hit its limit"); a list
// ("Sleep, Focus and Reading"); a word that names a group ("its group"). A string that starts in
// lower case goes on from a line before it (wrapped prose), and isn't read. Anything else is a finding:
// "Pick up to 3. When you reach for a closed app, the app asks about one of them" names no noun.
//
// Why: on 8 Dec 2026 a tester read an iPhone app's Czech onboarding, "Vyber až 3. … se zeptá na
// jeden z nich". Nothing on the screen called the tiles goals, so "one of them" pointed at nothing,
// in the English source too.

const GAP = "[\\s\\u00a0]+";

// words: { pointers, numbers, determiners, starters, notStarters, plural, collective, and }
// pointers, numbers, determiners and collective are regex alternations; plural is a RegExp source
// for one plural word; starters is the source of a sentence's first word that is plural;
// notStarters a Set of first words (lower case) that are not; and is the list's "and|or".
export function pointerRule({ id, what, fix, words, example }) {
  const W = "(?<![\\p{L}\\p{N}])";
  const E = "(?![\\p{L}\\p{N}])";
  const place = "(?:\\d+|%(?:\\d+\\$)?(?:ll|l|h)?[dDiuUf@]|\\{[^{}]*\\}|\\$\\{[^{}]*\\}|\\\\\\([^()]*\\))";
  const word = "[\\p{L}][\\p{L}'’-]*";
  const found = [
    // a number, a placeholder or a number's word, then a word: "3 goals", "%lld apps", "three things"
    new RegExp(`(?:${place}|${W}(?:${words.numbers})${E})${GAP}${word}`, "iu"),
    // a determiner, then a plural word: "your goals", "these tiles"
    new RegExp(`${W}(?:${words.determiners})${GAP}${words.plural}${E}`, "iu"),
    // a list of three or more, or two joined: "Sleep, Focus and Reading", "a walk or a book"
    new RegExp(`${W}${word},${GAP}${word},?${GAP}(?:${words.and})${GAP}${word}`, "iu"),
    // a word that names a group of things: "its group", "skupinou"
    new RegExp(`${W}(?:${words.collective})${E}`, "iu"),
  ];
  const starter = new RegExp(`(?:^|[.!?:;][\\s\\u00a0"“„]*)[\\s\\u00a0"“„]*(\\p{Lu}[\\p{L}'’-]*)`, "gu");
  const plural = new RegExp(`^(?:${words.starters})$`, "u");
  const named = (before) => {
    if (found.some((r) => r.test(before))) return true;
    for (const m of before.matchAll(starter)) {
      const w = m[1];
      if (plural.test(w) && !words.notStarters.has(w.toLowerCase())) return true;
    }
    return false;
  };
  return {
    id,
    what,
    fix,
    doc: "ui/visual-craft.md",
    once: true,
    find: new RegExp(`${W}(?:${words.pointers})${E}`, "giu"),
    check: (m) => {
      const before = m.input.slice(0, m.index);
      // A string that starts in lower case goes on from a line before it (prose wrapped in a
      // changelog or a Markdown page), where its noun may be.
      if (/^[\s\u00a0"“„(]*\p{Ll}/u.test(m.input) || named(before)) return "";
      const said = m.input.replace(/\s+/g, " ").trim();
      return `"${m[0].replace(/\s+/g, " ")}" points at a noun this string doesn't name, in "${said.length > 90 ? said.slice(0, 87) + "…" : said}": ${example}`;
    },
  };
}
