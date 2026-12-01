// check-ui's report: its findings grouped by rule, one line per fault with every render it showed in (ui-audit.mjs calls it last).
import { RULE } from "./ui-board.mjs";

// runs: each render's findings; rendersOf: how often each board was rendered; without: the boards drawn without a file
// the design tool supplies. Returns how many faults there were.
export function report({ runs, rendersOf, without, files, opts }) {
  const grouped = new Map();
  let measured = 0, skipped = 0;
  for (const run of runs) {
    measured += run.measured.contrastMeasured;
    skipped += run.measured.contrastSkipped;
    for (const f of run.findings) {
      const k = `${run.file}|${f.rule}|${f.key}`;
      if (!grouped.has(k)) grouped.set(k, { ...f, file: run.file, seen: new Set(), copies: 0 });
      const g = grouped.get(k);
      const render = `${run.theme} ${run.width}`;
      if (!g.seen.has(render)) g.seen.add(render); else if (g.seen.size === 1) g.copies++;
    }
  }
  const order = Object.keys(RULE);
  const list = [...grouped.values()].sort((a, b) => order.indexOf(a.rule) - order.indexOf(b.rule) || a.file.localeCompare(b.file) || a.y - b.y);
  let last = "";
  for (const g of list) {
    if (g.rule !== last) {
      last = g.rule;
      const [rule, fix, deliberate] = RULE[g.rule];
      const n = list.filter((x) => x.rule === g.rule).length;
      console.log(`\n[${g.rule}] ${n} finding${n > 1 ? "s" : ""}. Rule: ${rule} (.practices/docs/${RULE[g.rule][3] || "ui/visual-craft.md"}).`);
      console.log(`  Fix: ${fix}`);
      if (deliberate !== "-") console.log(`  Deliberate (${deliberate})? Mark the element or its group: data-allow="${g.rule}: <the reason>".`);
    }
    const seen = g.seen.size === rendersOf.get(g.file) ? "" : ` [${[...g.seen].join(", ")}]`;
    const copies = g.copies ? ` (and ${g.copies} more like it)` : "";
    console.log(`  - ${g.file}, ${g.y} px down: ${g.text}${copies}${g.where ? " " + g.where : ""}${seen}`);
  }
  const n = grouped.size;
  const full = opts.themes.split(/\s+/).filter(Boolean).length * opts.widths.split(/\s+/).filter(Boolean).length * files.length;
  const fewer = runs.length < full ? `; fixed-width boards at their own width, boards with no dark rules in one theme` : "";
  console.log(`\ncheck-ui: ${files.length} board${files.length > 1 ? "s" : ""}, ${runs.length} render${runs.length > 1 ? "s" : ""} (${opts.themes} × ${opts.widths} px${fewer}): ${n ? n + " finding" + (n > 1 ? "s" : "") : "no findings"}.`);
  console.log(`check-ui: contrast measured on ${measured} text runs${skipped ? `; ${skipped} could not be measured` : ""}.`);
  if (without.size) console.log(`Left out: ${opts.supplied} on ${without.size} board${without.size > 1 ? "s" : ""} (UI_SUPPLIED: the design tool's own).`);
  return n;
}
