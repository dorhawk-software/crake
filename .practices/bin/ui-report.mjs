// check-ui's report: its findings grouped by rule, one line per fault with every render it showed in (ui-audit.mjs calls it
// last), less what the ratchet holds (ratchet.mjs: UI_BASELINE, written by check-ui --write-baseline, listed by --held).
import { fitsScreen, RULE } from "./ui-board.mjs";
import { screenless } from "./ui-design.mjs";
import { heldLine, printNotes, ratchet, readBaseline, writeBaseline } from "./ratchet.mjs";

// runs: each render's findings; rendersOf: how often each board was rendered; without: the boards drawn without a file
// the design tool supplies; opts.ratchet: "write-baseline" writes opts.baseline, "held" lists only what it holds.
// Returns how many faults fail the run.
export function report({ runs, rendersOf, without, files, opts }) {
  const sum = fn => runs.reduce((n,r)=>n+(fn(r) || 0),0);
  const types = runs.flatMap(r=>r.cycles?.types || []);
  const byKind = ["switch","checkbox","fold"].map(k=>`${types.filter(t=>t===k).length} ${k}`).join(", ");
  const partial = runs.flatMap(r=>(r.cycles?.partial || []).map(name=>`${r.file} ${r.theme} ${r.width}: ${name}`));
  console.log(`Interaction coverage: ${types.length} completed normal + reduced cycles (${byKind}); ${sum(r=>r.cycles?.reduced)-types.length} reduced only; ${sum(r=>r.cycles?.rows)} separate row presses; ${partial.length} incomplete, ${sum(r=>r.cycles?.skipped)} skipped (repeat family, disabled, hidden, excluded or unsafe target).`);
  if (partial.length) console.log(`Verify these by walk (blocked, replaced, modal or unchanged): ${partial.slice(0,8).join("; ")}${partial.length>8 ? `; ${partial.length-8} more` : ""}`);
  console.log(`Press sample: ${sum(r=>r.pressSample?.count)} targets, ${sum(r=>r.pressSample?.omitted)} eligible omitted across ${sum(r=>!!r.pressSample)}/${runs.length} renders; ${sum(r=>r.pressSample?.samples)} pointer samples; ${sum(r=>r.walkSteps)} declared steps. Hidden journeys and native windows need separate tests.`);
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
  const byPlace = (a, b) => order.indexOf(a.rule) - order.indexOf(b.rule) || a.file.localeCompare(b.file) || a.y - b.y;
  const all = [...grouped.values()].sort(byPlace);
  // A board whose page didn't load measured nothing else: that is never held.
  const missing = all.filter((g) => g.rule === "missing"), holdable = all.filter((g) => g.rule !== "missing");
  if (opts.ratchet === "write-baseline") {
    writeBaseline(opts.baseline, holdable, { tool: "check-ui", what: "Findings on the design boards", noun: "board" });
    return 0;
  }
  const { shown, held, notes } = ratchet(holdable, readBaseline(opts.baseline), files, opts.baseline);
  const heldOnly = opts.ratchet === "held";
  const list = heldOnly ? held : [...missing, ...shown].sort(byPlace);
  if (!heldOnly) printNotes(notes);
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
  const n = list.length;
  const nums = (s) => (s || "").split(/\s+/).filter(Boolean);
  const withPhones = new Set([...nums(opts.widths), ...nums(opts["phone-widths"])]).size;
  const phones = files.filter(fitsScreen).length;
  // A page that fits the screen is also rendered at the phone widths: count those renders as expected.
  const full = nums(opts.themes).length * (nums(opts.widths).length * (files.length - phones) + withPhones * phones);
  const onPhones = phones ? `; ${phones} page${phones > 1 ? "s" : ""} that fit${phones > 1 ? "" : "s"} the screen at ${opts["phone-widths"]} px too` : "";
  const fewer = runs.length < full ? `; fixed-width boards at their own width, boards with no dark rules in one theme` : "";
  console.log(`\ncheck-ui: ${files.length} board${files.length > 1 ? "s" : ""}, ${runs.length} render${runs.length > 1 ? "s" : ""} (${opts.themes} × ${opts.widths} px${onPhones}${fewer}): ${n ? n + " finding" + (n > 1 ? "s" : "") : "no findings"}.`);
  console.log(`check-ui: contrast measured on ${measured} text runs${skipped ? `; ${skipped} could not be measured` : ""}.`);
  if (!opts.design) console.log(`Left out: the design system (no DESIGN.md colours or radii${opts["design-note"] || ""}): the action colour, the palette and the shapes weren't measured.`);
  else if (screenless.size) console.log(`Left out of the action colour and the palette: ${screenless.size} board${screenless.size > 1 ? "s" : ""} marking no screen (data-frame, or a .phone or .device frame): a proposal's page around its screens isn't the product.`);
  if (!opts.scale) console.log(`Left out: the scale (no DESIGN.md, or SCALE_OFF): margins, paddings, gaps and radii weren't measured against one.`);
  if (without.size) console.log(`Left out: ${opts.supplied} on ${without.size} board${without.size > 1 ? "s" : ""} (UI_SUPPLIED: the design tool's own).`);
  heldLine(held, { tool: "check-ui", noun: "board", baseline: opts.baseline, listed: heldOnly });
  return heldOnly ? 0 : n + notes.length;
}
