// check-ui's family check (ui/visual-craft.md, "A drawn icon set, grown from
// the idea"): ui-audit.mjs calls familyAudit once per board. No packages.
//
// - An icon font's glyph: a private-use character, in an element's own text
//   or its ::before or ::after, or text set in a known icon font (Material
//   Icons' ligatures).
// - A stock set's drawing: an <svg>, <img> or <use> that names its set
//   (class="lucide lucide-plus", bootstrap-icons.svg#trash, data-feather).
// - A board that declares its family, data-family="NAME" on the sprite, a
//   <symbol> or an <svg>: every glyph (64 px or less, no mark) is from it.
// A stock set that names itself nowhere looks like a drawn one: review.
//
// Why: on 2026-11-29 a tool's screens were drawn with its icon font, two
// stock sets mixed. check-ui's icon rule passed, since each button had an
// icon; the owner called them ugly, and asked for drawn ones.

// --- What runs in the page: the findings for one render.
function page() {
  const out = [], cs = (e, pseudo) => getComputedStyle(e, pseudo);
  const allowed = (e) => {
    for (let a = e; a && a.nodeType === 1; a = a.parentElement) {
      const v = a.getAttribute("data-allow");
      if (v && v.split(";").some((p) => p.split(":")[0].trim() === "family")) return true;
    }
    return false;
  };
  const visible = (e) => {
    if (e.closest("template, symbol, defs, clipPath, mask, pattern, marker, [hidden], noscript, head, style, script, [inert]")) return false;
    const s = cs(e), r = e.getBoundingClientRect();
    return s.display !== "none" && s.visibility === "visible" && r.width > 0.5 && r.height > 0.5;
  };
  const words = (e) => (e.textContent || "").replace(/[-]|[\u{F0000}-\u{10FFFD}]/gu, "").replace(/\s+/g, " ").trim().slice(0, 40);
  const heads = [...document.querySelectorAll("h1, h2, h3")];
  const where = (e) => {
    let h = null;
    for (const x of heads) if (x.compareDocumentPosition(e) & Node.DOCUMENT_POSITION_FOLLOWING || x.contains(e)) h = x; else break;
    return h ? `under "${words(h)}"` : "";
  };
  const host = (e) => {
    const h = e.closest("button, a, [role=button], li, label, dt, dd, p, h1, h2, h3") || e.parentElement;
    const said = h && (h.getAttribute("aria-label") || words(h));
    return said ? ` in "${said}"` : "";
  };
  const add = (e, text) => out.push({ rule: "family", text, where: where(e), y: Math.round(e.getBoundingClientRect().top + scrollY), key: text });

  const PRIVATE = /[-]|[\u{F0000}-\u{FFFFD}]|[\u{100000}-\u{10FFFD}]/u;
  const FONT = /^(material (icons|symbols)|font ?awesome|icomoon|glyphicons|bootstrap-icons|remixicon|ionicons|phosphor|tabler-icons|lineicons|themify|boxicons|fontello|typicons|lucide)/i;
  const face = (s) => s.fontFamily.split(",")[0].trim().replace(/^["']|["']$/g, "");
  const content = (s) => (/^["']/.test(s.content) ? s.content.slice(1, -1) : "");
  for (const e of document.querySelectorAll("body *")) {
    if (e instanceof SVGElement || !visible(e) || allowed(e)) continue;
    const own = [...e.childNodes].filter((n) => n.nodeType === 3).map((n) => n.textContent).join("").trim();
    const drawn = [[own, cs(e)], ...["::before", "::after"].map((p) => [content(cs(e, p)), cs(e, p)])];
    const glyph = drawn.find(([t, s]) => t && (PRIVATE.test(t) || FONT.test(face(s))));
    if (glyph) add(e, `the glyph${host(e)} is a character of the font ${face(glyph[1])}, not a drawing of the family.`);
  }

  const SET = /(^|[\s/#"'])(lucide|tabler-icon|icon-tabler|feather|heroicons?|octicon|ionicons?|bootstrap-icons|bi bi|svg-inline--fa|fa-(solid|regular|brands)|remixicon|phosphor|material-symbols|mdi)([-\s/:.#"']|$)/i;
  const named = (e) => {
    const said = [e.getAttribute("class"), e.getAttribute("src"), e.getAttribute("href"), e.getAttribute("xlink:href"), e.getAttribute("data-icon")].filter(Boolean).find((v) => SET.test(v));
    return said || (e.hasAttribute("data-lucide") && "data-lucide") || (e.hasAttribute("data-feather") && "data-feather") || "";
  };
  const declared = !!document.querySelector("[data-family]");
  const source = (u) => document.getElementById((u.getAttribute("href") || u.getAttribute("xlink:href") || "").replace(/^#/, ""));
  for (const e of document.querySelectorAll("svg, img, iconify-icon")) {
    if (!visible(e) || allowed(e) || e.closest("[data-mark]") || e.parentElement.closest("svg")) continue;
    const r = e.getBoundingClientRect();
    if (r.width < 4 || r.width > 64 || r.height > 64) continue; // a glyph, not an illustration
    const uses = [...e.querySelectorAll("use")];
    const stock = [e, ...uses].map(named).find(Boolean);
    if (stock) { add(e, `the glyph${host(e)} is a stock set's ("${stock.trim().slice(0, 40)}").`); continue; }
    if (!declared || e.tagName.toLowerCase() !== "svg" || e.closest("[data-family]")) continue;
    if (uses.length && uses.every((u) => { const t = source(u); return t && t.closest("[data-family]"); })) continue;
    add(e, `the glyph${host(e)} isn't from the board's declared family.`);
  }
  return out;
}

export async function familyAudit(s) {
  const r = await s("Runtime.evaluate", { expression: `(${page.toString()})()`, returnByValue: true });
  if (r.exceptionDetails) throw new Error(`the family check failed in the page: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
  return r.result.value;
}
