// check-ui's corner check (ui/visual-craft.md, "A block's pieces round only
// its outer corners"): ui-audit.mjs calls cornerAudit at every render, since
// what meets what depends on the width. No packages.
//
// Two painted boxes that share an edge (the same span, under 4 px apart)
// are pieces of one block. A piece's corners on the shared edge are square:
// a rounded one against a square one leaves a notch in the block's side.
// Two tiles both rounded where they meet (a grid of day cells) are separate
// things, and aren't read. The block's own corners
// (a piece's corners on its free edges, or the parent that clips it) may be
// as round as the design says.
//
// Why: a desktop app's "New tunnel" board, 30 Nov 2026. The chosen protocol's
// row and the fold under it were one block, 2 px apart; the row was square,
// the fold kept its own 8 px radius on all four corners, so the block had a
// notch on both sides. Every other check passed, and so did two reviews.

// --- What runs in the page: the findings for one render.
function page() {
  const out = [], cs = (e) => getComputedStyle(e);
  const allowNode = (e, rule) => {
    for (let a = e; a && a.nodeType === 1; a = a.parentElement) {
      const v = a.getAttribute("data-allow");
      if (v && v.split(";").some((p) => p.split(":")[0].trim() === rule)) return a;
    }
    return null;
  };
  const visible = (e) => {
    if (!e || e.closest("template, symbol, defs, clipPath, mask, pattern, marker, [hidden], noscript, head, style, script, title, [aria-hidden=true], [inert], svg")) return false;
    for (let a = e; a && a.nodeType === 1; a = a.parentElement) if (+cs(a).opacity === 0) return false;
    const s = cs(e), r = e.getBoundingClientRect();
    return s.display !== "none" && s.visibility === "visible" && r.width >= 16 && r.height >= 16;
  };
  const label = (e) => {
    const c = typeof e.className === "string" && e.className.trim() ? "." + e.className.trim().split(/\s+/).join(".") : "";
    return e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + c;
  };
  const words = (e) => (e.textContent || "").replace(/\s+/g, " ").trim().slice(0, 40);
  const heads = [...document.querySelectorAll("h1, h2, h3")];
  const where = (e) => {
    let h = null;
    for (const x of heads) if (x.compareDocumentPosition(e) & Node.DOCUMENT_POSITION_FOLLOWING || x.contains(e)) h = x; else break;
    const win = e.closest("[id]");
    return [h ? `under "${words(h)}"` : null, win && win !== e ? `in #${win.id}` : null].filter(Boolean).join(", ");
  };
  const alpha = (c) => { const m = /rgba?\(([^)]+)\)/.exec(c); if (!m) return 0; const p = m[1].split(/[,\s/]+/).filter(Boolean); return p.length > 3 ? parseFloat(p[3]) : 1; };
  // A box someone sees the edge of: its own ground, or a border all round.
  const ground = (e) => {
    const s = cs(e);
    if (alpha(s.backgroundColor) > 0.05) return s.backgroundColor;
    if (s.backgroundImage !== "none") return s.backgroundImage;
    if (parseFloat(s.borderTopWidth) > 0 && parseFloat(s.borderBottomWidth) > 0 && alpha(s.borderTopColor) > 0.05) return "border " + s.borderTopColor;
    return null;
  };
  const behind = (e) => { for (let a = e.parentElement; a; a = a.parentElement) { const g = ground(a); if (g) return g; } return "none"; };
  const boxes = [];
  for (const e of document.body.querySelectorAll("*")) {
    if (!visible(e)) continue;
    const g = ground(e);
    if (!g || g === behind(e)) continue;
    const r = e.getBoundingClientRect(), s = cs(e);
    boxes.push({ e, r, rad: { tl: parseFloat(s.borderTopLeftRadius) || 0, tr: parseFloat(s.borderTopRightRadius) || 0, bl: parseFloat(s.borderBottomLeftRadius) || 0, br: parseFloat(s.borderBottomRightRadius) || 0 } });
  }
  const NEAR = 4, EDGE = 1.5, ROUND = 3;
  const same = (a, b) => Math.abs(a - b) <= EDGE;
  const seen = new Set();
  for (const a of boxes) {
    if (Math.max(a.rad.tl, a.rad.tr, a.rad.bl, a.rad.br) < ROUND) continue;
    for (const b of boxes) {
      if (a === b || a.e.contains(b.e) || b.e.contains(a.e)) continue;
      // Which of a's edges b sits against, with the same span.
      let side = null, gap = 0;
      if (same(a.r.left, b.r.left) && same(a.r.right, b.r.right)) {
        if ((gap = a.r.top - b.r.bottom) > -EDGE && gap < NEAR) side = "top";
        else if ((gap = b.r.top - a.r.bottom) > -EDGE && gap < NEAR) side = "bottom";
      } else if (same(a.r.top, b.r.top) && same(a.r.bottom, b.r.bottom)) {
        if ((gap = a.r.left - b.r.right) > -EDGE && gap < NEAR) side = "left";
        else if ((gap = b.r.left - a.r.right) > -EDGE && gap < NEAR) side = "right";
      }
      if (!side) continue;
      const pair = { top: ["tl", "tr"], bottom: ["bl", "br"], left: ["tl", "bl"], right: ["tr", "br"] }[side];
      const round = Math.max(a.rad[pair[0]], a.rad[pair[1]]);
      if (round < ROUND) continue;
      // Two tiles each rounded on the edge they share (a grid of day cells) are separate things, not a block.
      const facing = { top: ["bl", "br"], bottom: ["tl", "tr"], left: ["tr", "br"], right: ["tl", "bl"] }[side];
      if (Math.min(b.rad[facing[0]], b.rad[facing[1]]) >= ROUND) continue;
      if (allowNode(a.e, "corner") || allowNode(b.e, "corner")) continue;
      const key = label(a.e) + "|" + words(a.e) + "|" + side;
      if (seen.has(key)) continue;
      seen.add(key);
      out.push({ rule: "corner", text: `${label(a.e)} "${words(a.e)}" rounds its ${side} corners (${Math.round(round)} px) where it meets ${label(b.e)} "${words(b.e)}", ${Math.max(0, Math.round(gap))} px away: the block has a notch there.`, where: where(a.e), y: Math.round(a.r.top + scrollY), key });
    }
  }
  return out;
}

export async function cornerAudit(s) {
  const r = await s("Runtime.evaluate", { expression: `(${page.toString()})()`, returnByValue: true });
  if (r.exceptionDetails) throw new Error(`the corner check failed in the page: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
  return r.result.value;
}
