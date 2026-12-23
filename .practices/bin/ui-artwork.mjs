// A reserved box is not evidence that an image painted. Compare the
// delivered picture with the same pixels without that layer. Disjoint
// marks share one capture; a badge and its parent never do.
import { decodePng } from "./ui-pixels.mjs";

export const illustrationReview = [
  "Review a proposal in its place, with fresh eyes",
  'Compare the words alone with a small product-specific drawing. Record clarity and identity separately. Keep the action clear without the picture. If text alone works better, mark the state data-allow="illustration: <why in three words or more>".',
];

// Sent to Chrome by both gates. Look for an actual state, not the word
// "error" in a manual or a toolbar button labelled "Get started".
export function illustrationOpportunities() {
  const states = [
    ["empty state", /^(?:no (?:.+? yet|results(?: found)?|matches|.+? found)|nothing (?:here|to show|found)|(?:your |this )?.{1,32} is empty)\b/i,
      "Show what belongs here and how to add the first item."],
    ["onboarding", /^(?:welcome to |get started\b|let[’']s get started\b|create your first )/i,
      "Preview the result of the first step, not a generic welcome graphic."],
    ["handoff", /^(?:waiting for |awaiting |check your (?:email|phone|inbox)|approve .+ on |ready to collect)/i,
      "Show who acts next and where. Keep the destination in the words."],
    ["error", /^(?:could(?: not|n[’']t) |unable to |failed to |something went wrong|connection (?:lost|failed)|paper jam|error[:!])/i,
      "Show the broken step and the way back. Keep the recovery action visible."],
    ["confirmation", /^(?:you[’']re all set|(?:message|request|invitation|payment|order|file|changes|project|account|tunnel) (?:sent|received|confirmed|saved|created|added|submitted|complete)|are you sure you want to )\b/i,
      "Show what changes. Distinguish a pending decision from a completed action."],
  ];
  const visible = e => !e.closest('[hidden],[inert],[aria-hidden=true]') &&
    e.checkVisibility({ opacityProperty: true, visibilityProperty: true }) && e.getClientRects().length;
  const regions = 'section,article,main,dialog,[role=dialog],[role=alert],[role=status],[data-mock],[data-frame],.empty,.empty-state,.onboarding,.confirmation,.error,.handoff';
  const headings = 'h1,h2,h3,h4,h5,h6,[role=heading]';
  const found = [];
  const seen = new Set();
  for (const e of document.querySelectorAll(`${headings},${regions}`)) {
    if (!visible(e) || e.closest('nav,button,[role=toolbar],[role=button]')) continue;
    if (!e.matches(headings) && e.querySelector(`${headings},${regions}`)) continue;
    const text = e.innerText?.trim().split("\n")[0].trim();
    if (!text || text.length > 120) continue;
    const state = states.find(([, pattern]) => pattern.test(text));
    if (!state) continue;
    const region = e.closest(regions) || e.parentElement;
    if (seen.has(region)) continue;
    for (let a = e; a; a = a.parentElement) {
      if (a.dataset.allow?.split(";").some(part => /^\s*illustration:\s*\S+\s+\S+\s+\S+/.test(part))) {
        seen.add(region);
        break;
      }
    }
    if (seen.has(region)) continue;
    const hasArt = [region,...region.querySelectorAll("img,svg,canvas,[data-art],[role=img],figure,[style]")].some(art => {
      if (art.closest('button,[role=button]') || art.closest('[hidden],[inert]') ||
          !art.checkVisibility({opacityProperty:true,visibilityProperty:true})) return false;
      const box = art.getBoundingClientRect();
      if (Math.min(box.width, box.height) < 40) return false;
      const css = getComputedStyle(art);
      return art.matches("img,svg,canvas,[data-art],[role=img]") || /url\(/.test(css.backgroundImage + css.maskImage);
    });
    if (hasArt) continue;
    seen.add(region);
    const message = `${state[0]} "${text}": ${state[2]}`;
    found.push({rule:"illustration",text:message,key:message,where:"",y:Math.round(e.getBoundingClientRect().top + scrollY)});
  }
  return found;
}

export async function reviewIllustrations(send) {
  const r = await send("Runtime.evaluate", {expression:`(${illustrationOpportunities.toString()})()`,returnByValue:true});
  if (r.exceptionDetails) throw Error(`Illustration review: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
  return r.result.value;
}

async function layers(required) {
  const groups = [];
  const candidates = [];
  const wanted = new Map(required.map((sel) => [document.querySelector(sel), sel]));
  const screen = "[data-frame], [data-mock], .phone, .device";
  for (const el of document.querySelectorAll("body *")) {
    if (required.length ? !wanted.has(el) : !el.hasAttribute("data-art") && !el.closest(screen)) continue;
    if (el.closest("defs, symbol, [hidden], [inert]")) continue;
    const style = getComputedStyle(el);
    if (!wanted.has(el) && !el.matches("[data-art],img,svg[role=img],svg[viewBox]") && style.maskImage === "none") continue;
    if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
    const r = el.getBoundingClientRect();
    if (!wanted.has(el) && el.matches("svg:not([role=img]):not([data-art])") && Math.min(r.width, r.height) < 20) continue;
    const x = Math.floor(r.left),
      y = Math.floor(r.top);
    const right = Math.ceil(r.right),
      bottom = Math.ceil(r.bottom);
    if (x < 0 || y < 0 || right > innerWidth || bottom > innerHeight || right - x < 2 || bottom - y < 2) continue;
    let clipped = false, masked = false;
    for (let parent = el.parentElement; parent; parent = parent.parentElement) {
      const box = parent.getBoundingClientRect(),
        css = getComputedStyle(parent);
      masked ||= css.clipPath !== "none";
      if (
        (css.overflowY !== "visible" && (r.top < box.top || r.bottom > box.bottom)) ||
        (css.overflowX !== "visible" && (r.left < box.left || r.right > box.right))
      ) {
        clipped = true;
        break;
      }
    }
    if (clipped) continue;
    candidates.push({el, x, y, right, bottom, masked});
  }
  // A comparison slider lays two complete screens on top of each
  // other. Only count the part inside the ancestor's clip path.
  const masked = candidates.filter(c => c.masked);
  const outside = new Set();
  if (masked.length) await new Promise(resolve => {
    const observer = new IntersectionObserver(entries => {
      for (const entry of entries) if (!entry.intersectionRatio) outside.add(entry.target);
      observer.disconnect();
      resolve();
    });
    for (const {el} of masked) observer.observe(el);
  });
  const copies = new Map();
  for (const {el,x,y,right,bottom,masked} of candidates) {
    if (outside.has(el)) continue;
    const name =
      wanted.get(el) || el.dataset.art || el.id || el.getAttribute("aria-label") || el.getAttribute("alt") || el.localName;
    // The visible half of the overlay can also cover the original.
    // Remove matching copies together, so a blank pair still fails.
    const key = JSON.stringify([name,x,y,right,bottom]);
    const prior = copies.get(key);
    if (prior && (masked || prior.masked) && !required.length && name !== el.localName) {
      el.setAttribute("data-check-ui-layer", prior.group);
      continue;
    }
    let group = groups.findIndex((g) => g.every((o) => o.right <= x || right <= o.x || o.bottom <= y || bottom <= o.y));
    if (group < 0) group = groups.push([]) - 1;
    copies.set(key, {masked,group});
    groups[group].push({ x, y, right, bottom, name });
    el.setAttribute("data-check-ui-layer", group);
  }
  return groups;
}

export async function artworkAudit(s, required = []) {
  const evaluate = async (expression) => {
    const reply = await s("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    if (reply.exceptionDetails)
      throw Error(`Artwork audit: ${reply.exceptionDetails.exception?.description || reply.exceptionDetails.text}`);
    return reply.result.value;
  };
  const groups = await evaluate(`(${layers.toString()})(${JSON.stringify(required)})`);
  const findings = required
    .filter((sel) => !groups.flat().some((g) => g.name === sel))
    .map((sel) => ({
      rule: "walk",
      text: `Cannot check paint: ${sel} is missing, clipped or outside the viewport.`,
      key: sel,
      where: "",
      y: 0,
    }));
  if (!groups.length) return findings;
  const capture = async () => decodePng(Buffer.from((await s("Page.captureScreenshot", { format: "png" })).data, "base64"));
  try {
    const original = await capture();
    for (const [index, group] of groups.entries()) {
      await evaluate(`(() => {
        const style = document.createElement('style');
        style.id = '__check_ui_layer';
        style.textContent = '[data-check-ui-layer="${index}"]{transition:none!important;opacity:0!important}';
        document.head.append(style);
      })()`);
      const bare = await capture();
      await evaluate(`document.getElementById('__check_ui_layer').remove()`);
      for (const { x, y, right, bottom, name } of group) {
        let changed = false;
        for (let j = y; !changed && j < bottom; j++)
          for (let i = x; i < right; i++) {
            const pos = j * original.w + i;
            if ([0, 1, 2].some((k) => Math.abs(original.px[pos * original.bpp + k] - bare.px[pos * bare.bpp + k]) > 4)) {
              changed = true;
              break;
            }
          }
        if (!changed)
          findings.push({
            rule: "artwork",
            text: `${required.length ? "No paint detected: covered or invisible " : ""}${name} paints no distinct pixels in its ${
              right - x
            } × ${bottom - y} box.`,
            key: `${name}|${x}|${y}`,
            where: "",
            y,
          });
      }
    }
  } finally {
    await evaluate(`document.getElementById('__check_ui_layer')?.remove();
      document.querySelectorAll('[data-check-ui-layer]').forEach(e => e.removeAttribute('data-check-ui-layer'))`);
  }
  return findings;
}
