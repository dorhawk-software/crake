// check-ui's broken-row check (ui/visual-craft.md, "A line that breaks
// stays one block"): ui-each.mjs calls loneAudit at every render, since a
// width decides where a row breaks. No packages.
//
// A group of chips or buttons (each item paints its own ground, border or
// shadow) laid out on two lines or more: the lines of a wrapping flex row,
// or a stack whose children are rows of items and single items (a row
// that didn't fit, rebuilt as a column of lines). A line spanning less
// than two thirds of the group's content width, while another line of the
// group spans nine tenths or more, is a finding: one item sits at a side
// of its line and the rest of the line is empty. A group with any item
// that paints nothing (a paragraph, a bare link), or with items of unlike
// heights (one 1.5 times another's: a toolbar over a card), isn't read. Marked
// data-allow="lone: <the reason>".
//
// Why: on 5 Dec 2026 an app's home card held a streak counter, a points
// counter and a league chip in a row. At five-digit points it didn't fit
// a narrow phone, and the proposal moved the league chip alone onto a
// second line at its natural width. The owner, on sight: "the design does
// not look uniform, as in there is quite a lot of whitespace".

// --- What runs in the page: the findings for one render.
function page() {
  const out = [], cs = (e) => getComputedStyle(e);
  const SHORT = 2 / 3, FULL = 0.9, TALL = 1.5;
  const allowed = (e) => {
    for (let a = e; a; a = a.parentElement) {
      const v = a.getAttribute("data-allow");
      if (v && v.split(";").some((p) => p.split(":")[0].trim() === "lone")) return true;
    }
    return false;
  };
  const label = (e) => e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + [...e.classList].map((c) => "." + c).join("");
  const words = (e) => (e.getAttribute("aria-label") || e.textContent || "").replace(/\s+/g, " ").trim().slice(0, 30);
  const alpha = (c) => { const m = /rgba?\(([^)]+)\)/.exec(c); if (!m) return 0; const p = m[1].split(/[,\s/]+/).filter(Boolean); return p.length > 3 ? parseFloat(p[3]) : 1; };
  const shown = (e) => {
    if (e.closest("[inert], [aria-hidden=true]")) return false;
    const s = cs(e), r = e.getBoundingClientRect();
    return r.width > 0 && r.height > 0 && s.visibility === "visible" && !/absolute|fixed/.test(s.position);
  };
  // A chip or a button: it draws its own surface.
  const painted = (e) => {
    const s = cs(e);
    return alpha(s.backgroundColor) > 0.05 || s.backgroundImage !== "none" || s.boxShadow !== "none" ||
      ["Top", "Right", "Bottom", "Left"].every((k) => parseFloat(s[`border${k}Width`]) > 0 && alpha(s[`border${k}Color`]) > 0.05);
  };
  const row = (s) => /flex/.test(s.display) && s.flexDirection.startsWith("row");
  // The lines a container lays its items on, or null when it isn't a group of chips on lines.
  const linesOf = (c) => {
    const s = cs(c), kids = [...c.children].filter(shown);
    if (kids.length < 2) return null;
    let lines = [];
    if (row(s) && s.flexWrap !== "nowrap") {
      for (const k of kids) {
        const r = k.getBoundingClientRect();
        const line = lines.find((l) => l.some((x) => { const q = x.getBoundingClientRect(); return r.top < q.bottom - 0.5 && q.top < r.bottom - 0.5; }));
        if (line) line.push(k); else lines.push([k]);
      }
    } else if (!row(s) && !/grid|table|inline/.test(s.display)) {
      // A stack of lines: each child a row of items, or one item.
      lines = kids.map((k) => {
        const inner = [...k.children].filter(shown);
        return row(cs(k)) && cs(k).flexWrap === "nowrap" && inner.length >= 2 && !painted(k) ? inner : [k];
      });
    } else return null;
    if (lines.length < 2 || !lines.some((l) => l.length >= 2) || !lines.flat().every(painted)) return null;
    // Items of about one height: a row of chips, not a toolbar over a card.
    const heights = lines.flat().map((x) => x.getBoundingClientRect().height);
    return Math.max(...heights) <= TALL * Math.min(...heights) ? lines : null;
  };
  const said = new Set();
  for (const c of document.querySelectorAll("body *")) {
    if (!shown(c) || allowed(c)) continue;
    const lines = linesOf(c);
    if (!lines) continue;
    const s = cs(c), box = c.getBoundingClientRect();
    const width = box.width - parseFloat(s.paddingLeft) - parseFloat(s.paddingRight) - parseFloat(s.borderLeftWidth) - parseFloat(s.borderRightWidth);
    if (width < 1) continue;
    const span = (l) => { const rs = l.map((x) => x.getBoundingClientRect()); return Math.max(...rs.map((r) => r.right)) - Math.min(...rs.map((r) => r.left)); };
    const spans = lines.map(span), widest = Math.max(...spans);
    if (widest < FULL * width) continue;
    lines.forEach((l, i) => {
      if (spans[i] >= SHORT * width || l.some(allowed)) return;
      const key = `${label(c)}|${words(l[0])}`;
      if (said.has(key)) return;
      said.add(key);
      const what = l.length === 1 ? `"${words(l[0])}" sits alone on its line` : `the line of ${l.map((x) => `"${words(x)}"`).join(", ")} stops short`;
      const r = l[0].getBoundingClientRect();
      out.push({ rule: "lone", text: `In ${label(c)}, ${what}: it spans ${Math.round(spans[i])} of ${Math.round(width)} px, where another line of the group spans ${Math.round(widest)}.`, where: "", y: Math.round(r.top + scrollY), key });
    });
  }
  return out;
}

export async function loneAudit(s) {
  const r = await s("Runtime.evaluate", { expression: `(${page.toString()})()`, returnByValue: true });
  if (r.exceptionDetails) throw new Error(`the broken-row check failed in the page: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
  return r.result.value;
}
