// check-ui's object check (ui/visual-craft.md, "One object, one drawing"):
// every element marked data-object="<its name>" is one appearance of that
// object, and every appearance, on one board or across boards, is drawn
// alike: the same line weight in screen pixels (an SVG shape's stroke-width
// times its scale on screen, or the box's border), the same proportions,
// and the same corner radius for its size (a copy drawn at half the size
// has half the radius; its lines keep their pixels). The drawing most
// appearances share is the object's; an appearance drawn otherwise is the
// finding. Measured once per board, at its first render, and kept in the
// git directory by each board's content like the flow check's anchors, so
// a hook's run on one board still compares it with the others.
// Marked data-allow="object: <the reason>" on an appearance meant to differ.
//
// Why: an app's bird carried a letter onto a pile while mail downloaded.
// The carried letter was almost square with a 5 px line; the pile's
// envelopes were flat with a 1.6 px line. Once it landed it read as a
// different object (the owner: it "looks weird, like the brought envelope
// is designed completely different from the rest").
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { blob, storePath } from "./ui-flow.mjs";

// --- What runs in the page: each appearance's size, line weight and corner radius, in screen pixels.
function page() {
  const out = [];
  const allowed = (e) => {
    for (let a = e; a; a = a.parentElement) {
      const v = a.getAttribute("data-allow");
      if (v && v.split(";").some((p) => p.split(":")[0].trim() === "object")) return true;
    }
    return false;
  };
  const alpha = (c) => { const m = /rgba?\(([^)]+)\)/.exec(c); if (!m) return 0; const p = m[1].split(/[,\s/]+/).filter(Boolean); return p.length > 3 ? parseFloat(p[3]) : 1; };
  const label = (e) => e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + [...e.classList].map((c) => "." + c).join("");
  for (const e of document.querySelectorAll("[data-object]")) {
    const r = e.getBoundingClientRect();
    if (r.width < 0.5 || r.height < 0.5 || allowed(e)) continue; // hidden, or marked to differ
    const s = getComputedStyle(e);
    const lines = [];
    for (const side of ["Top", "Right", "Bottom", "Left"]) {
      const w = parseFloat(s[`border${side}Width`]);
      if (w > 0 && s[`border${side}Style`] !== "none" && alpha(s[`border${side}Color`]) > 0.05) lines.push(w);
    }
    const radii = ["TopLeft", "TopRight", "BottomRight", "BottomLeft"].map((c) => {
      const p = s[`border${c}Radius`].split(" ")[0];
      return p.endsWith("%") ? (parseFloat(p) / 100) * r.width : parseFloat(p);
    });
    // An SVG drawing: each stroked shape's width as drawn on screen, and a rectangle's corner.
    for (const x of [e, ...e.querySelectorAll("*")]) {
      if (!(x instanceof SVGGeometryElement || x instanceof SVGUseElement)) continue;
      const xs = getComputedStyle(x), m = x.getScreenCTM();
      const scale = m ? Math.sqrt(Math.abs(m.a * m.d - m.b * m.c)) : 1;
      const w = parseFloat(xs.strokeWidth);
      if (xs.stroke !== "none" && w > 0 && parseFloat(xs.strokeOpacity) > 0.05) lines.push(xs.vectorEffect === "non-scaling-stroke" ? w : w * scale);
      if (x instanceof SVGRectElement) radii.push(x.rx.baseVal.value * scale);
    }
    const round = (v) => Math.round(v * 100) / 100;
    out.push({
      name: e.getAttribute("data-object"), label: label(e), w: round(r.width), h: round(r.height),
      line: round(lines.length ? Math.max(...lines) : 0), radius: round(Math.max(...radii)), y: Math.round(r.top + scrollY),
    });
  }
  return out;
}

export async function objectAppearances(s) {
  const r = await s("Runtime.evaluate", { expression: `(${page.toString()})()`, returnByValue: true });
  if (r.exceptionDetails) throw new Error(`the object check failed in the page: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
  return r.result.value;
}

// The three ways an appearance can differ, each with its own tolerance at the object's smallest size.
const FEATURES = [
  { value: (a) => a.line, tol: () => 0.25, say: (a) => (a.line ? `lines of ${a.line} px` : "no lines") },
  { value: (a) => a.w / a.h, tol: (small) => Math.max(0.01, 1 / small), say: (a) => `proportions of ${Math.round((a.w / a.h) * 100) / 100}:1` },
  { value: (a, small) => (a.radius * small) / Math.min(a.w, a.h), tol: () => 0.5, say: (a) => `a corner radius of ${a.radius} px at ${a.w}×${a.h} px` },
];

// Appearances whose values lie within the tolerance of their group's first, biggest group first.
function groups(list, value, tol) {
  const sorted = [...list].sort((a, b) => value(a) - value(b));
  const out = [];
  for (const a of sorted) {
    const last = out[out.length - 1];
    if (last && value(a) - value(last[0]) <= tol) last.push(a);
    else out.push([a]);
  }
  return out.sort((a, b) => b.length - a.length);
}

// seen: Map file → { render, appearances } of this run. Returns Map file → findings, each with its render.
export function objectFindings(seen) {
  const store = storePath("practices-object.json");
  let kept = {};
  try {
    kept = existsSync(store) ? JSON.parse(readFileSync(store, "utf8")) : {};
  } catch {
    kept = {};
  }
  for (const [file, k] of seen) kept[file] = { hash: blob(file), ...k };
  const boards = Object.entries(kept).filter(([file, k]) => existsSync(file) && (seen.has(file) || blob(file) === k.hash));
  writeFileSync(store, JSON.stringify(Object.fromEntries(boards)));
  const byName = new Map();
  for (const [file, k] of boards) for (const a of k.appearances) {
    if (!byName.has(a.name)) byName.set(a.name, []);
    byName.get(a.name).push({ file, render: k.render, ...a });
  }
  const found = new Map();
  for (const [name, all] of byName) {
    if (all.length < 2) continue;
    const small = Math.min(...all.map((a) => Math.min(a.w, a.h)));
    const off = new Map(); // appearance → what differs
    for (const f of FEATURES) {
      const value = (a) => f.value(a, small);
      const [usual, second, ...rest] = groups(all, value, f.tol(small));
      if (!second) continue;
      const tie = second.length === usual.length;
      const against = (group, other) => {
        for (const a of group) {
          if (!off.has(a)) off.set(a, []);
          const where = [...new Set(other.map((o) => (o.file === a.file ? "this board" : o.file)))].join(", ");
          off.get(a).push({ mine: f.say(a), theirs: f.say(other[0]), by: `${other.length} of its ${all.length} appearances (${where})` });
        }
      };
      for (const g of [second, ...rest]) against(g, usual);
      if (tie) against(usual, second);
    }
    for (const [a, diffs] of off) {
      if (!seen.has(a.file)) continue;
      const by = new Map(); // the same other appearances: one clause
      for (const d of diffs) by.set(d.by, [...(by.get(d.by) || []), d]);
      const list = (xs) => (xs.length > 1 ? `${xs.slice(0, -1).join(", ")} and ${xs[xs.length - 1]}` : xs[0]);
      const clauses = [...by].map(([who, ds]) => `${list(ds.map((d) => d.mine))}, where ${who} ${who.startsWith("1 of") ? "has" : "have"} ${list(ds.map((d) => d.theirs))}`);
      const text = `The object "${name}" (${a.label}, ${a.w}×${a.h} px) is drawn with ${clauses.join("; and with ")}.`;
      if (!found.has(a.file)) found.set(a.file, []);
      found.get(a.file).push({ render: a.render, rule: "object", text, key: `${name}|${a.label}|${a.y}`, y: a.y, where: "" });
    }
  }
  return found;
}
