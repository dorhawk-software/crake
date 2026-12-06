// check-ui's near-edge check (ui/visual-craft.md, "Edges that almost line
// up, line up"): ui-each.mjs calls nearAudit at every render, since a
// width can move a column. No packages.
//
// In one container (the nearest box that paints its edge, a phone frame,
// or the page), each block's first line of text and each picture starts
// somewhere; a right-aligned block ends somewhere. Starts on different
// rows, within 64 px of each other, that are 1 to 4 px apart are a column that almost lines up: the
// start most of them share is the column's, and the others are findings
// (on a tie, all). Centred text isn't read. With data-frame, only inside
// the frames. Marked data-allow="near: <the reason>".
//
// Why: an app's lock-board proposal (4 Dec 2026). One row's icon tile had
// a border and drew 2 px wider than the others, so its app name started
// 2 px right of the names above it. Every other check passed; side by
// side the column looked loose, and nobody could say why.

// --- What runs in the page: the findings for one render.
function page() {
  const out = [], cs = (e) => getComputedStyle(e);
  const allowed = (e) => {
    for (let a = e; a; a = a.parentElement) {
      const v = a.getAttribute("data-allow");
      if (v && v.split(";").some((p) => p.split(":")[0].trim() === "near")) return true;
    }
    return false;
  };
  const label = (e) => e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + [...e.classList].map((c) => "." + c).join("");
  const alpha = (c) => { const m = /rgba?\(([^)]+)\)/.exec(c); if (!m) return 0; const p = m[1].split(/[,\s/]+/).filter(Boolean); return p.length > 3 ? parseFloat(p[3]) : 1; };
  const ground = (e) => {
    const s = cs(e);
    return alpha(s.backgroundColor) > 0.05 ? s.backgroundColor : s.backgroundImage !== "none" ? s.backgroundImage : null;
  };
  const behind = (e) => { for (let a = e.parentElement; a; a = a.parentElement) { const g = ground(a); if (g) return g; } return "none"; };
  const edged = (e) => {
    const s = cs(e), g = ground(e);
    // A divider on one side doesn't enclose anything: a ground, a shadow or a border all round does.
    return (g && g !== behind(e)) || s.boxShadow !== "none" || ["Top", "Right", "Bottom", "Left"].every((k) => parseFloat(s[`border${k}Width`]) > 0 && alpha(s[`border${k}Color`]) > 0.05);
  };
  const frames = [...document.querySelectorAll("[data-frame]")];
  const holder = (e) => {
    let a = e;
    while (!(a.hasAttribute("data-frame") || a === document.body || edged(a))) a = a.parentElement;
    return a;
  };
  const shown = (e) => {
    if (e.closest("[inert]")) return false; // hidden and template content draw no box
    const r = e.getBoundingClientRect();
    return r.width > 0 && r.height > 0 && cs(e).visibility === "visible";
  };
  const roots = frames.length ? frames : [document.body];
  // Each block's first line of its own text, and each picture: where it starts (and ends, when the block is right-aligned).
  const items = [];
  for (const root of roots) for (const e of root.querySelectorAll("*")) {
    if (!shown(e) || allowed(e)) continue;
    const s = cs(e);
    const picture = /^(IMG|CANVAS|VIDEO)$/.test(e.tagName) || (e.tagName === "svg" && !e.parentElement.closest("svg")) || e.getAttribute("role") === "img";
    if (picture && !e.parentElement.closest("[role=img]")) {
      const r = e.getBoundingClientRect();
      items.push({ e, what: e.getAttribute("aria-label") || e.getAttribute("alt") || label(e), left: r.left, right: r.right, top: r.top, bottom: r.bottom, end: false, box: holder(e) });
      continue;
    }
    if (e.closest("svg") || /^inline/.test(s.display) || !e.textContent.trim()) continue;
    // A block whose first line is its own: it begins with text or an inline element (a bold label, an icon), wherever that starts.
    const lead = [...e.childNodes].find((n) => (n.nodeType === 3 && n.data.trim()) || (n.nodeType === 1 && cs(n).display !== "none"));
    if (!lead || (lead.nodeType === 1 && !/^inline/.test(cs(lead).display))) continue;
    const p = cs(e.parentElement), centred = /center/.test(s.textAlign) || (/flex/.test(p.display) && /center/.test(p.justifyContent) && p.flexDirection.startsWith("row")) ||
      (/flex/.test(p.display) && p.flexDirection.startsWith("column") && /center/.test(p.alignItems)) || (/grid/.test(p.display) && /center/.test(p.justifyItems + s.justifySelf));
    if (centred) continue;
    const g = document.createRange();
    if (lead.nodeType === 3) g.selectNodeContents(lead);
    else g.selectNode(lead);
    const first = [...g.getClientRects()].find((q) => q.width > 0);
    if (!first) continue;
    items.push({ e, what: `"${e.textContent.replace(/\s+/g, " ").trim().slice(0, 30)}"`, left: first.left, right: first.right, top: first.top, bottom: first.bottom, end: /right|end/.test(s.textAlign), box: holder(e) });
  }
  const byBox = new Map();
  for (const it of items) byBox.set(it.box, [...(byBox.get(it.box) || []), it]);
  const said = new Set(), GAP = 64;
  for (const [box, list] of byBox) {
    for (const [side, edge] of [["start", (x) => x.left], ["end", (x) => x.right]]) {
      const read = side === "end" ? list.filter((x) => x.end) : list;
      // Columns: the items that start at the same place (within half a pixel).
      const cols = [];
      for (const x of [...read].sort((a, b) => edge(a) - edge(b))) {
        const c = cols[cols.length - 1];
        if (c && edge(x) - c.at <= 0.5) c.items.push(x);
        else cols.push({ at: edge(x), items: [x] });
      }
      for (const a of cols) for (const b of cols) {
        const d = b.at - a.at;
        if (!(d >= 1 && d <= 4)) continue;
        // Neighbours on different rows: two things side by side in one row start where they must, and
        // a start far down the page isn't seen against this one.
        const near = (x, y) => (y.bottom <= x.top || y.top >= x.bottom) && Math.max(y.top - x.bottom, x.top - y.bottom) <= GAP;
        if (!a.items.some((x) => b.items.some((y) => near(x, y)))) continue;
        // Votes are the container's rows (its children), not lines: a name and its sub-line are one row.
        const votes = (c) => new Set(c.items.map((x) => { let r = x.e; while (r.parentElement && r.parentElement !== box) r = r.parentElement; return r; })).size;
        const [va, vb] = [votes(a), votes(b)];
        for (const [off, usual] of va > vb ? [[b, a]] : vb > va ? [[a, b]] : [[a, b], [b, a]]) {
          for (const x of off.items.filter((o) => usual.items.some((u) => near(o, u)))) {
            const key = `${label(box)}|${x.what}|${side}`;
            if (said.has(key)) continue;
            said.add(key);
            const dir = off.at > usual.at ? "right" : "left";
            const others = usual.items.slice(0, 3).map((u) => u.what).join(", ") + (usual.items.length > 3 ? ` and ${usual.items.length - 3} more` : "");
            out.push({ rule: "near", text: `In ${label(box)}, ${x.what} ${side === "start" ? "starts" : "ends"} ${Math.round(Math.abs(off.at - usual.at) * 10) / 10} px ${dir} of where ${others} ${side === "start" ? "start" : "end"}.`, where: "", y: Math.round(x.top + scrollY), key });
          }
        }
      }
    }
  }
  return out;
}

export async function nearAudit(s) {
  const r = await s("Runtime.evaluate", { expression: `(${page.toString()})()`, returnByValue: true });
  if (r.exceptionDetails) throw new Error(`the near-edge check failed in the page: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
  return r.result.value;
}
