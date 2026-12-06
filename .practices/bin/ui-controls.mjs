// check-ui's control checks: ui-audit.mjs calls controlAudit at every render.
// No packages.
//
// - stack (ui/visual-craft.md, "Alike buttons stacked become one block"): two
//   buttons with a surface of the same look (fill, corners, ink, type, height),
//   one under the other in one column, less than 24 px apart with nothing drawn
//   between. They read as one button twice. One block (a hairline element
//   between its rows) or a word between passes. Three or more alike in a run
//   are a list (rows of one kind), left to review. Options of one question
//   (radio, tab, option, checkbox, switch, menu item) are left to their own rules.
// - menu (ui/pickers.md, "A time turns on a wheel; a menu holds a handful"): a
//   <select>, listbox or menu with more than 12 choices. A time or a list built
//   from data turns on a wheel.
//
// - stripe (ui/visual-craft.md, "A box has no stripe down one side"): a box
//   (an element with its own ground) with a border on one side 2 px or more
//   while the others have none (or under 1 px), or an inset shadow that draws
//   one (inset 4px 0 0). A generic callout's accent, not the product's own
//   sign. A hairline passes; so does an underline with no ground behind it.
// - load (common/it-just-works.md, "The app loads it by itself"): a button whose
//   words start with one of the language's loadButtons (copy-rules/<lang>.mjs),
//   unless one of its retryWords makes it a retry after a failure.
// - step (ui/visual-craft.md, "A way back is a button you can see"): a board
//   that says "Step 2 of 5" (stepWords) has a button or link whose name starts
//   with one of the language's backWords. What a dialog makes inert isn't read.
// - island (mobile/devices.md, "What the system draws is tried where the system
//   draws it"): data-island="expanded", the Dynamic Island held open, is 160 pt
//   tall at most, no words or controls stand under the camera (125 by 37 pt
//   at the middle of its top), which iOS counts in those 160, and every line of
//   words, picture and control lies inside the shape iOS clips the content to:
//   12 pt inside the island, its corners concentric (the island's radius less
//   12), measured on an iPhone 18 Pro with iOS 27.2 (4 Dec 2026).
//
// Why: one iPhone app, 25 Nov 2026. Its Focus card had "Close all until 04:00"
// and "Until a date…" alike, one under the other, and the owner read one button
// twice; its lock's end time came from a menu of 96 quarter hours; and its
// lock's warning was a grey box with a 4 px stripe down its left edge.

// --- What runs in the page: the findings for one render.
function page(cfg) {
  const out = [], cs = (e) => getComputedStyle(e);
  const allowNode = (e, rule) => {
    for (let a = e; a && a.nodeType === 1; a = a.parentElement) {
      const v = a.getAttribute("data-allow");
      if (v && v.split(";").some((p) => p.split(":")[0].trim() === rule)) return a;
    }
    return null;
  };
  const visible = (e) => {
    if (!e || e.closest("template, symbol, defs, [hidden], noscript, head, [aria-hidden=true], [inert]")) return false;
    for (let a = e; a && a.nodeType === 1; a = a.parentElement) if (+cs(a).opacity === 0) return false;
    const s = cs(e), r = e.getBoundingClientRect();
    return s.display !== "none" && s.visibility === "visible" && r.width > 0.5 && r.height > 0.5;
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
  const add = (rule, e, text, key) => out.push({ rule, text, where: where(e), y: Math.round(e.getBoundingClientRect().top + scrollY), key: key || label(e) + "|" + words(e) });
  const alpha = (c) => { const m = c.match(/rgba?\(([^)]+)\)/); if (!m) return c === "transparent" ? 0 : 1; const p = m[1].split(/[ ,/]+/).filter(Boolean); return p.length > 3 ? parseFloat(p[3]) : 1; };

  // stack
  const OPTIONS = "[role=radio], [role=tab], [role=option], [role=checkbox], [role=switch], [role=menuitem], [role=menuitemradio], [role=radiogroup] *, [role=tablist] *";
  const surfaced = (e) => {
    const s = cs(e);
    return alpha(s.backgroundColor) > 0.05 || s.backgroundImage !== "none" || (parseFloat(s.borderTopWidth) > 0 && alpha(s.borderTopColor) > 0.05);
  };
  const look = (e) => { const s = cs(e); return [s.backgroundColor, s.backgroundImage, s.borderTopLeftRadius, s.borderBottomLeftRadius, s.borderTopWidth, s.borderTopColor, s.color, s.fontSize, s.fontWeight, Math.round(e.getBoundingClientRect().height / 2)].join("|"); };
  const buttons = [...document.querySelectorAll("button, [role=button], a[href]")]
    .filter((e) => visible(e) && !e.matches(OPTIONS) && surfaced(e));
  // Pairs first; a run of three or more alike is a list, and is left to review.
  const pairs = [], next = new Map(), prev = new Map();
  for (const a of buttons) {
    const ra = a.getBoundingClientRect();
    for (const b of buttons) {
      if (a === b || a.contains(b) || b.contains(a)) continue;
      const rb = b.getBoundingClientRect();
      const gap = rb.top - ra.bottom;
      if (gap < -0.5 || gap >= 24 || Math.abs(ra.left - rb.left) > 2 || Math.abs(ra.width - rb.width) > 2) continue;
      if (look(a) !== look(b)) continue;
      next.set(a, b); prev.set(b, a); // a run counts alike neighbours, whatever is drawn between
      // Anything drawn between them, in their column: a hairline, a word.
      let between = false;
      if (gap > 0.5) {
        for (const e of document.querySelectorAll("body *")) {
          if (e === a || e === b || e.contains(a) || e.contains(b) || a.contains(e) || b.contains(e) || !visible(e)) continue;
          const r = e.getBoundingClientRect();
          if (r.bottom <= ra.bottom + 0.25 || r.top >= rb.top - 0.25 || r.right <= ra.left || r.left >= ra.right) continue;
          if (r.height < 0.5 && r.width < 0.5) continue;
          between = true;
          break;
        }
      }
      if (between) continue;
      pairs.push([a, b, gap]);
    }
  }
  for (const [a, b, gap] of pairs) {
    {
      if (prev.has(a) || next.has(b) || allowNode(a, "stack") || allowNode(b, "stack")) continue;
      add("stack", b, `"${words(a)}" and "${words(b)}" look alike, one under the other ${Math.round(Math.max(gap, 0))} px apart with nothing between: they read as one button twice.`, label(a) + "|" + words(a) + "|" + words(b));
    }
  }

  // menu
  const lists = [...document.querySelectorAll("select, [role=listbox], [role=menu]")];
  for (const l of lists) {
    if (!(l.tagName === "SELECT" ? !l.closest("[hidden], [aria-hidden=true], [inert]") && cs(l).display !== "none" : visible(l))) continue;
    if (allowNode(l, "menu")) continue;
    const n = l.tagName === "SELECT" ? l.querySelectorAll("option").length : l.querySelectorAll("[role=option], [role=menuitem], [role=menuitemradio], [role=menuitemcheckbox]").length;
    if (n <= 12) continue;
    add("menu", l, `${label(l)} offers ${n} choices in a menu; a time or a list built from data turns on a wheel.`);
  }
  // stripe
  const SIDES = ["Top", "Right", "Bottom", "Left"];
  for (const e of document.querySelectorAll("body *")) {
    if (!visible(e) || allowNode(e, "stripe")) continue;
    const s = cs(e), r = e.getBoundingClientRect();
    // A box: its own ground. A heading's underline or a tab's selected edge has none.
    if (r.width < 24 || r.height < 16 || !(alpha(s.backgroundColor) > 0.05 || s.backgroundImage !== "none")) continue;
    const w = SIDES.map((x) => (s["border" + x + "Style"] === "none" || alpha(s["border" + x + "Color"]) < 0.05 ? 0 : parseFloat(s["border" + x + "Width"])));
    const thick = w.map((x, i) => (x >= 2 && w.every((y, j) => j === i || y < 1) ? i : -1)).filter((i) => i >= 0);
    let side = thick.length === 1 ? SIDES[thick[0]].toLowerCase() : null, px = side ? w[thick[0]] : 0;
    if (!side && s.boxShadow !== "none") {
      for (const sh of s.boxShadow.split(/,(?![^(]*\))/)) {
        if (!/inset/.test(sh) || alpha(sh) < 0.05) continue;
        const n = (sh.replace(/rgba?\([^)]*\)/, "").match(/-?\d+(\.\d+)?px/g) || []).map(parseFloat);
        const [x = 0, y = 0, blur = 0, spread = 0] = n;
        if (blur === 0 && spread === 0 && (Math.abs(x) >= 2) !== (Math.abs(y) >= 2)) {
          side = Math.abs(x) >= 2 ? (x > 0 ? "left" : "right") : (y > 0 ? "top" : "bottom");
          px = Math.abs(x) >= 2 ? Math.abs(x) : Math.abs(y);
          break;
        }
      }
    }
    if (!side) continue;
    add("stripe", e, `${label(e)} "${words(e)}" draws a ${px} px stripe down its ${side} side, an accent no other box wears.`);
  }
  // load
  const wordsIn = (table, e) => {
    const l = ((e.closest("[lang]") || {}).lang || "").toLowerCase().split(/[-_]/)[0];
    return table[l] || Object.values(table).flat();
  };
  for (const e of document.querySelectorAll("button, [role=button], a[href], input[type=button], input[type=submit]")) {
    if (!visible(e) || allowNode(e, "load")) continue;
    const said = (e.tagName === "INPUT" ? e.value : words(e)).replace(/[.!…]+$/, "").trim().toLocaleLowerCase();
    if (!wordsIn(cfg.load, e).some((w) => said === w || said.startsWith(w + " "))) continue;
    if (wordsIn(cfg.retry, e).some((w) => said.includes(w))) continue;
    add("load", e, `the button "${said}" asks the person to fetch what the screen is for: the app loads it by itself.`);
  }
  // step
  for (const e of document.querySelectorAll("body *")) {
    if (e.children.length || !/\d/.test(e.textContent)) continue;
    const said = words(e).replace(/\u00a0/g, " ").toLocaleLowerCase();
    const step = wordsIn(cfg.step, e).map((w) => said.match(new RegExp(`^${w}$`))).find(Boolean);
    if (!step || +step[1] < 2 || !visible(e) || allowNode(e, "step")) continue;
    const screen = e.closest("[data-frame]") || document.body;
    const named = [...screen.querySelectorAll("button, [role=button], a[href]")].filter(visible)
      .map((b) => (b.getAttribute("aria-label") || words(b)).replace(/\u00a0/g, " ").trim().toLocaleLowerCase());
    if (named.some((n) => wordsIn(cfg.back, e).some((w) => n === w || n.startsWith(w + " ")))) continue;
    add("step", e, `"${words(e)}" has no way back: no button or link whose name says so.`);
  }
  // island
  for (const e of document.querySelectorAll("[data-island=expanded]")) {
    const r = e.getBoundingClientRect(), mid = r.left + r.width / 2;
    if (r.height > 160.5) add("island", e, `the island held open is ${Math.round(r.height)} pt tall; iOS gives it 160 and cuts the rest.`);
    const under = (b) => b.width > 0.5 && b.bottom > r.top && b.top < r.top + 36 && b.right > mid - 61.5 && b.left < mid + 61.5;
    const walk = document.createTreeWalker(e, NodeFilter.SHOW_TEXT), range = document.createRange();
    while (walk.nextNode()) {
      if (!walk.currentNode.data.trim() || !visible(walk.currentNode.parentElement)) continue;
      range.selectNodeContents(walk.currentNode);
      if ([...range.getClientRects()].some(under)) add("island", walk.currentNode.parentElement, `"${words(walk.currentNode.parentElement)}" stands under the camera.`);
    }
    for (const b of e.querySelectorAll("button, [role=button], a[href]")) if (visible(b) && under(b.getBoundingClientRect())) add("island", b, `"${words(b)}" stands under the camera.`);
    // The clip: 12 pt inside the island, corners of its radius less 12; half a point of slack.
    const inset = 12, R = Math.max(0, Math.min(parseFloat(cs(e).borderTopLeftRadius) || 0, r.height / 2, r.width / 2) - inset);
    const L = r.left + inset, T = r.top + inset, Rt = r.right - inset, B = r.bottom - inset;
    const inside = ([x, y]) => {
      if (x < L - 0.5 || x > Rt + 0.5 || y < T - 0.5 || y > B + 0.5) return false;
      const cx = x < L + R ? L + R : x > Rt - R ? Rt - R : x, cy = y < T + R ? T + R : y > B - R ? B - R : y;
      return Math.hypot(x - cx, y - cy) <= R + 0.5;
    };
    const clipped = (b) => b.width > 0.5 && b.height > 0.5 && ![[b.left, b.top], [b.right, b.top], [b.left, b.bottom], [b.right, b.bottom]].every(inside);
    const cut = new Set();
    const clip = (node, b) => {
      if (cut.has(node) || allowNode(node, "island")) return;
      cut.add(node);
      add("island", node, `"${words(node) || node.getAttribute("aria-label") || node.tagName.toLowerCase()}" reaches past the shape iOS clips the island to (12 pt inside it, corners of ${Math.round(R)}): its corner at ${Math.round(b.left - r.left)}, ${Math.round(b.top - r.top)} pt is cut.`);
    };
    const walk2 = document.createTreeWalker(e, NodeFilter.SHOW_TEXT);
    while (walk2.nextNode()) {
      const n = walk2.currentNode;
      if (!n.data.trim() || !visible(n.parentElement)) continue;
      range.selectNodeContents(n);
      const b = [...range.getClientRects()].find(clipped);
      if (b) clip(n.parentElement, b);
    }
    for (const b of e.querySelectorAll("img, svg, canvas, button, [role=button], [role=img], a[href]")) {
      if (!visible(b) || b.closest("[aria-hidden=true]")) continue;
      const box = b.getBoundingClientRect();
      if (clipped(box)) clip(b, box);
    }
  }
  return out;
}

export async function controlAudit(s, cfg) {
  const r = await s("Runtime.evaluate", { expression: `(${page.toString()})(${JSON.stringify(cfg)})`, returnByValue: true });
  if (r.exceptionDetails) throw new Error(`the control checks failed in the page: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
  return r.result.value;
}
