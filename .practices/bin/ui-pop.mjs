// check-ui's pop check (ui/behaviour.md, "A change you can see moves"): ui-audit.mjs calls popAudit
// once per board, plus a short disclosure pass if the wide layout reveals more folds.
// With motion allowed, it presses each control the board has (up to PRESSES), loading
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

import { hoverAudit, openedAudit } from "./ui-walk.mjs";
import { decodePng } from "./ui-pixels.mjs";
const PRESSES = 16;

// --- What runs in the page. i = -1: how many controls it will press; else press the i-th and judge.
async function page(cfg, i) {
  const cs = (e) => getComputedStyle(e);
  const allowed = (e, rule="pop") => {
    for (let a = e; a && a.nodeType === 1; a = a.parentElement) {
      const v = a.getAttribute("data-allow");
      if (v && v.split(";").some((p) => p.split(":")[0].trim() === rule)) return true;
    }
    return false;
  };
  const visible = (e) => {
    if (!e || e.closest("template, symbol, defs, [hidden], noscript, head")) return false;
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
  const local = e => visible(e) && !e.closest("[inert],[aria-disabled=true]") && !leaves(e) && !e.matches(":disabled");
  const eligible = [...document.querySelectorAll(cfg.targets)].filter(e=>local(e) && !e.closest(SELECTS) && !allowed(e));
  // A long sidebar can otherwise consume every press before a fold in
  // the main pane. Reserve up to four slots for later disclosures.
  const disclosure = e => e.matches("summary,[aria-expanded]:not([aria-haspopup])");
  const later = eligible.slice(cfg.presses).filter(disclosure).slice(0, 4);
  const controls = cfg.pointerOnly || cfg.menusOnly ? [] :
    cfg.foldsOnly ? eligible.filter(disclosure).slice(-4) :
    eligible.slice(0, cfg.presses - later.length).concat(later);
  // A product picker must not lose its open-state audit merely because
  // a long sidebar used the ordinary press budget.
  for (const e of eligible) {
    if (e.matches('[aria-haspopup]:not([aria-haspopup=false])') && !controls.includes(e)) controls.push(e);
  }
  // Selections are instantaneous by design. Check their destinations
  // separately without judging that switch as a missing animation.
  const links = [...document.querySelectorAll('[role=tab][aria-controls][aria-selected=false],[aria-current]')]
    .filter(e=>local(e) && !allowed(e,"linked") && (e.matches("[role=tab]") ||
      e.parentElement.querySelector(":scope > [aria-expanded]:not([aria-haspopup])"))).slice(0,4);
  const selection = i >= controls.length;
  if (!cfg.pointerOnly && !cfg.foldsOnly && !cfg.menusOnly) controls.push(...links);
  if (i < 0) return { count: controls.length, omitted: eligible.filter(e=>!controls.includes(e)).length };
  const pressed = controls[i];
  if (!pressed) return { findings: [], changed: false };

  const label = (e) => {
    const c = typeof e.className === "string" && e.className.trim() ? "." + e.className.trim().split(/\s+/).join(".") : "";
    return e.tagName.toLowerCase() + (e.id ? "#" + e.id : "") + c;
  };
  // An inert demo behind an overlay isn't the screen being tried.
  // A live panel just made inert during a fold is still on screen.
  const dormant = new Set(document.querySelectorAll("[inert]"));
  const said = (e) => (e.innerText || e.textContent || "").replace(/\s+/g, " ").trim().slice(0, 40);
  const trigger = label(pressed)+"|"+said(pressed);
  if (cfg.replay) {
    if (cfg.replay !== trigger) return false;
    pressed.click();
    return true;
  }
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
      out.set(e, { shown: visible(e) && !dormant.has(e.closest("[inert]")) && o > 0.05, w: r.width, h: r.height, o, bg: rgba(s.backgroundColor), y: Math.round(r.top + scrollY), off, same,
        crop: r.left>=0 && r.top>=0 && r.right<=innerWidth && r.bottom<=innerHeight ?
          [Math.floor(r.left),Math.floor(r.top),Math.ceil(r.right),Math.ceil(r.bottom)] : null });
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
  const peerAttr = pressed.hasAttribute("aria-expanded") ? "aria-current" : pressed.hasAttribute("aria-current") ? "aria-expanded" : null;
  const peer = peerAttr && pressed.parentElement.querySelector(`:scope > [${peerAttr}]:not([aria-haspopup])`);
  const previous = peer?.getAttribute(peerAttr);
  const targetId = pressed.getAttribute("aria-controls");
  const inspectOpen = pressed.matches("[aria-haspopup],[aria-expanded],summary");
  const onScreen = e => {
    let {top,bottom,left,right}=e.getBoundingClientRect();
    for (let a=e.parentElement;a;a=a.parentElement) {
      const box=a.getBoundingClientRect();
      if (cs(a).overflowY!=="visible") {top=Math.max(top,box.top);bottom=Math.min(bottom,box.bottom);}
      if (cs(a).overflowX!=="visible") {left=Math.max(left,box.left);right=Math.min(right,box.right);}
    }
    return Math.min(innerHeight,bottom)>Math.max(0,top) && Math.min(innerWidth,right)>Math.max(0,left);
  };
  const startedVisible = onScreen(pressed);
  pressed.click();
  await frames();
  const early = snap(), moving = running().map((a) => a.effect.target);
  // A height animation cannot explain a background that disappears in
  // its finish callback. Watch for an actual colour tween, including one
  // started by the callback itself.
  const tones = new Set();
  const track = () => {
    for (const a of running()) {
      if (a.effect.getKeyframes().some(k => k.backgroundColor != null || k.background != null))
        tones.add(a.effect.target);
    }
  };
  const transition = e => { if (e.propertyName === "background-color") tones.add(e.target); };
  document.addEventListener("transitionrun", transition, true);
  track();
  // A fold can finish with the labels still but a checkbox one pixel
  // away. Compare fully revealed controls in the fold's own coordinates.
  const folds = new Map();
  for (const a of running()) {
    if (a.effect.getKeyframes().some(k => ["height", "maxHeight", "blockSize", "gridTemplateRows"].some(p => p in k)))
      folds.set(a.effect.target, a);
  }
  const watched = new Map();
  for (const row of folds.keys()) {
    for (const e of row.querySelectorAll(`${cfg.targets},[role=checkbox],[role=switch],[role=spinbutton]`)) {
      if (allowed(e) || pressed.contains(e)) continue;
      let owner = e.parentElement;
      while (owner && !folds.has(owner)) owner = owner.parentElement;
      if (owner === row) watched.set(e, { row, samples: [] });
    }
  }
  const relative = (e, row) => {
    if (!row.contains(e) || !visible(e) || !e.checkVisibility({opacityProperty:true,visibilityProperty:true})) return null;
    const r = e.getBoundingClientRect(), box = row.getBoundingClientRect();
    if (r.top < box.top || r.bottom > box.bottom || r.left < box.left || r.right > box.right) return null;
    return [r.left - box.left, r.top - box.top, r.width, r.height];
  };
  // A finish handler can cancel a forwards-filled animation immediately.
  // Its playState will then be idle even though the fold completed.
  const completed = new Set();
  for (const [row, animation] of folds) {
    animation.addEventListener("finish", () => {
      completed.add(row);
      requestAnimationFrame(() => {
        for (const [e, watch] of watched)
          if (watch.row === row) watch.released = relative(e, row);
      });
    }, { once: true });
  }
  let frame;
  const sample = () => {
    let active = false;
    for (const [e, {row, samples}] of watched) {
      if (folds.get(row).playState !== "running") continue;
      active = true;
      samples.push(relative(e, row));
      if (samples.length > 3) samples.shift();
    }
    if (active) frame = requestAnimationFrame(sample);
  };
  sample();
  await settled();
  if (frame) cancelAnimationFrame(frame);
  document.removeEventListener("transitionrun", transition, true);
  const after = snap();
  const changed = [...after].some(([e, b]) => !before.has(e) || differs(before.get(e), b)) || [...before.keys()].some((e) => !after.has(e));
  if (location.href !== address) return { findings: [], changed: true };

  const animated = (e) => moving.some((t) => t === e || t.contains(e));
  const findings = [], reported = [];
  if (!allowed(pressed,"linked")) {
    const problem = text => findings.push({rule:"linked",where:"",y:before.get(pressed)?.y || 0,
      key:label(pressed)+"|"+text,text:`${label(pressed)} "${words}" ${text}`});
    if (peer && peer !== pressed && peer.isConnected && previous !== peer.getAttribute(peerAttr))
      problem(peerAttr === "aria-current" ? "also changes the current page. Separate the disclosure handler." :
        "also changes the fold. Preserve expanded groups during navigation.");
    const tab = pressed.matches("[role=tab]");
    if (tab && pressed.isConnected && !pressed.matches('[aria-selected=true]'))
      problem("lost the requested selection. Apply the choice on press.");
    if (targetId && !/\s/.test(targetId) && (tab || pressed.matches('[aria-expanded=true]'))) {
      const target = document.getElementById(targetId);
      if (!target || !visible(target) || !target.checkVisibility({opacityProperty:true}))
        problem(`leaves #${targetId} hidden. Reveal the matching panel.`);
      else if (startedVisible && !onScreen(target))
        problem(`opens #${targetId} outside the visible area. Reveal the response beside its trigger.`);
    }
  }
  if (selection) return {findings,changed:true};
  const distance = (a, b) => Math.max(...a.map((v, k) => Math.abs(v - b[k])));
  for (const [e, {row, samples, released}] of watched) {
    const end = relative(e, row);
    if (!completed.has(row) || !released || !end || distance(released, end) > 0.1 ||
        samples.length < 3 || samples.some(s => !s)) continue;
    const last = samples[2];
    if (samples.some(s => distance(s, last) > 0.1)) continue;
    const jump = distance(last, end);
    if (jump > 0.5) findings.push({ rule: "pop", where: "", y: Math.round(e.getBoundingClientRect().top + scrollY),
      key: `${label(e)}|settle|${words}`,
      text: `${label(e)} shifts or resizes by ${+jump.toFixed(2)} px inside ${label(row)} during cleanup after "${words}". Keep its inset and size identical when removing the fold styles.` });
  }
  const add = (e, y, what, kind) => {
    reported.push(e);
    findings.push({ rule: "pop", text: `${label(e)} "${said(e)}" ${what} when "${words}" was pressed, and nothing animated it.`, where: "", y,
      key: label(e) + "|" + said(e) + "|" + kind + "|" + words });
  };
  const inside = (e) => reported.some((r) => r !== e && r.contains(e));
  for (const e of new Set(moving)) {
    const first = before.get(e), mid = early.get(e), end = after.get(e);
    if (!first?.shown || !mid?.shown || !end?.shown || tones.has(e) || allowed(e) || pressed.contains(e)) continue;
    if (first.bg.every((v, k) => v === mid.bg[k]) && Math.abs(mid.bg[3] - end.bg[3]) > 0.3)
      findings.push({ rule: "pop", text: `${label(e)} changes its fill abruptly during cleanup after "${words}". Fade the background when the fold starts.`,
        where: "", y: end.y, key: label(e) + "|cleanup|" + words });
  }
  const gone = { shown: false };
  // A part rebuilt just as it was (a board's Reset) changed nothing you can see.
  const shownSame = (m) => new Set([...m.values()].filter((l) => l.shown).map((l) => l.same));
  const wasThere = shownSame(before), isThere = shownSame(early);
  // What came and went, the outermost of each.
  for (const [e, b] of before) {
    const now = early.get(e) || gone;
    if (b.shown && !now.shown && !isThere.has(b.same) && !inside(e) && !allowed(e)) {
      add(e, b.y, "vanished in one frame", "vanished");
      if (inspectOpen && b.crop && !e.isConnected) findings.at(-1).crop=b.crop;
    }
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
  const open = inspectOpen && (pressed.ariaExpanded === "true" || pressed.matches("details[open] > summary") ||
    (pressed.hasAttribute("aria-haspopup") && changed));
  return { findings, open, trigger, changed: changed || watched.size > 0 || !!peer || !!targetId || open };
}

function samePixels(a,b,[left,top,right,bottom]) {
  if(a.w!==b.w || a.h!==b.h || a.w<right || a.h<bottom) return false;
  for(let y=top;y<bottom;y++)for(let x=left;x<right;x++){
    const i=y*a.w+x;
    for(let k=0;k<3;k++)if(Math.abs(a.px[i*a.bpp+k]-b.px[i*b.bpp+k])>8)return false;
  }
  return true;
}

// The board is loaded with motion allowed by load(); again before a press that follows a change.
export async function popAudit(s, cfg, load, audit, result) {
  const ev = async (i,replay) => {
    const expression = `(${page.toString()})(${JSON.stringify({ ...cfg, presses: PRESSES,replay })}, ${i})`;
    const r = await s("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    if (r.exceptionDetails) throw new Error(`the pop check failed in the page: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
    return r.result.value;
  };
  // load freezes the timeline for still measurements. Presses must run
  // through finish callbacks, including removal of the outgoing fill.
  const play = async () => {
    await load();
    // Start from the resting page, not halfway through its entrance.
    await s("Runtime.evaluate", { expression: `for (const a of document.getAnimations()) {
      if (a.playState === "running" && Number.isFinite(a.effect?.getComputedTiming().endTime) && a.playbackRate) a.finish();
    }` });
    await s("Animation.setPlaybackRate", { playbackRate: 1 });
  };
  await play();
  const { count, omitted } = await ev(-1);
  const { findings, tried, samples=0 } = cfg.menusOnly ? {findings:[],tried:false} : await hoverAudit(s, audit);
  result.pressSample = {count, omitted, samples};
  let dirty = tried;
  for (let i = 0; i < count; i++) {
    if (dirty) await play();
    const r = await ev(i);
    if (r.open) findings.push(...await openedAudit(s,audit));
    dirty = r.changed;
    // Rebuilding a panel with new tags need not erase any pixels.
    // Replay only suspect disclosures, frozen at their first frame.
    if (r.findings.some(f=>f.crop)) {
      await play();
      dirty=true;
      const capture=async()=>decodePng(Buffer.from((await s("Page.captureScreenshot",{format:"png"})).data,"base64"));
      await s("Animation.setPlaybackRate",{playbackRate:0});
      try {
        const before=await capture();
        if(await ev(i,r.trigger)===true){
          const first=await capture();
          r.findings=r.findings.filter(f=>!f.crop || !samePixels(before,first,f.crop));
        }
      } finally {
        await s("Animation.setPlaybackRate",{playbackRate:1});
      }
    }
    findings.push(...r.findings);
  }
  return findings;
}
