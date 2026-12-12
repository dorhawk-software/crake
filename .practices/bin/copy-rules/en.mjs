// English: the grammar between words that a script can decide
// (common/voice.md, "Each language's grammar is checked"). The format is
// cs.mjs's; check-copy runs these on English copy only (<html lang="en">,
// en.json, values-en/, en.lproj/, an `en: {` block, or COPY_LANG=en).

import { pointerRule } from "./pointer.mjs";

const GAP = "[\\s\\u00a0]+";

// Whether a word is said starting with a vowel sound. Spelling decides, except the words below:
// a "you" (a user, a unique, a European, a one-off) and a silent h (an hour, an honest).
const YOU = /^(?:uni(?!mp|nf|nh|nl|nm|nn|ns|nt|nv|rr)|use|usu|usa|uti|uri|ura|ure|uro|uk\b|ubi|ufo|eu|ewe|one|once)/i;
const SILENT_H = /^(?:hour|honest|honou?r|heir)/i;
const LETTER_VOWEL = "AEFHILMNORSX"; // an SMS, an FAQ, an HTML page
function vowelSound(word) {
  if (/^\d/.test(word)) return /^(?:8|11(?!\d{2})|18(?!\d{2}))/.test(word); // an 8, an 11, an 18
  if (word.length > 1 && word === word.toUpperCase() && /^[A-Z]+$/.test(word.replace(/[-'’]/g, ""))) return LETTER_VOWEL.includes(word[0]);
  if (YOU.test(word)) return false;
  if (SILENT_H.test(word)) return true;
  return /^[aeiouAEIOU]/.test(word);
}

export const rules = [
  {
    id: "a-an",
    what: "\"an\" before a vowel sound, \"a\" before the rest",
    fix: "Write \"an\" where the next word is said with a vowel (an hour, an SMS, an 8), \"a\" otherwise (a user, a one-off, a URL).",
    // "a" lower case anywhere, "A" only where a sentence starts: "Plan A or B" is no article.
    find: new RegExp(`(?:(?<![\\p{L}\\p{N}'’-])(a|an)|(?<=^[\\s\\u00a0"“]*|[.!?:][\\s\\u00a0]+)(A|An))${GAP}([\\p{L}\\p{N}][\\p{L}\\p{N}'’-]*)`, "gu"),
    check: (m) => {
      const said = m[1] || m[2], word = m[3], want = vowelSound(word) ? "an" : "a";
      if (said.toLowerCase() === want) return "";
      return `"${said} ${word}" is "${said[0] === "A" ? want[0].toUpperCase() + want.slice(1) : want} ${word}".`;
    },
  },
  pointerRule({
    id: "pointer",
    what: "a word that points (\"one of them\") has its noun in the same string",
    fix: "Name what it points at before it, in the same string (\"Pick up to 3 goals. … one of them\"), or say the noun instead (\"one of your goals\"). A noun only in the title or on the tiles doesn't count: the person reads this line on its own. Deliberate? Mark it: practices-allow copy: <the reason>.",
    example: "name the noun before it (\"Pick up to 3 goals\") or write it instead (\"one of your goals\").",
    words: {
      pointers: `(?:one|each|either|neither|none|any|all|both|some|most|many|several|two|three)${GAP}of${GAP}them`,
      numbers: `two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|several|a${GAP}few|a${GAP}couple${GAP}of|many|both|all`,
      determiners: "the|these|those|your|my|our|their|its|his|her|some|other|any|such|own|all|both|many",
      plural: "(?:[\\p{L}'’-]*\\p{L}(?<![sSuUiI])s|people|children|men|women|data|media)",
      starters: "\\p{Lu}[\\p{L}'’-]*\\p{L}(?<![sSuUiI'’])s|People|Children",
      notStarters: new Set(("its was has does yes perhaps sometimes always nevertheless besides afterwards towards whereas as ours yours " +
        "theirs hers gets lets says keeps takes makes works opens closes shows asks counts needs stops starts runs means goes comes " +
        "turns sends helps plays stays ends holds reads looks seems feels knows wants gives puts sits saves adds sets tells uses moves " +
        "thanks news").split(" ")),
      collective: "group|list|set|pair|team|family|bundle|batch|collection|selection|category",
      and: "and|or|nor",
    },
  }),
];

// Buttons whose whole label names no outcome (check-ui outcome, ui/visual-craft.md, "Every button
// names its outcome").
export const vagueButtons = ["cancel", "ok", "okay", "yes", "no", "confirm", "submit", "accept", "decline", "proceed", "abort", "dismiss"];

// A button that starts with one of these asks the person to fetch what the screen is for
// (common/it-just-works.md, "The app loads it by itself"); with one of the second list it is a retry after a failure.
export const loadButtons = ["load", "fetch", "get data", "show data", "retrieve"];
export const retryWords = ["again", "retry"];

// A flow's step as a board says it (a regex, the step first), and how a way back's name starts
// (ui/visual-craft.md, "A way back is a button you can see").
export const stepWords = ["step (\\d+) of (\\d+)"];
export const backWords = ["back", "previous"];
