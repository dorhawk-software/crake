// check-ui's concentric check (ui/visual-craft.md, "A rounded shape inside
// another is concentric"): ui-each.mjs calls concentricAudit at every
// render, since a width can move what sits under a corner. No packages.
//
// A box that paints its edge (a ground unlike the one behind it, a border
// or a shadow) with a rounded corner, short of a pill, is read corner by
// corner. Under each corner sits the nearest painted shape inside it, at
// its own insets from the two edges; with none, the box's content, inset
// by the box's own border and padding (a text line's leading isn't
// padding, so its glyph box isn't read). Where the curve reaches what is
// under it (the smaller inset is under the radius):
// - the two insets differ by more than 1 px: the curve comes closer on
//   one axis, and the padding reads uneven;
// - the outer radius isn't the inner one plus the inset, within 1 px;
//   around content, whose corner is square, more than the padding.
// Marked data-allow="concentric: <the reason>", the name check-scale's
// marker uses in source.
//
// Why: a designer's review of an app's store screenshots (2 Dec 2026):
// a card drew a 28 pt corner over 14 pt of padding, so the curve came
// closer to the text at the corner than the edges did, and the vertical
// and horizontal padding read as different though both were 14.

// --- What runs in the page: the findings for one render.
function page() {
  const out = [], cs = (e) => getComputedStyle(e);
  const allowed = (e) => {
    for (let a = e; a; a = a.parentElement) {
      const v = a.getAttribute("data-allow");
      if (v && v.split(";").some((p) => p.split(":")[0].trim() === "concentric")) return true;
    }
    return false;
  };
  const label = (e) => e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + [...e.classList].map((c) => "." + c).join("");
  const words = (e) => e.textContent.replace(/\s+/g, " ").trim().slice(0, 40);
  const alpha = (c) => { const m = /rgba?\(([^)]+)\)/.exec(c); if (!m) return 0; const p = m[1].split(/[,\s/]+/).filter(Boolean); return p.length > 3 ? parseFloat(p[3]) : 1; };
  const ground = (e) => {
    const s = cs(e);
    if (alpha(s.backgroundColor) > 0.05) return s.backgroundColor;
    if (s.backgroundImage !== "none") return s.backgroundImage;
    return /^(IMG|VIDEO|CANVAS|PICTURE)$/.test(e.tagName) ? "picture" : null;
  };
  const behind = (e) => { for (let a = e.parentElement; a; a = a.parentElement) { const g = ground(a); if (g) return g; } return "none"; };
  const bordered = (s) => ["Top", "Right", "Bottom", "Left"].some((k) => parseFloat(s[`border${k}Width`]) > 0 && alpha(s[`border${k}Color`]) > 0.05);
  // A box whose edge someone sees: a ground unlike what's behind it, a border, or a shadow.
  const edged = (e) => {
    const s = cs(e), g = ground(e);
    return (g && g !== behind(e)) || bordered(s) || s.boxShadow !== "none";
  };
  const shown = (e) => {
    if (e.closest("svg, [aria-hidden=true], [inert]")) return false;
    const r = e.getBoundingClientRect();
    return r.width >= 8 && r.height >= 8 && cs(e).visibility === "visible";
  };
  const CORNERS = [
    { name: "top-left", prop: "TopLeft", x: "left", y: "top" },
    { name: "top-right", prop: "TopRight", x: "right", y: "top" },
    { name: "bottom-right", prop: "BottomRight", x: "right", y: "bottom" },
    { name: "bottom-left", prop: "BottomLeft", x: "left", y: "bottom" },
  ];
  const radius = (e, c) => parseFloat(cs(e)[`border${c.prop}Radius`]); // the horizontal radius; an elliptical corner is a pill's business
  const inset = (outer, inner, side) => (side === "left" || side === "top" ? inner[side] - outer[side] : outer[side] - inner[side]);
  const pad = (s, side) => { const k = side[0].toUpperCase() + side.slice(1); return parseFloat(s[`border${k}Width`]) + parseFloat(s[`padding${k}`]); };
  const fmt = (v) => String(Math.round(v * 10) / 10);
  // The box the content draws in: every text run and picture inside, as drawn.
  const contentBox = (e) => {
    const rects = [];
    const walk = document.createTreeWalker(e, NodeFilter.SHOW_TEXT);
    for (let t = walk.nextNode(); t; t = walk.nextNode()) {
      if (!t.data.trim() || !shown(t.parentElement)) continue;
      const g = document.createRange();
      g.selectNodeContents(t);
      rects.push(...g.getClientRects());
    }
    for (const x of e.querySelectorAll("img, svg, video, canvas, input, select, textarea")) if (shown(x) || x.tagName === "svg") rects.push(x.getBoundingClientRect());
    const live = rects.filter((q) => q.width > 0 && q.height > 0);
    if (!live.length) return null;
    return { left: Math.min(...live.map((q) => q.left)), top: Math.min(...live.map((q) => q.top)), right: Math.max(...live.map((q) => q.right)), bottom: Math.max(...live.map((q) => q.bottom)) };
  };
  const border = (s, side) => parseFloat(s[`border${side[0].toUpperCase() + side.slice(1)}Width`]);
  // A board with phone frames is measured inside them: the page around is the board's own layout.
  const frames = [...document.querySelectorAll("[data-frame]")];
  const boxes = frames.length ? frames.flatMap((f) => [...f.querySelectorAll("*")]) : [...document.body.querySelectorAll("*")];
  for (const e of boxes) {
    if (!shown(e) || !edged(e) || allowed(e) || e.hasAttribute("data-island")) continue; // the island's shape is the system's
    const r = e.getBoundingClientRect(), s = cs(e);
    const short = Math.min(r.width, r.height);
    const inner = [...e.querySelectorAll("*")].filter((x) => shown(x) && edged(x));
    const box = contentBox(e);
    const said = [];
    for (const c of CORNERS) {
      const R = radius(e, c);
      if (!(R >= 3) || R >= short / 2 - 0.5) continue; // square, or a pill or a circle
      // The painted shape nearest this corner, inside the curve's reach on both axes.
      let best = null;
      for (const x of inner) {
        const xr = x.getBoundingClientRect(), dx = inset(r, xr, c.x), dy = inset(r, xr, c.y);
        if (dx < -0.5 || dy < -0.5 || dx >= R || dy >= R) continue;
        if (!best || dx + dy < best.dx + best.dy) best = { x, dx, dy };
      }
      if (!best && !box) continue;
      const dx = best ? best.dx : pad(s, c.x), dy = best ? best.dy : pad(s, c.y);
      // Around content, where the content itself starts: its text and pictures, not the boxes they sit in.
      const at = best ? { x: dx, y: dy } : { x: Math.max(dx, inset(r, box, c.x)), y: Math.max(dy, inset(r, box, c.y)) };
      if (Math.max(at.x, at.y) >= R - 0.5) continue; // the content's corner is outside the curve's square
      const reach = Math.min(at.x, at.y);
      // A box that clips draws what lies flush against its inner edge to its own curve (a block of pieces, a screen in its bezel).
      if (s.overflow !== "visible" && Math.min(dx - border(s, c.x), dy - border(s, c.y)) < 0.5) continue;
      const what = best ? `${label(best.x)}${words(best.x) ? ` "${words(best.x)}"` : ""}` : "its content";
      const problems = [];
      if (Math.abs(dx - dy) > 1) problems.push(`${what} is ${fmt(dx)} px in horizontally but ${fmt(dy)} px vertically, so the curve comes closer on one axis and the padding reads uneven`);
      const ri = best ? radius(best.x, c) : 0, d = reach;
      if (best ? Math.abs(R - (ri + d)) > 1 : R - d > 1)
        problems.push(best ? `the ${fmt(R)} px radius isn't ${what}'s ${fmt(ri)} px plus the ${fmt(d)} px between them: use ${fmt(ri + d)} px outside, or ${fmt(R - d)} px inside`
          : `the ${fmt(R)} px radius is more than the ${fmt(d)} px between the edge and the content: make it at most ${fmt(d)} px, or keep the content ${fmt(R)} px in`);
      if (problems.length) said.push({ corner: c.name, what, problems });
    }
    if (!said.length) continue;
    // One finding a box: the corners that agree, then what they found.
    const groups = new Map(); // the same problems: one sentence for their corners
    for (const x of said) groups.set(x.problems.join("; and "), [...(groups.get(x.problems.join("; and ")) || []), x.corner]);
    const parts = [...groups].map(([problems, corners]) => `${corners.length === 4 ? "every corner" : `the ${corners.join(", ")} corner${corners.length > 1 ? "s" : ""}`}: ${problems}`);
    const text = `${label(e)}${words(e) ? ` "${words(e)}"` : ""}, ${parts.join(". At ")}.`;
    out.push({ rule: "concentric", text, where: "", y: Math.round(r.top + scrollY), key: `${label(e)}|${words(e)}` });
  }
  return out;
}

export async function concentricAudit(s) {
  const r = await s("Runtime.evaluate", { expression: `(${page.toString()})()`, returnByValue: true });
  if (r.exceptionDetails) throw new Error(`the concentric check failed in the page: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
  return r.result.value;
}
