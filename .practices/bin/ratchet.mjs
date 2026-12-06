// The ratchet check-ui and check-copy share (common/gates.md, "A ratchet for a rule you can't meet yet"): a
// baseline of "path<TAB>rule<TAB>count" lines (UI_BASELINE, COPY_BASELINE). A file's findings for one rule
// are held while their count is at most the baseline's; more, and all of them are shown; fewer, and the
// count is to be lowered: a count may only fall. What is held is counted on every run and listed by --held,
// so the debt stays in sight (the owner, 2026-12-04: "how will I know which stuff still needs fixing if we
// ratchet?").
import { existsSync, readFileSync, writeFileSync } from "node:fs";

const keyOf = (file, rule) => `${file.replace(/^\.\//, "")}\t${rule}`;
const plural = (n, word) => `${n} ${word}${n === 1 ? "" : "s"}`;

// The counts a baseline allows, by "path<TAB>rule"; none when there is no file.
export function readBaseline(path) {
  const allowed = new Map();
  if (!path || !existsSync(path)) return allowed;
  for (const line of readFileSync(path, "utf8").split("\n")) {
    const parts = line.split("\t");
    if (!line.startsWith("#") && parts.length === 3 && /^\d+$/.test(parts[2])) allowed.set(`${parts[0]}\t${parts[1]}`, +parts[2]);
  }
  return allowed;
}

function countsOf(findings) {
  const counts = new Map();
  for (const f of findings) counts.set(keyOf(f.file, f.rule), (counts.get(keyOf(f.file, f.rule)) || 0) + 1);
  return counts;
}

// Today's findings, each { file, rule }, written as the baseline. noun: what a file is ("board").
export function writeBaseline(path, findings, { tool, what, noun }) {
  const lines = [...countsOf(findings)].sort(([a], [b]) => a.localeCompare(b)).map(([k, n]) => `${k}\t${n}\n`);
  writeFileSync(path, `# ${what}, per ${noun} and rule: "path<TAB>rule<TAB>count".\n` +
    `# ${tool} fails when a count rises, and when it falls until it is lowered here; ${tool} --held lists them.\n` +
    `# Written by ${tool} --write-baseline; at zero, delete the file.\n` + lines.join(""));
  console.log(`${tool}: wrote ${path}, ${plural(findings.length, "finding")} on ${plural(new Set(findings.map((f) => f.file)).size, noun)}.`);
}

// Splits the findings into those shown and those the baseline holds, with a note for each count that
// rose or fell. checked: the files this run read (a count falls only on a file it read).
export function ratchet(findings, allowed, checked, baseline) {
  const counts = countsOf(findings), read = new Set([...checked].map((f) => f.replace(/^\.\//, "")));
  const holds = new Set(), notes = [];
  for (const k of new Set([...counts.keys(), ...allowed.keys()])) {
    const have = counts.get(k) || 0, may = allowed.get(k), [file, rule] = k.split("\t");
    if (may === undefined) continue;
    if (have > may) notes.push(`${file} [${rule}]: ${plural(have, "finding")}, more than the ${may} ${baseline} allows: fix the new ones (below).`);
    else {
      holds.add(k);
      if (have < may && read.has(file)) notes.push(`${file} [${rule}]: down to ${have}: lower its number in ${baseline} to ${have}` + (have === 0 ? ", or remove its line." : "."));
    }
  }
  const shown = [], held = [];
  for (const f of findings) (holds.has(keyOf(f.file, f.rule)) ? held : shown).push(f);
  return { shown, held, notes };
}

// The notes, as a group of findings of their own, each with its fix.
export function printNotes(notes) {
  if (!notes.length) return;
  console.log(`\n[ratchet] ${plural(notes.length, "finding")}. Rule: A ratchet for a rule you can't meet yet: a count may only fall (.practices/docs/common/gates.md).`);
  for (const n of notes) console.log(`  - ${n}`);
}

// The line every run that holds something prints, so the held debt stays in sight.
export function heldLine(held, { tool, noun, baseline, listed }) {
  if (!held.length) {
    if (listed) console.log(`${tool}: nothing held (${baseline}).`);
    return;
  }
  const files = new Set(held.map((f) => f.file)).size;
  console.log(`${tool}: ${plural(held.length, "finding")} held on ${plural(files, noun)} (${baseline}); ` +
    (listed ? "listed above: fix them, then lower their counts there." : `list them with ${tool} --held.`));
}
