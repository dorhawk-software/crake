// Compare the text and monochrome mark with the same button without
// either. One pair of screenshots covers the visible controls together.
import { decodePng } from "./ui-pixels.mjs";

async function screenshot(s, clip) {
  const { data } = await s("Page.captureScreenshot", { format: "png", clip });
  return decodePng(Buffer.from(data, "base64"));
}

// Keep dividers visible in the second crop. In the third, remove only
// the row's broad rounded fill. The two differences locate content
// and highlight independently, even on a transparent hit target.
function rowBoxes(only) {
  const rows = [],
    parents = new Map();
  const selector = "[data-row],[role=option],[role=treeitem],[role=listitem],li";
  const target = only && document.querySelector(only)?.closest(selector);
  if (only && !target) return rows;
  for (const e of (target ? target.parentElement : document).querySelectorAll(selector)) {
    if (target && e.parentElement !== target.parentElement) continue;
    if (
      !e.matches(":hover,:focus-within,[aria-selected=true],[aria-current]:not([aria-current=false]),.selected,.active") ||
      !e.checkVisibility({ opacityProperty: true, visibilityProperty: true }) ||
      e.closest("[inert],select,[role=tablist]")
    )
      continue;
    const r = e.getBoundingClientRect(),
      parent = e.parentElement;
    if (
      r.width < 36 ||
      r.height < 12 ||
      r.height > 300 ||
      r.left < 0 ||
      r.top < 0 ||
      r.bottom > innerHeight ||
      r.right > innerWidth
    )
      continue;
    const explicit = parent.matches("[data-row-inset],[data-row-gap],[data-scroll-clearance]");
    const fill = ["::before", "::after", ""].find((p) => {
      const st = getComputedStyle(e, p || null);
      return (
        (!p || (st.content !== "none" && parseFloat(st.width) > r.width * 0.55 && parseFloat(st.height) > r.height * 0.45)) &&
        (parseFloat(st.borderTopLeftRadius) > 0 || explicit) &&
        st.backgroundColor !== "rgba(0, 0, 0, 0)" &&
        +st.opacity > 0
      );
    });
    if (fill === undefined) continue;
    const value = (key, defaultValue) => {
      if (parent.dataset[key] === undefined) return defaultValue;
      const n = Number(parent.dataset[key]);
      if (!Number.isFinite(n) || n < 0 || !parent.dataset[key].trim())
        throw Error(`Invalid ${key} on list; use CSS pixel counts`);
      return n;
    };
    const allow = [];
    for (let a = e; a; a = a.parentElement)
      for (const part of a.dataset.allow?.split(";") || []) allow.push(part.split(":")[0].trim());
    const box = parent.getBoundingClientRect();
    const scroll = parent.scrollHeight > parent.clientHeight && /auto|scroll/.test(getComputedStyle(parent).overflowY);
    if (scroll && (r.top < box.top || r.bottom > box.bottom)) continue;
    const x = Math.floor(r.left),
      y = Math.floor(r.top);
    const id = rows.length;
    if (!parents.has(parent)) parents.set(parent, parents.size);
    e.setAttribute("data-check-row-ink", id);
    rows.push({
      id,
      fill,
      allow,
      x,
      y,
      right: Math.ceil(r.right),
      bottom: Math.ceil(r.bottom),
      name: e.localName + (e.id ? "#" + e.id : "") + ` "${e.innerText.trim().slice(0, 35)}"`,
      group: [...parent.children].indexOf(e),
      parent: parents.get(parent),
      inset: value("rowInset", 2),
      gap: value("rowGap", 1),
      clear: value("scrollClearance", 0),
      scrollEdge: scroll ? box.left + parent.clientLeft + parent.clientWidth : null,
      sx: scrollX,
      sy: scrollY,
      limit: innerHeight,
    });
    if (rows.length === 24) break;
  }
  if (rows.length) {
    // A keyboard focus outline is not a divider. Remove it in all
    // three reference crops, without changing focus or layout.
    const sheet = document.createElement("style");
    sheet.id = "__check_row_outline";
    sheet.textContent = "[data-check-row-ink]{outline-color:transparent!important;outline-style:none!important}";
    document.head.append(sheet);
  }
  return rows;
}

export async function rowInk(s, run, only = null) {
  const rows = await run(rowBoxes, only);
  if (!rows.length) return [];
  const x = Math.min(...rows.map((p) => p.x)),
    y = Math.max(0, Math.min(...rows.map((p) => p.y)) - 3);
  const clip = {
    x: x + rows[0].sx,
    y: y + rows[0].sy,
    width: Math.max(...rows.map((p) => p.right)) - x,
    height: Math.min(rows[0].limit, Math.max(...rows.map((p) => p.bottom)) + 3) - y,
    scale: 1,
  };
  const findings = [];
  try {
    const a = await screenshot(s, clip);
    await run(() => {
      const st = document.createElement("style");
      st.id = "__check_row_layer";
      st.textContent = `[data-check-row-ink],[data-check-row-ink] *{-webkit-text-fill-color:transparent!important;text-shadow:none!important}
        [data-check-row-ink] :is(button,svg,img,[role=button]){visibility:hidden!important}`;
      document.head.append(st);
    });
    const b = await screenshot(s, clip);
    await run((rows) => {
      const st = document.createElement("style");
      st.id = "__check_row_fill";
      st.textContent = rows
        .map(
          ({ id, fill }) =>
            `[data-check-row-ink="${id}"]${fill}{background-color:transparent!important;transition:none!important}`
        )
        .join("\n");
      document.head.append(st);
    }, rows);
    const c = await screenshot(s, clip);
    const delta = (a, b, i, j, k = j) => {
      const p = ((j - y) * a.w + i - x) * a.bpp,
        q = ((k - y) * b.w + i - x) * b.bpp;
      return Math.max(Math.abs(a.px[p] - b.px[q]), Math.abs(a.px[p + 1] - b.px[q + 1]), Math.abs(a.px[p + 2] - b.px[q + 2]));
    };
    const add = (p, rule, text) => {
      if (!p.allow.includes(rule))
        findings.push({ rule, text: p.name + " " + text, key: p.name + "|" + text, y: p.y + p.sy, where: "" });
    };
    for (const p of rows) {
      let first = p.bottom,
        last = p.y,
        right = p.x,
        start = p.bottom,
        end = p.y;
      for (let j = p.y; j < p.bottom; j++) {
        let filled = 0;
        for (let i = p.x; i < p.right; i++) {
          if (delta(b, c, i, j) > 5) {
            filled++;
            right = Math.max(right, i + 1);
          }
          if (delta(a, b, i, j) > 16) {
            first = Math.min(first, j);
            last = Math.max(last, j + 1);
          }
        }
        if (filled > (p.right - p.x) * 0.5) {
          start = Math.min(start, j);
          end = Math.max(end, j + 1);
        }
      }
      if (end - start < 8) continue;
      p.start = start;
      p.end = end;
      const inset = Math.min(first - start, end - last);
      if (last > first && inset < p.inset && !p.allow.includes("room"))
        add(
          p,
          "highlight",
          `leaves ${inset} px between the ink and painted fill. Keep at least ${p.inset} px inside both edges.`
        );
      if (p.scrollEdge !== null && p.scrollEdge - right < p.clear - 0.5)
        add(p, "highlight", `leaves ${Math.round(p.scrollEdge - right)} px beside the scrollbar. Reserve ${p.clear} px.`);
      for (const edge of [start, end - 1]) {
        for (let j = edge - 1; j <= edge + 1; j++) {
          if (j < y + 2 || j >= y + clip.height - 2) continue;
          let line = 0;
          for (let i = p.x; i < p.right; i++) if (delta(b, b, i, j, j - 2) > 18 && delta(b, b, i, j, j + 2) > 18) line++;
          if (line > (p.right - p.x) * 0.6) {
            add(
              p,
              "divider",
              `meets a painted separator at its ${edge === start ? "top" : "bottom"}. Hide the line on both adjoining rows.`
            );
            break;
          }
        }
      }
    }
    for (const p of rows)
      for (const q of rows) {
        if (p.parent !== q.parent || Math.abs(p.group - q.group) !== 1 || Math.abs(p.x - q.x) > 1 || !p.end || !q.end) continue;
        const gap = Math.max(q.start - p.end, p.start - q.end);
        if (gap >= 0 && gap < p.gap)
          add(p, "highlight", `has a ${gap} px gap to ${q.name}. Keep ${p.gap} px between painted fills.`);
      }
  } finally {
    await run(() => {
      for (const id of ["__check_row_layer", "__check_row_fill", "__check_row_outline"]) document.getElementById(id)?.remove();
      document.querySelectorAll("[data-check-row-ink]").forEach((e) => e.removeAttribute("data-check-row-ink"));
    });
  }
  return findings;
}

// A focus-within pseudo-element can draw the smaller ring even when
// the input itself has no outline. Compare both horizontal strokes
// and the returning sides. Ignore caret and background-only changes.
export async function searchCrop(s, run, index) {
  const box = await run((index) => {
    const e = document.querySelectorAll("input[type=search], [role=search] input")[index];
    if (!e || e === document.activeElement) return null;
    const p = e.parentElement;
    if (p === document.body || p.childElementCount < 2) return null;
    for (let a = e; a; a = a.parentElement)
      if (a.dataset.allow?.split(";").some((v) => v.trim().startsWith("focus-ring:"))) return null;
    const r = p.getBoundingClientRect(),
      b = e.getBoundingClientRect();
    if (
      r.width - b.width < 16 ||
      r.height > 120 ||
      b.width < 48 ||
      r.left < 0 ||
      r.top < 0 ||
      r.bottom > innerHeight ||
      r.right > innerWidth
    )
      return null;
    const x = Math.floor(r.left),
      y = Math.floor(r.top);
    return {
      clip: { x: x + scrollX, y: y + scrollY, width: Math.ceil(r.right) - x, height: Math.ceil(r.bottom) - y, scale: 1 },
      left: b.left - x,
      right: b.right - x,
      top: b.top - y,
      bottom: b.bottom - y,
      name: e.id ? "input#" + e.id : "search input",
    };
  }, index);
  if (box) box.before = await screenshot(s, box.clip);
  return box;
}

export async function searchRing(s, run, index, via, box) {
  if (
    !box ||
    !(await run((i) => document.activeElement === document.querySelectorAll("input[type=search], [role=search] input")[i], index))
  )
    return [];
  const a = box.before,
    b = await screenshot(s, box.clip);
  if (a.w !== b.w || a.h !== b.h) return [];
  const changed = (x, y) => {
    const i = y * a.w + x;
    return [0, 1, 2].some((k) => Math.abs(a.px[i * a.bpp + k] - b.px[i * b.bpp + k]) > 24);
  };
  const edges = [];
  for (let y = 0; y < a.h; y++) {
    let first = a.w,
      last = -1,
      count = 0;
    for (let x = 0; x < a.w; x++)
      if (changed(x, y)) {
        first = Math.min(first, x);
        last = x;
        count++;
      }
    if (
      count > (box.right - box.left) * 0.7 &&
      count > (last - first) * 0.8 &&
      Math.abs(first - box.left) < 12 &&
      Math.abs(last - box.right) < 12 &&
      first + a.w - last > 16
    )
      edges.push({ first, last, y });
  }
  if (!edges.length) return [];
  const top = edges[0],
    bottom = edges.at(-1);
  if (top.y > box.top + 5 || bottom.y < box.bottom - 6 || bottom.y - top.y < 12 || edges.length > (bottom.y - top.y) * 0.55)
    return [];
  const mid = Math.round((top.y + bottom.y) / 2);
  const side = (x) => Array.from({ length: 15 }, (_, i) => x + i - 7).some((i) => i >= 0 && i < a.w && changed(i, mid));
  if (!side(top.first) || !side(top.last)) return [];
  return [
    {
      rule: "focus-ring",
      key: box.name + "|ink|" + via,
      y: box.clip.y,
      where: "",
      text: `${box.name} has a painted inner ring after ${via}: ${top.last - top.first + 1} px inside a ${
        a.w
      } px field. Wrap the search icon and Clear in the same ring.`,
    },
  ];
}

function controls(only, allIcons) {
  const list = [];
  const boxes = only
    ? [document.querySelector(only)]
    : document.querySelectorAll("button,[role=button],[role=combobox],[role=menuitem]");
  for (const e of boxes) {
    if (
      !e?.checkVisibility({ opacityProperty: true, visibilityProperty: true }) ||
      e.closest("[inert],:disabled,[aria-disabled=true],[hidden]") ||
      !e.innerText?.trim()
    )
      continue;
    const toolbar = !!e.closest("[role=toolbar]");
    const picker = e.matches("[aria-haspopup=listbox],[role=combobox]");
    const menu = !!e.closest("[role=menu],[role=menuitem],[popover]");
    const icons = e.querySelectorAll("svg");
    if (!toolbar && icons.length !== 1) continue;
    const svg = icons.length === 1 ? icons[0] : null;
    const r = e.getBoundingClientRect(),
      s = getComputedStyle(e);
    if (
      r.width < 8 ||
      r.height < 8 ||
      r.left < 0 ||
      r.top < 0 ||
      r.right > innerWidth ||
      r.bottom > innerHeight ||
      !e.contains(document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2))
    )
      continue;
    const b = svg?.getBoundingClientRect();
    const inks = new Set();
    let filtered = s.filter !== "none" || s.backgroundImage !== "none";
    if (svg)
      for (const shape of [svg, ...svg.querySelectorAll("*")]) {
        if (shape.closest("defs,mask,clipPath")) continue;
        const css = getComputedStyle(shape);
        filtered ||= css.filter !== "none";
        if (!shape.matches("path,rect,line,circle,polygon,polyline,ellipse,use")) continue;
        for (const kind of shape.matches("line,polyline") ? ["stroke"] : ["fill"])
          if (css[kind] !== "none" && !css[kind].startsWith("url(")) inks.add(css[kind]);
      }
    // Straight solid layers already have a precise computed colour check.
    if (!toolbar && !picker && !menu && !filtered && !allIcons) continue;
    const allow = [];
    for (let a = e; a; a = a.parentElement)
      for (const item of a.dataset.allow?.split(";") || []) allow.push(item.split(":")[0].trim());
    const icon =
      b && b.width > 0 && b.height > 0 && b.width <= 32 && b.height <= 32
        ? { left: b.left, top: b.top, right: b.right, bottom: b.bottom }
        : null;
    if (!toolbar && !icon) continue;
    e.setAttribute("data-check-control-ink", "");
    list.push({
      toolbar,
      picker: picker && s.direction === "ltr" && icon?.left > r.left + r.width / 2,
      icon,
      mono: inks.size === 1,
      allow,
      name: e.localName + (e.id ? "#" + e.id : "") + ` "${e.innerText.trim().slice(0, 40)}"`,
      x: Math.floor(r.left),
      y: Math.floor(r.top),
      right: Math.ceil(r.right),
      bottom: Math.ceil(r.bottom),
      offset: scrollY,
      offsetX: scrollX,
    });
  }
  return list;
}

function luminance(image, i) {
  let l = 0.05;
  for (let k = 0; k < 3; k++) {
    const v = image.px[i * image.bpp + k] / 255;
    l += [0.2126, 0.7152, 0.0722][k] * (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4);
  }
  return l;
}

export async function controlInk(s, run, only = null, allIcons = false) {
  const list = await run(controls, only, allIcons);
  if (!list.length) return [];
  const x = Math.min(...list.map((p) => p.x)),
    y = Math.min(...list.map((p) => p.y));
  const clip = {
    x: x + list[0].offsetX,
    y: y + list[0].offset,
    width: Math.max(...list.map((p) => p.right)) - x,
    height: Math.max(...list.map((p) => p.bottom)) - y,
    scale: 1,
  };
  const crop = () => screenshot(s, clip);
  const findings = [];
  try {
    const a = await crop();
    await run(() => {
      const rule = document.createElement("style");
      rule.id = "__check_control_ink";
      rule.textContent = `[data-check-control-ink],[data-check-control-ink] *{-webkit-text-fill-color:transparent!important;text-shadow:none!important}
        [data-check-control-ink] svg{visibility:hidden!important}`;
      document.head.append(rule);
    });
    const b = await crop();
    if (a.w !== b.w || a.h !== b.h) throw Error("Control crop changed during measurement");
    for (const p of list) {
      const add = (rule, text) => {
        if (!p.allow.includes(rule))
          findings.push({ rule, text: `${p.name} ${text}`, where: "", key: p.name + "|" + text, y: p.y + p.offset });
      };
      let left = p.right,
        right = p.x,
        labelEnd = p.x,
        markStart = p.right,
        markEnd = p.x,
        iconTone = 1,
        labelTone = 1;
      for (let j = p.y; j < p.bottom; j++)
        for (let i = p.x; i < p.right; i++) {
          const n = (j - y) * a.w + i - x;
          if (![0, 1, 2].some((k) => Math.abs(a.px[n * a.bpp + k] - b.px[n * b.bpp + k]) > 8)) continue;
          const ratio = luminance(a, n) / luminance(b, n),
            tone = Math.max(ratio, 1 / ratio);
          left = Math.min(i, left);
          right = Math.max(i + 1, right);
          const r = p.icon;
          if (r && i + 0.5 >= r.left && i + 0.5 < r.right && j + 0.5 >= r.top && j + 0.5 < r.bottom) {
            markStart = Math.min(i, markStart);
            markEnd = Math.max(i + 1, markEnd);
            iconTone = Math.max(iconTone, tone);
          } else {
            labelEnd = Math.max(i + 1, labelEnd);
            labelTone = Math.max(labelTone, tone);
          }
        }
      if (right <= left) continue;
      if (p.toolbar)
        for (const [side, inset] of [
          ["left", left - p.x],
          ["right", p.right - right],
        ])
          if (inset < 4)
            add("room", `has only ${inset} px on the ${side} of the painted content. Inset the mark and label together.`);
      if (
        p.picker &&
        markEnd > markStart &&
        labelEnd > p.x &&
        (Math.abs(left - p.x - (p.right - markEnd)) > 4 || markStart - labelEnd < 4)
      )
        add(
          "picker-inset",
          `has ${left - p.x} px before the painted label, ${p.right - markEnd} px after the arrow and ${
            markStart - labelEnd
          } px between.`
        );
      // The strongest painted pixel is a lower bound for thin strokes.
      // Allow for antialiasing and leave borderline cases to contextChecks.
      if (p.mono && p.icon && iconTone < 2.5 && labelTone >= 4.5)
        add(
          "icon-tone",
          `has a readable label but its painted icon reaches only ${iconTone.toFixed(2)}:1. Check filters, masks and opacity.`
        );
    }
  } finally {
    await run(() => {
      document.getElementById("__check_control_ink")?.remove();
      document.querySelectorAll("[data-check-control-ink]").forEach((e) => e.removeAttribute("data-check-control-ink"));
    });
  }
  return findings;
}
