// Compare the real crop with a reference at the same position. These
// declarations are explicit: only the designer knows that a line must
// be continuous or that a layered picture should have a single mask.
import { decodePng } from "./ui-pixels.mjs";

function probes() {
  const out = [];
  for (const e of document.querySelectorAll("[data-centred],[data-baseline],[data-mask-once],[data-cap-gap]")) {
    if (!e.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
    const r = e.getBoundingClientRect();
    const x = Math.floor(r.left + scrollX),
      y = Math.floor(r.top + scrollY);
    const width = Math.ceil(r.right + scrollX) - x,
      height = Math.ceil(r.bottom + scrollY) - y;
    if (width < 1 || height < 1) continue;
    if (x < 0 || y < 0 || width * height > 2000000)
      throw Error("Ink probe needs a complete crop smaller than two million CSS pixels");
    const kind = e.hasAttribute("data-cap-gap")
      ? "gap"
      : e.hasAttribute("data-mask-once")
      ? "mask"
      : e.hasAttribute("data-baseline")
      ? "axis"
      : "centre";
    const name = e.localName + (e.id ? "#" + e.id : `[${kind}]`);
    e.setAttribute("data-check-ink", out.length);
    const p = {
      kind,
      name,
      x,
      y,
      width,
      height,
      midX: r.left + scrollX - x + r.width / 2,
      midY: r.top + scrollY - y + r.height / 2,
    };
    if (kind === "gap") {
      const cap = e.querySelector("[data-cap]") || e.children[1];
      if (!cap || !(+e.dataset.capGap > 0)) throw Error(`${name}: data-cap-gap needs a positive pixel width and a cap child`);
      const b = cap.getBoundingClientRect();
      p.midX = b.left + scrollX - x + b.height / 2;
      p.midY = b.top + scrollY - y + b.height / 2;
      p.radius = b.height / 2;
      p.gap = +e.dataset.capGap;
    }
    out.push(p);
  }
  return out;
}

function compare(p, scale, a, b) {
  if (a.w !== b.w || a.h !== b.h) throw Error(`Crop changed while measuring ${p.name}`);
  const columns = new Set();
  if (p.kind === "gap") {
    // Sample along radii, not along horizontal lines. A painted stripe
    // cannot reveal the two different test surfaces at the same pixels.
    for (const angle of [-0.54, 0, 0.54]) {
      const radii = [];
      for (let t = p.radius - 1; t <= p.radius + p.gap + 1; t += 0.125) {
        const x = Math.floor((p.midX - Math.cos(angle) * t) * scale);
        const y = Math.floor((p.midY + Math.sin(angle) * t) * scale);
        if (x < 0 || y < 0 || x >= a.w || y >= a.h) return "cannot show its gap inside the marked bar. Check the cap selector.";
        const pos = y * a.w + x;
        if (Math.abs(a.px[pos * a.bpp] - b.px[pos * b.bpp]) > 110) radii.push(t);
      }
      if (
        !radii.length ||
        Math.abs(radii[0] - p.radius) > 1 / scale + 0.25 ||
        Math.abs(radii.at(-1) - p.radius - p.gap) > 1 / scale + 0.25 ||
        radii.some((t, i) => i && t - radii[i - 1] > 0.2)
      )
        return `does not expose a ${p.gap} px gap at the ${
          angle ? "shoulder" : "tip"
        }. Cut a transparent arc sharing the cap's centre.`;
    }
    return;
  }
  let left = a.w,
    top = a.h,
    right = -1,
    bottom = -1;
  for (let y = 0; y < a.h; y++)
    for (let x = 0; x < a.w; x++) {
      const pos = y * a.w + x;
      if (![0, 1, 2].some((k) => Math.abs(a.px[pos * a.bpp + k] - b.px[pos * b.bpp + k]) > 8)) continue;
      if (p.kind === "mask") {
        if (Math.min(x, a.w - 1 - x) < a.w / 3 && Math.min(y, a.h - 1 - y) < a.h / 3)
          return "has a corner different from the single-mask reference. Clip the composite once and square its image layers.";
        continue;
      }
      columns.add(x);
      left = Math.min(x, left);
      right = Math.max(x, right);
      top = Math.min(y, top);
      bottom = Math.max(y, bottom);
    }
  if (p.kind === "mask") return;
  if (!columns.size) return "has no visible ink. Restore the layer or check its contrast.";
  if (p.kind === "axis") {
    for (let x = 1; x < a.w - 1; x++)
      if (!columns.has(x)) return `has a gap at ${(x / scale).toFixed(1)} px. Paint the axis last, beyond each mark's clearance.`;
  } else {
    const d = Math.max(Math.abs((left + right + 1) / (2 * scale) - p.midX), Math.abs((top + bottom + 1) / (2 * scale) - p.midY));
    if (d > 0.75) return `has its painted centre ${d.toFixed(1)} px off. Centre the strokes, not the font box.`;
  }
}

export async function inkAudit(s, run) {
  const list = await run(probes);
  const findings = [];
  try {
    for (const [i, p] of list.entries()) {
      const { x, y, width, height } = p;
      for (const scale of [1, 2]) {
        const crop = async () => {
          const { data } = await s("Page.captureScreenshot", {
            format: "png",
            captureBeyondViewport: true,
            clip: { x, y, width, height, scale },
          });
          return decodePng(Buffer.from(data, "base64"));
        };
        if (p.kind === "gap")
          await run((i) => {
            const rule = document.createElement("style");
            rule.id = "__check_ink_ground";
            rule.textContent = `[data-check-ink="${i}"]{background:#ff00ff!important;transition:none!important}`;
            document.head.append(rule);
          }, i);
        const a = await crop();
        await run(
          (i, kind) => {
            const rule = document.createElement("style");
            rule.id = "__check_ink";
            rule.textContent =
              `[data-check-ink="${i}"]` +
              (kind === "gap"
                ? "{background:#00ff00!important;transition:none!important}"
                : kind === "mask"
                ? " > *{border-radius:0!important;transition:none!important}"
                : "{opacity:0!important;transition:none!important}");
            document.head.append(rule);
          },
          i,
          p.kind
        );
        const b = await crop();
        await run(() => {
          document.getElementById("__check_ink").remove();
          document.getElementById("__check_ink_ground")?.remove();
        });
        const why = compare(p, scale, a, b);
        if (why)
          findings.push({ rule: "artwork", text: `${p.name} ${why} (${scale}×)`, key: `${p.name}|${i}|${scale}`, y, where: "" });
      }
    }
  } finally {
    if (list.length)
      await run(() => {
        document.getElementById("__check_ink")?.remove();
        document.getElementById("__check_ink_ground")?.remove();
        document.querySelectorAll("[data-check-ink]").forEach((e) => e.removeAttribute("data-check-ink"));
      });
  }
  return findings;
}

async function capture(s, run, selector, scale, hidden = false) {
  const clip = await run(
    (sel, scale, hidden) => {
      const e = document.querySelector(sel);
      if (!e || (!hidden && !e.checkVisibility({ opacityProperty: true, visibilityProperty: true }))) return null;
      const r = e.getBoundingClientRect();
      if (r.width * r.height > 1000000 || r.width < 1 || r.height < 1) return null;
      return { x: r.left + scrollX, y: r.top + scrollY, width: r.width, height: r.height, scale };
    },
    selector,
    scale,
    hidden
  );
  if (!clip) throw Error(`Missing or oversized crop for ${selector}`);
  const { data } = await s("Page.captureScreenshot", { format: "png", captureBeyondViewport: true, clip });
  return decodePng(Buffer.from(data, "base64"));
}

function different(a, b) {
  return (
    a.w !== b.w ||
    a.h !== b.h ||
    a.px.some((v, i) => i % a.bpp < 3 && Math.abs(v - b.px[Math.floor(i / a.bpp) * b.bpp + (i % a.bpp)]) > 16)
  );
}

// Count islands in the actual mark, ignoring tiny antialiasing flecks
// and the counters of letters drawn over it. Eight neighbours keep
// diagonal strokes connected.
function islands(a, b) {
  if (a.w !== b.w || a.h !== b.h) throw Error("Highlight moved while sampling its pixels");
  const mask = new Uint8Array(a.w * a.h),
    stack = new Int32Array(mask.length);
  let total = 0;
  for (let i = 0; i < mask.length; i++) {
    for (let k = 0; k < 3; k++)
      if (Math.abs(a.px[i * a.bpp + k] - b.px[i * b.bpp + k]) > 5) {
        mask[i] = 1;
        total++;
        break;
      }
  }
  let count = 0;
  for (let i = 0; i < mask.length; i++) {
    if (!mask[i]) continue;
    let size = 0,
      top = 1;
    stack[0] = i;
    mask[i] = 0;
    while (top) {
      const p = stack[--top],
        x = p % a.w;
      size++;
      for (let dy = -1; dy <= 1; dy++)
        for (let dx = -1; dx <= 1; dx++) {
          const n = p + dy * a.w + dx;
          if (x + dx < 0 || x + dx >= a.w || !mask[n]) continue;
          mask[n] = 0;
          stack[top++] = n;
        }
    }
    if (size >= Math.max(3, total * 0.02)) count++;
  }
  return count;
}

export async function slideInk(s, run, selector, phase) {
  const selected = await run((sel) => {
    const marks = [...document.querySelectorAll(sel)].filter((e) =>
      e.checkVisibility({ opacityProperty: true, visibilityProperty: true })
    );
    if (marks.length !== 1) return false; // The geometry check reports missing or duplicate fills.
    marks[0].setAttribute("data-check-slide", "");
    return true;
  }, selector);
  if (!selected) return [];
  const crop = (hidden) => capture(s, run, "[data-check-slide]", 1, hidden);
  try {
    const original = await crop();
    await run(() => {
      const sheet = document.createElement("style");
      sheet.id = "__check_slide";
      sheet.textContent = "[data-check-slide]{visibility:hidden!important}";
      document.head.append(sheet);
    });
    const count = islands(original, await crop(true));
    if (!count) return [`${selector} paints no visible highlight at ${phase}. Check the stacking order.`];
    if (count > 1) return [`${selector} paints ${count} disconnected highlights at ${phase}. Move one continuous fill.`];
    return [];
  } finally {
    await run(() => {
      document.getElementById("__check_slide")?.remove();
      document.querySelector("[data-check-slide]")?.removeAttribute("data-check-slide");
    });
  }
}

// Keep pixels in the runner, never in the inspected page or on disk.
export async function snapshotAudit(s, run, step, saved) {
  const issues = [];
  if (step.matchesSnapshot) {
    const sel = step.matchesSnapshot;
    const previous = saved.get(sel);
    if (!previous) issues.push(`no earlier snapshot of ${sel}`);
    else if (different(previous, await capture(s, run, sel, 1)))
      issues.push(`different pixels on return to ${sel}. Check for a stale render after switching back.`);
  }
  if (step.snapshot) saved.set(step.snapshot, await capture(s, run, step.snapshot, 1));
  return issues;
}

export async function beforeCleanup(s, run, selector) {
  const active = await run(() => {
    const live = document
      .getAnimations()
      .filter((a) => a.playState === "running" && Number.isFinite(a.effect?.getComputedTiming().endTime) && a.playbackRate);
    for (const a of live) a.currentTime = Math.max(0, a.effect.getComputedTiming().endTime - 0.1);
    return live.length;
  });
  if (!active) return null;
  const crops = [];
  for (const scale of [1, 2]) crops.push(await capture(s, run, selector, scale));
  return crops;
}

export async function afterCleanup(s, run, selector, crops) {
  if (!crops) return [`${selector} has no running finite animation to compare`];
  const issues = [];
  for (const scale of [1, 2]) {
    const a = crops[scale - 1],
      b = await capture(s, run, selector, scale);
    if (different(a, b))
      issues.push(`${selector} changes pixels during cleanup at ${scale}×. Keep the final drawing and inset unchanged.`);
  }
  return issues;
}

export async function scrollInk(s, run, selector, inset) {
  const a = await capture(s, run, selector, 1);
  try {
    await run((sel) => {
      document.querySelector(sel).setAttribute("data-check-preview", "");
      const sheet = document.createElement("style");
      sheet.id = "__check_preview";
      sheet.textContent =
        "[data-check-preview],[data-check-preview] *{-webkit-text-fill-color:transparent!important;text-shadow:none!important;transition:none!important}";
      document.head.append(sheet);
    }, selector);
    const b = await capture(s, run, selector, 1);
    let first = a.h,
      last = -1;
    for (let i = 0; i < a.w * a.h; i++)
      if ([0, 1, 2].some((k) => Math.abs(a.px[i * a.bpp + k] - b.px[i * b.bpp + k]) > 12)) {
        first = Math.min(first, Math.floor(i / a.w));
        last = Math.max(last, Math.floor(i / a.w));
      }
    if (last < 0) return [`no visible preview text at ${selector}`];
    if (Math.min(first, a.h - last - 1) < inset)
      return [
        `expected ${inset} px ink inset in ${selector}; measured ${first} above and ${
          a.h - last - 1
        } below. Keep padding outside the scrolling content.`,
      ];
    return [];
  } finally {
    await run((sel) => {
      document.querySelector(sel)?.removeAttribute("data-check-preview");
      document.getElementById("__check_preview")?.remove();
    }, selector);
  }
}
