// check-ui's pop check (ui/behaviour.md, "A change you can see moves"): ui-audit.mjs calls popAudit
// once per board. With motion allowed, it presses each control the board has (up to PRESSES), loading
// the board again before each press that follows a change, and compares how every element looked
// before the press, two frames after it, and once everything settled. An element that already looks
// as it will two frames in, with nothing animating it or anything around it, popped: it appeared,
// vanished, or changed its opacity, tone or size in one frame.
//
// A press that selects (a tab, a radio, an option, a switch, anything aria-selected, aria-pressed,
// aria-checked or aria-current), a field, and a link that leaves the page aren't pressed: a selection
// switches at once by its own rule. The pressed control's own look is left alone (a press answers in
// the same frame). A press that changes the address is a change of place: its rule is another one.
//
// Why: a GPUI app's owner found five changes in one day that swapped in a frame (11 Dec 2026), and
// reading code finds a style switched on a state but not a part that stops being drawn. A page shows
// both in its frames.

const PRESSES = 16;

// --- What runs in the page. i = -1: how many controls it will press; else press the i-th and judge.
async function page(cfg, i) {
  const cs = (e) => getComputedStyle(e);
  const allowed = (e) => {
    for (let a = e; a && a.nodeType === 1; a = a.parentElement) {
      const v = a.getAttribute("data-allow");
      if (v && v.split(";").some((p) => p.split(":")[0].trim() === "pop")) return true;
    }
    return false;
  };
  const visible = (e) => {
    if (!e || e.closest("template, symbol, defs, [hidden], noscript, head, [inert]")) return false;
    const s = cs(e), r = e.getBoundingClientRect();
    return s.display !== "none" && s.visibility === "visible" && r.width > 0.5 && r.height > 0.5;
  };
  const SELECTS = "[role=tab], [role=radio], [role=option], [role=checkbox], [role=switch], [role=menuitemradio], " +
    "[role=menuitemcheckbox], [aria-selected], [aria-pressed], [aria-checked], [aria-current], input, select, textarea, label";
  const leaves = (e) => {
    const a = e.closest("a[href]");
    if (a && (!a.getAttribute("href").startsWith("#") || a.target)) return true;
    const b = e.closest("button");
    return !!(b && b.form && (b.type || "submit") === "submit");
  };
  const controls = [...document.querySelectorAll(cfg.targets)]
    .filter((e) => visible(e) && !e.closest(SELECTS) && !leaves(e) && !e.matches(":disabled") && !allowed(e))
    .slice(0, cfg.presses);
  if (i < 0) return { count: controls.length };
  const pressed = controls[i];
  if (!pressed) return { findings: [], changed: false };

  const label = (e) => {
    const c = typeof e.className === "string" && e.className.trim() ? "." + e.className.trim().split(/\s+/).join(".") : "";
    return e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + c;
  };
  const said = (e) => (e.innerText || e.textContent || "").replace(/\s+/g, " ").trim().slice(0, 40);
  const rgba = (v) => (v.match(/[\d.]+/g) || [0, 0, 0, 0]).map(Number).concat([1]).slice(0, 4);
  // How every element looks: shown at all, its size, its opacity with everything around it, its tones.
  const snap = () => {
    const out = new Map(), opacity = new Map();
    for (const e of document.body.querySelectorAll("*")) {
      if (e instanceof SVGElement && e.tagName.toLowerCase() !== "svg") continue;
      const s = cs(e), r = e.getBoundingClientRect();
      const o = +s.opacity * (opacity.get(e.parentElement) ?? 1);
      opacity.set(e, o);
      const off = e.matches(":disabled") || e.getAttribute("aria-disabled") === "true";
      // What it looks like where it stands, to know a part rebuilt as it was from one that changed.
      const same = [e.tagName, (e.textContent || "").replace(/\s+/g, ""), Math.round(r.left), Math.round(r.top), Math.round(r.width), Math.round(r.height)].join("|");
      out.set(e, { shown: visible(e) && o > 0.05, w: r.width, h: r.height, o, bg: rgba(s.backgroundColor), y: Math.round(r.top + scrollY), off, same });
    }
    return out;
  };
  const differs = (a, b) => Math.abs(a.w - b.w) >= 4 || Math.abs(a.h - b.h) >= 4 || Math.abs(a.o - b.o) >= 0.1 ||
    a.bg.some((v, k) => Math.abs(v - b.bg[k]) >= (k === 3 ? 0.1 : 10));
  const frames = () => new Promise((done) => {
    const late = setTimeout(done, 100);
    requestAnimationFrame(() => requestAnimationFrame(() => { clearTimeout(late); done(); }));
  });
  const running = () => document.getAnimations().filter((a) => (a.playState === "running" || a.playState === "pending") &&
    a.effect && a.effect.target && a.effect.getComputedTiming().iterations !== Infinity);
  const settled = async () => {
    for (let waited = 0; waited < 1500 && running().length; waited += 50) await new Promise((r) => setTimeout(r, 50));
    await frames();
  };

  const before = snap(), address = location.href, words = said(pressed);
  pressed.click();
  await frames();
  const early = snap(), moving = running().map((a) => a.effect.target);
  await settled();
  const after = snap();
  const changed = [...after].some(([e, b]) => !before.has(e) || differs(before.get(e), b)) || [...before.keys()].some((e) => !after.has(e));
  if (location.href !== address) return { findings: [], changed: true };

  const animated = (e) => moving.some((t) => t === e || t.contains(e));
  const findings = [], reported = [];
  const add = (e, y, what, kind) => {
    reported.push(e);
    findings.push({ rule: "pop", text: `${label(e)} "${said(e)}" ${what} when "${words}" was pressed, and nothing animated it.`, where: "", y,
      key: label(e) + "|" + said(e) + "|" + kind + "|" + words });
  };
  const inside = (e) => reported.some((r) => r !== e && r.contains(e));
  const gone = { shown: false };
  // A part rebuilt just as it was (a board's Reset) changed nothing you can see.
  const shownSame = (m) => new Set([...m.values()].filter((l) => l.shown).map((l) => l.same));
  const wasThere = shownSame(before), isThere = shownSame(early);
  // What came and went, the outermost of each.
  for (const [e, b] of before) {
    const now = early.get(e) || gone;
    if (b.shown && !now.shown && !isThere.has(b.same) && !inside(e) && !allowed(e)) add(e, b.y, "vanished in one frame", "vanished");
  }
  for (const [e, a] of after) {
    const was = before.get(e) || gone, now = early.get(e) || gone;
    if (was.shown || !a.shown || !now.shown || wasThere.has(now.same)) continue;
    if (!differs(now, a) && !animated(e) && !inside(e) && !allowed(e)) add(e, a.y, "appeared in one frame", "appeared");
  }
  // What changed its look, unless it changed because of what came or went inside it.
  for (const [e, a] of after) {
    const was = before.get(e), now = early.get(e);
    if (!was || !now || !was.shown || !a.shown || pressed.contains(e) || e.contains(pressed)) continue;
    // A control turned on or off isn't motion.
    if (!differs(was, a) || differs(now, a) || animated(e) || allowed(e) || was.off !== a.off) continue;
    if (reported.some((r) => e.contains(r)) || inside(e)) continue;
    add(e, a.y, "changed its look in one frame", "changed");
  }
  return { findings, changed };
}

// The board is loaded with motion allowed by load(); again before a press that follows a change.
export async function popAudit(s, cfg, load) {
  const ev = async (i) => {
    const expression = `(${page.toString()})(${JSON.stringify({ ...cfg, presses: PRESSES })}, ${i})`;
    const r = await s("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    if (r.exceptionDetails) throw new Error(`the pop check failed in the page: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
    return r.result.value;
  };
  await load();
  const { count } = await ev(-1);
  const findings = [];
  let dirty = false;
  for (let i = 0; i < count; i++) {
    if (dirty) await load();
    const r = await ev(i);
    findings.push(...r.findings);
    dirty = r.changed;
  }
  return findings;
}
