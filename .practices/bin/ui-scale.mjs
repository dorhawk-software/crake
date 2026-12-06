// check-ui's scale check (ui/design-before-build.md, "Every spacing and
// radius is a step of the one scale"): every margin, padding, gap and
// corner radius a board computes is a step of the scale in DESIGN.md's
// front matter, the file check-scale reads. ui-audit.mjs calls scaleAudit
// at every render, since a width can change what is computed. No packages.
//
// It reads what the browser computed, so it sees what check-scale can't:
// an em or a percentage resolved to pixels, a value inherited or set by a
// framework or the browser's own stylesheet, a value a script set. Zero,
// an auto margin, `gap: normal` and a pill (a radius of half the box's
// shorter side or more) pass. A board with a phone frame (data-frame) is
// measured inside its frames only: the page around them is the board's
// own layout, not the design. Marked data-allow="scale: <the reason>".
//
// Why: Shrike's DESIGN.md agreed radii of 4, 6 and 18 and five spacings;
// its screens drew about 30 radii (a designer's review, 2 Dec 2026).
// check-scale reads the source; a value an em, a percentage or a
// framework makes isn't in the source to read.
import { readFileSync } from "node:fs";

// The scale: { spacing: [[name, value]], radius: [[name, value]] }, as check-scale's scale-audit.py reads it.
// A file whose front matter declares neither map has no scale; check-scale asks for one when code needs it.
export function readScale(path) {
  const kinds = { spacing: ["spacing", "space", "spaces"], radius: ["rounded", "radius", "radii"] };
  const scale = { spacing: [], radius: [] }, errors = [];
  let text;
  try { text = readFileSync(path, "utf8"); } catch (e) { return { scale, errors: [`${path}: ${e.message}`] }; }
  const m = /^---\n([\s\S]*?)\n---/.exec(text);
  let kind = null, key = "";
  for (const line of m ? m[1].split("\n") : []) {
    const top = /^([\w-]+)\s*:/.exec(line);
    if (top) {
      key = top[1];
      kind = Object.keys(kinds).find((k) => kinds[k].includes(key)) || null;
      continue;
    }
    const step = /^\s+([\w.-]+)\s*:\s*(.+?)\s*$/.exec(line);
    if (!kind || !step) continue;
    const raw = step[2].replace(/^["']|["']$/g, "");
    const v = /^(-?\d+(?:\.\d+)?)\s*(pt|px|dp)?$/.exec(raw);
    if (v) scale[kind].push([step[1], +v[1]]);
    else errors.push(`${path}: ${key}.${step[1]} is "${raw}", not one number in pt, px or dp.`);
  }
  return { scale, errors };
}

// --- What runs in the page: the findings for one render.
function page(scale) {
  const out = [], cs = (e) => getComputedStyle(e);
  const allowNode = (e, rule) => {
    for (let a = e; a; a = a.parentElement) {
      const v = a.getAttribute("data-allow");
      if (v && v.split(";").some((p) => p.split(":")[0].trim() === rule)) return a;
    }
    return null;
  };
  const label = (e) => {
    const c = e.className.trim() ? "." + e.className.trim().split(/\s+/).join(".") : "";
    return e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + c;
  };
  const words = (e) => e.textContent.replace(/\s+/g, " ").trim().slice(0, 40);
  const fmt = (v) => String(Math.round(v * 100) / 100);
  const onScale = (kind, v) => scale[kind].some(([, s]) => Math.abs(v - s) < 0.25);
  const nearest = (kind, v) => {
    const steps = [...scale[kind]].sort((a, b) => a[1] - b[1]);
    const below = steps.filter((s) => s[1] < v).pop(), above = steps.find((s) => s[1] > v);
    return [below, above].filter(Boolean).map(([n, s]) => `${fmt(s)} (${n})`).join(" or ");
  };
  const alpha = (c) => { const m = /rgba?\(([^)]+)\)/.exec(c); if (!m) return 0; const p = m[1].split(/[,\s/]+/).filter(Boolean); return p.length > 3 ? parseFloat(p[3]) : 1; };
  // A corner someone can see: the box paints a ground, a border or a shadow, clips what it holds, or is a picture.
  const paints = (e, s) => alpha(s.backgroundColor) > 0.05 || s.backgroundImage !== "none" || s.boxShadow !== "none" ||
    ["Top", "Right", "Bottom", "Left"].some((k) => parseFloat(s[`border${k}Width`]) > 0 && alpha(s[`border${k}Color`]) > 0.05) ||
    s.overflow !== "visible" || /^(IMG|VIDEO|CANVAS|IFRAME|PICTURE)$/.test(e.tagName);
  const skipped = "template, symbol, defs, clipPath, mask, pattern, marker, [hidden], noscript, head, style, script, title";
  const frames = [...document.querySelectorAll("[data-frame]")];
  const roots = frames.length ? frames : [document.body];
  const found = new Map(); // label|family|value -> finding
  const note = (e, family, kind, v, side) => {
    const k = `${label(e)}|${family}|${fmt(v)}`;
    if (!found.has(k)) found.set(k, { e, family, kind, v, sides: new Set(), count: 0, els: new Set() });
    const f = found.get(k);
    f.sides.add(side);
    if (!f.els.has(e)) { f.els.add(e); f.count++; }
  };
  for (const root of roots) {
    for (const e of root.querySelectorAll("*")) {
      if (e.namespaceURI !== "http://www.w3.org/1999/xhtml" || e.closest(skipped)) continue;
      const s = cs(e);
      if (s.display === "none" || s.display === "contents") continue;
      const r = e.getBoundingClientRect();
      if (r.width === 0 && r.height === 0) continue;
      if (allowNode(e, "scale")) continue;
      const typed = e.computedStyleMap();
      const inline = s.display === "inline";
      for (const side of ["top", "right", "bottom", "left"]) {
        if (inline && (side === "top" || side === "bottom")) continue; // a line's own height spaces it, not these
        const cap = side[0].toUpperCase() + side.slice(1);
        const pad = parseFloat(s[`padding${cap}`]);
        if (pad > 0.01 && !onScale("spacing", pad)) note(e, "padding", "spacing", pad, side);
        if (String(typed.get(`margin-${side}`)) === "auto") continue;
        const mar = parseFloat(s[`margin${cap}`]);
        if (Math.abs(mar) > 0.01 && !onScale("spacing", Math.abs(mar))) note(e, "margin", "spacing", Math.abs(mar), side);
      }
      if (/flex|grid/.test(s.display) || s.columnCount !== "auto") {
        for (const [prop, side] of [["rowGap", "row"], ["columnGap", "column"]]) {
          if (s[prop] === "normal") continue;
          const g = parseFloat(s[prop]);
          if (g > 0.01 && !onScale("spacing", g)) note(e, "gap", "spacing", g, side);
        }
      }
      if (!paints(e, s)) continue;
      const short = Math.min(r.width, r.height);
      for (const [corner, name] of [["TopLeft", "top-left"], ["TopRight", "top-right"], ["BottomRight", "bottom-right"], ["BottomLeft", "bottom-left"]]) {
        // "8px" or "8px 12px" (horizontal, vertical); a percentage is of the box's width and height.
        const parts = s[`border${corner}Radius`].split(" ");
        const along = [r.width, r.height];
        for (let i = 0; i < Math.min(parts.length, 2); i++) {
          const p = parts[i];
          const v = p.endsWith("%") ? (parseFloat(p) / 100) * along[i] : parseFloat(p);
          if (!(v > 0.01) || v >= short / 2 - 0.5) continue; // square, or a pill or a circle
          if (!onScale("radius", v)) note(e, "radius", "radius", v, name);
        }
      }
    }
  }
  for (const [key, f] of found) {
    const what = f.family === "radius" ? "corner radius" : f.family;
    const sides = [...f.sides].join(", ");
    const many = f.count > 1 ? ` (${f.count} elements)` : "";
    const steps = scale[f.kind].length ? `Use ${nearest(f.kind, f.v)}` : `The scale declares no ${f.kind} steps; declare them`;
    const r = f.e.getBoundingClientRect();
    out.push({ rule: "scale", text: `${label(f.e)} "${words(f.e)}"${many} computes a ${what} of ${fmt(f.v)} px (${sides}), which isn't a ${f.kind} step of the scale. ${steps}.`, where: "", y: Math.round(r.top + scrollY), key });
  }
  return out;
}

export async function scaleAudit(s, scale) {
  const r = await s("Runtime.evaluate", { expression: `(${page.toString()})(${JSON.stringify(scale)})`, returnByValue: true });
  if (r.exceptionDetails) throw new Error(`the scale check failed in the page: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
  return r.result.value;
}
