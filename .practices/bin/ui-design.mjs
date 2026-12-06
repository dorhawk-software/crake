// check-ui's design-system checks, against the project's DESIGN.md (the
// file check-scale and check-design read): ui-each.mjs calls designAudit
// at every render, since a width decides what is large and what shows.
// No packages.
//
// - action (ui/visual-craft.md, "The action colour marks actions and
//   selection only"): text in the action colour (colors.primary and its
//   variants) outside a button, a link, a label or a selected item; an
//   element filled with it over an eighth of its screen; and a second
//   primary button (a target filled with it) in one screen.
// - palette (ui/visual-craft.md, "A palette of neutrals and the declared
//   accents"): a text, fill or border colour with a hue that no colour
//   token holds (a tint of a token passes); and pure white or black text,
//   or a pure white or black screen, that DESIGN.md holds no token for.
//   Pictures, SVG, an app's icon or a logo (role=img, class logo or
//   app-icon, or icon with a brand's class beside it) and anything inside
//   data-content are content.
// Both read the product's screens only: each data-frame, or, on a board
// that marks none, each outermost .phone or .device. The page around them
// (a proposal's labels and notes) isn't the product, and a board with no
// screen is left out of these two rules; every run counts those boards.
// - shape (ui/visual-craft.md, "One button shape, and one radius per
//   role"): a painted button that isn't rounded.button's shape (a pill
//   at 9999px), or, with none declared, isn't the board's most common
//   shape; and an element of a role DESIGN.md names under rounded:
//   (class or data-role card, chip, ...; control: fields; sheet:
//   dialogs) whose radius isn't the role's.
// Marked data-allow="action|palette|shape: <the reason>".
//
// Why: the owner's choice of 4 Dec 2026, from counting the do's and
// don'ts of 134 published brand DESIGN.md analyses.
import { readFileSync } from "node:fs";

// The boards whose action colour and palette weren't read: they mark no screen (ui-report.mjs prints the count).
export const screenless = new Set();

// --- What DESIGN.md declares, as design_md.py --boards wrote it (check-ui runs it): { action, tokens, roles },
// or null when it declares no colour and no radius. One reader for check-design, check-views and the boards.
export function readDesign(path) {
  if (!path) return null;
  try { return JSON.parse(readFileSync(path, "utf8")); } catch { return null; }
}

// --- What runs in the page: the findings for one render.
function page(cfg) {
  const out = [], cs = (e) => getComputedStyle(e);
  const allowed = (e, rule) => {
    for (let a = e; a && a.nodeType === 1; a = a.parentElement) {
      const v = a.getAttribute("data-allow");
      if (v && v.split(";").some((p) => p.split(":")[0].trim() === rule)) return true;
    }
    return false;
  };
  const label = (e) => e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + (typeof e.className === "string" && e.className.trim() ? "." + e.className.trim().split(/\s+/).join(".") : "");
  const words = (e) => (e.getAttribute("aria-label") || e.textContent || "").replace(/\s+/g, " ").trim().slice(0, 30);
  const add = (rule, e, text, key) => { if (!allowed(e, rule)) out.push({ rule, text, where: "", y: Math.round(e.getBoundingClientRect().top + scrollY), key: key || label(e) + "|" + words(e) }); };
  const shown = (e) => {
    if (e.closest("[inert], [aria-hidden=true], template, defs, [hidden]")) return false;
    const s = cs(e), r = e.getBoundingClientRect();
    return r.width > 0.5 && r.height > 0.5 && s.visibility === "visible" && s.display !== "none" && +s.opacity > 0;
  };
  const rgba = (c) => { const m = /rgba?\(([^)]+)\)/.exec(c || ""); if (!m) return null; const p = m[1].split(/[,\s/]+/).filter(Boolean).map(parseFloat); return [p[0], p[1], p[2], p.length > 3 ? p[3] : 1]; };
  const near = (a, b) => Math.abs(a[0] - b[0]) <= 2 && Math.abs(a[1] - b[1]) <= 2 && Math.abs(a[2] - b[2]) <= 2;
  const hex = (c) => "#" + c.slice(0, 3).map((v) => Math.round(v).toString(16).padStart(2, "0")).join("").toUpperCase();
  const hue = (c) => (Math.max(c[0], c[1], c[2]) - Math.min(c[0], c[1], c[2])) / 255 >= 0.12;
  const action = (c) => c && c[3] >= 0.5 && cfg.action.some((a) => near(a, c));
  const token = (c) => cfg.tokens.some((t) => near(t, c));
  const ownText = (e) => [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim());
  const selected = (e) => e.closest("[aria-selected=true], [aria-current]:not([aria-current=false]), [aria-pressed=true], [aria-checked=true]");
  const marked = [...document.querySelectorAll("[data-frame]")].filter(shown);
  const frames = marked.length ? marked : [...document.querySelectorAll(".phone, .device")].filter((e) => shown(e) && !e.parentElement.closest(".phone, .device"));
  const screenOf = (e) => frames.find((f) => f.contains(e));
  const all = [...document.body.querySelectorAll("*")].filter((e) => !(e instanceof SVGElement) && shown(e) && screenOf(e));
  const brandIcon = (e) => e.classList.contains("icon") && e.classList.length > 1;
  const content = (e) => {
    for (let a = e; a && a.nodeType === 1; a = a.parentElement) if (brandIcon(a)) return a;
    return e.closest("img, picture, video, canvas, svg, [data-content], [role=img], .logo, .app-icon");
  };
  const targets = (root) => [...root.querySelectorAll(cfg.targets)].filter((e) => shown(e) && !selected(e) && !e.disabled && e.getAttribute("aria-disabled") !== "true");

  if (cfg.action.length) {
    for (const e of all) {
      const c = rgba(cs(e).color);
      if (ownText(e) && action(c) && !e.closest(cfg.targets) && !e.closest("label") && !selected(e))
        add("action", e, `"${words(e)}" (${label(e)}) is set in the action colour ${hex(c)}, outside a button, a link or a selection: it reads as something to tap.`);
      const bg = rgba(cs(e).backgroundColor);
      if (!action(bg)) continue;
      const sr = screenOf(e).getBoundingClientRect();
      const r = e.getBoundingClientRect();
      if (r.width * r.height >= (sr.width * sr.height) / 8)
        add("action", e, `${label(e)} fills ${Math.round((r.width * r.height * 100) / (sr.width * sr.height))}% of its screen with the action colour ${hex(bg)}: a large fill of it makes the whole page read as one button.`);
    }
    for (const f of frames) {
      const primary = targets(f).filter((e) => action(rgba(cs(e).backgroundColor)));
      for (const e of primary.slice(1))
        add("action", e, `"${words(e)}" is a second primary button on the screen ${label(f)}, after "${words(primary[0])}": one primary action a screen.`);
    }
  }

  if (cfg.tokens.length) {
    const off = new Map();
    const pure = (c) => c && c[3] === 1 && ((c[0] === 0 && c[1] === 0 && c[2] === 0) || (c[0] === 255 && c[1] === 255 && c[2] === 255)) && !token(c);
    for (const e of all) {
      if (content(e)) continue;
      const s = cs(e), text = ownText(e);
      const paints = [["text", text ? rgba(s.color) : null], ["fill", rgba(s.backgroundColor)]];
      for (const side of ["Top", "Right", "Bottom", "Left"]) if (parseFloat(s[`border${side}Width`]) > 0 && s[`border${side}Style`] !== "none") paints.push(["border", rgba(s[`border${side}Color`])]);
      for (const [what, c] of paints) {
        if (!c || c[3] < 0.05 || !hue(c) || token(c)) continue;
        const k = hex(c);
        if (!off.has(k)) off.set(k, { e, what, n: 0 });
        off.get(k).n++;
      }
      if (text && pure(rgba(s.color))) add("palette", e, `"${words(e)}" is set in pure ${rgba(s.color)[0] ? "white" : "black"}, which DESIGN.md holds no token for.`, `pure-text|${label(e)}|${words(e)}`);
    }
    for (const [k, { e, what, n }] of off)
      add("palette", e, `${k} (the ${what} of ${label(e)}${n > 1 ? `, and ${n - 1} more` : ""}) has a hue no colour token in DESIGN.md holds.`, `off|${k}`);
    // A screen's ground: the deepest painted element that covers most of it (the screen inside a phone's bezel).
    const area = (e) => { const r = e.getBoundingClientRect(); return r.width * r.height; };
    for (const f of frames) {
      const g = [f, ...f.querySelectorAll("*")].filter((e) => shown(e) && (rgba(cs(e).backgroundColor) || [0, 0, 0, 0])[3] >= 0.5 && area(e) >= area(f) * 0.8).pop();
      const c = g && rgba(cs(g).backgroundColor);
      if (pure(c)) { add("palette", g, `the screen (${label(g)}) is pure ${c[0] ? "white" : "black"}, which DESIGN.md holds no token for.`, `pure-page|${label(g)}`); break; }
    }
  }

  // shape: each painted button's shape; each role's radius.
  const radius = (e) => {
    const s = cs(e), r = e.getBoundingClientRect();
    const corner = (v) => (v.endsWith("%") ? (parseFloat(v) / 100) * Math.min(r.width, r.height) : parseFloat(v)) || 0;
    const four = ["TopLeft", "TopRight", "BottomRight", "BottomLeft"].map((k) => corner(s[`border${k}Radius`]));
    return { four, r: Math.max(...four), pill: Math.min(...four) >= Math.min(r.width, r.height) / 2 - 0.5 };
  };
  const painted = (e) => { const s = cs(e); const b = rgba(s.backgroundColor); return (b && b[3] > 0.05) || s.backgroundImage !== "none" || (parseFloat(s.borderTopWidth) > 0 && s.borderTopStyle !== "none"); };
  const touches = (e) => [...(e.parentElement?.children || [])].some((o) => {
    if (o === e || !shown(o)) return false;
    const a = e.getBoundingClientRect(), b = o.getBoundingClientRect();
    return Math.max(a.left - b.right, b.left - a.right, a.top - b.bottom, b.top - a.bottom) < 1;
  });
  const shapeOf = (x) => (x.pill ? "a pill" : `a rectangle (${Math.round(x.r * 10) / 10} px corners)`);
  const buttons = [...document.body.querySelectorAll("button, [role=button], a[href], input[type=button], input[type=submit]")]
    .filter((e) => shown(e) && painted(e) && !e.closest("[role=tablist], [role=radiogroup], [role=toolbar]") && !touches(e))
    .map((e) => ({ e, ...radius(e) }))
    .filter((x) => x.pill || x.four.every((v) => Math.abs(v - x.four[0]) < 0.5));
  const want = cfg.roles.button;
  if (want !== undefined) {
    for (const x of buttons) {
      const ok = want >= 999 ? x.pill : Math.abs(x.r - want) <= 0.5;
      if (!ok) add("shape", x.e, `"${words(x.e)}" (${label(x.e)}) is ${shapeOf(x)}; DESIGN.md's rounded.button is ${want >= 999 ? "a pill" : want + " px"}.`);
    }
  } else {
    const pills = buttons.filter((x) => x.pill), rects = buttons.filter((x) => !x.pill);
    const odd = pills.length && rects.length ? (rects.length <= pills.length ? rects : pills) : [];
    for (const x of odd) add("shape", x.e, `"${words(x.e)}" (${label(x.e)}) is ${shapeOf(x)}, where the board's other buttons are ${x.pill ? "rectangles" : "pills"}; DESIGN.md records no rounded.button.`);
  }
  const builtin = { control: "input:not([type=checkbox]):not([type=radio]):not([type=range]):not([type=button]):not([type=submit]), select, textarea", sheet: "dialog, [role=dialog]" };
  for (const [role, r] of Object.entries(cfg.roles)) {
    if (role === "button") continue;
    const sel = [`.${CSS.escape(role)}`, `[data-role="${role}"]`, builtin[role]].filter(Boolean).join(", ");
    for (const e of document.body.querySelectorAll(sel)) {
      if (!shown(e) || !painted(e) || touches(e)) continue;
      const x = radius(e);
      const ok = r >= 999 ? x.pill : Math.abs(x.r - r) <= 0.5;
      if (!ok) add("shape", e, `${label(e)}, a ${role}, is ${shapeOf(x)}; DESIGN.md's rounded.${role} is ${r >= 999 ? "a pill" : r + " px"}.`, `role|${role}|${label(e)}|${words(e)}`);
    }
  }
  return { out, screens: frames.length, where: location.pathname };
}

export async function designAudit(s, design, targets) {
  if (!design) return [];
  const cfg = { ...design, targets };
  const r = await s("Runtime.evaluate", { expression: `(${page.toString()})(${JSON.stringify(cfg)})`, returnByValue: true });
  if (r.exceptionDetails) throw new Error(`the design-system checks failed in the page: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
  if (!r.result.value.screens) screenless.add(r.result.value.where);
  return r.result.value.out;
}
