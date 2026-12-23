// Runs in Chrome, at rest and after interactions. Compare peers in the
// same layout, not the coordinates of a list in another window.
export function contextChecks(focus = false) {
  const findings = [];
  const rect = (e) => e.getBoundingClientRect();
  const style = (e) => getComputedStyle(e);
  const visible = (e) =>
    e &&
    !e.closest("[inert],[hidden]") &&
    e.checkVisibility({ opacityProperty: true, visibilityProperty: true }) &&
    rect(e).width &&
    rect(e).height;
  const all = (root, selector) => [...root.querySelectorAll(selector)].filter(visible);
  const name = (e) =>
    e.localName +
    (e.id ? "#" + e.id : "") +
    ` "${(e.innerText || e.getAttribute("aria-label") || "").trim().replace(/\s+/g, " ").slice(0, 40)}"`;
  function add(rule, e, text) {
    for (let a = e; a; a = a.parentElement) if (a.dataset.allow?.split(";").some((p) => p.split(":")[0].trim() === rule)) return;
    findings.push({
      rule,
      text: `${name(e)} ${text}`,
      key: name(e) + "|" + text,
      where: "",
      y: Math.round(rect(e).top + scrollY),
    });
  }
  const solid = (color) => color !== "transparent" && color !== "rgba(0, 0, 0, 0)";
  if (focus) {
    const e = document.querySelectorAll("input[type=search], [role=search] input")[focus.index];
    if (!e || document.activeElement !== e) return findings;
    const shell = e.parentElement;
    if (shell === document.body || shell.childElementCount < 2 || rect(shell).width - rect(e).width <= 12) return findings;
    const s = style(e),
      outer = style(shell);
    const outlined = (css) => css.outlineStyle !== "none" && parseFloat(css.outlineWidth) > 0 && solid(css.outlineColor);
    if (!outlined(outer) && !parseFloat(outer.borderLeftWidth) && !solid(outer.backgroundColor) && outer.boxShadow === "none")
      return findings;
    const ring = s.boxShadow !== focus.shadow && /(?:^| )0px 0px 0px [1-9][\d.]*px\b/.test(s.boxShadow);
    if (outlined(s) || ring)
      add("focus-ring", e, `draws an inner outline after ${focus.via} that excludes the rest of the search field.`);
    return findings;
  }
  for (const e of all(
    document,
    "[role=tab][aria-selected=true][aria-controls],[aria-expanded=true][aria-controls]:not([aria-haspopup])"
  )) {
    const ids = e.getAttribute("aria-controls").trim().split(/\s+/);
    if (ids.length !== 1) continue;
    const panel = document.getElementById(ids[0]);
    if (!visible(panel) || panel.getAttribute("aria-hidden") === "true")
      add(
        e.matches("[role=tab]") ? "linked" : "disclosure",
        e,
        `points to #${ids[0]} but that panel is missing or hidden. Update the panel with the control.`
      );
  }
  // Only infer a column for a vertical stack of text-first choices.
  // An icon, tree indent or card border can give a heading its own axis.
  function textStart(e, edge) {
    const walker = document.createTreeWalker(e, NodeFilter.SHOW_TEXT);
    for (let n; (n = walker.nextNode()); ) {
      if (!n.data.trim() || n.parentElement.closest("svg,[aria-hidden=true]")) continue;
      const range = document.createRange();
      range.selectNodeContents(n);
      const line = range.getClientRects()[0];
      if (line?.width && line.height) return line[edge];
    }
    return NaN;
  }
  const heading = "h2,h3,h4,h5,h6,[role=heading]";
  for (const title of all(document, heading)) {
    const list = title.nextElementSibling || title.parentElement.nextElementSibling;
    if (!list || !list.firstElementChild?.matches("button[aria-pressed],[role=option],[data-row]")) continue;
    const rows = all(list, ":scope > :is(button[aria-pressed],[role=option],[data-row])").slice(0, 3);
    if (rows.length < 2 || rect(title).bottom > rect(list).top + 1 || rect(list).top - rect(title).bottom > 40) continue;
    const rtl = style(title).direction === "rtl";
    const edge = rtl ? "right" : "left";
    const start = textStart(title, edge);
    const first = textStart(rows[0], edge);
    if (!Number.isFinite(first) || !Number.isFinite(start) || Math.abs(first-start) < 3) continue;
    if (!rows.every((row, i) => {
      const r = rect(row), css = style(row);
      return (!i || r.top >= rect(rows[i-1]).bottom - 1) && r.width >= list.clientWidth * .7 &&
        css.direction === style(title).direction && !parseFloat(css.borderInlineStartWidth) &&
        Math.abs(r[edge]-start) <= 1 && Math.abs(textStart(row, edge)-first) <= 1 &&
        Math.abs(Math.abs(first-start)-parseFloat(css.paddingInlineStart)) <= 1;
    })) continue;
    add("column", title, `starts ${Math.round(Math.abs(first-start))} px outside the row labels. Give the heading the same leading inset as the rows; keep the highlight full width.`);
  }
  const groups = new Map();
  for (const e of all(document, "[role=option],[role=treeitem],[role=listitem],li,[data-row]")) {
    const parent = e.parentElement;
    if (e.closest("select,[role=tablist]")) continue;
    if (!groups.has(parent)) groups.set(parent, []);
    groups.get(parent).push(e);
  }
  const border = (e, side) => e && parseFloat(style(e)[`border${side}Width`]) > 0 && solid(style(e)[`border${side}Color`]);
  function separator(e, side) {
    if (border(e, side)) return true;
    for (const pseudo of ["::before", "::after"]) {
      const s = getComputedStyle(e, pseudo);
      if (s.content === "none" || s.display === "none" || s.visibility === "hidden" || !+s.opacity) continue;
      if (
        s.position === "absolute" &&
        parseFloat(s[side.toLowerCase()]) === 0 &&
        parseFloat(s.width) >= rect(e).width * 0.6 &&
        parseFloat(s.height) > 0 &&
        parseFloat(s.height) <= 2 &&
        solid(s.backgroundColor)
      )
        return true;
    }
    return false;
  }
  for (const [parent, rows] of groups) {
    const columns = new Map();
    for (const [i, e] of rows.entries()) {
      const r = rect(e),
        s = style(e);
      const label = e.querySelector("[data-label],.label,:scope > span:last-of-type");
      if (visible(label) && !label.children.length && s.direction === "ltr") {
        const key = [e.getAttribute("aria-level") || 1, Math.round(r.left), Math.round(r.width)].join("/");
        if (!columns.has(key)) columns.set(key, []);
        columns.get(key).push([e, rect(label).left - r.left]);
      }
      if (
        !solid(s.backgroundColor) ||
        !e.matches("[aria-selected=true],[aria-current]:not([aria-current=false]),:hover,:focus-within,.selected,.active")
      )
        continue;
      for (const [peer, side, other] of [
        [rows[i - 1], "Top", "Bottom"],
        [rows[i + 1], "Bottom", "Top"],
      ]) {
        if (!peer || Math.abs(rect(peer).left - r.left) > 1) continue;
        const gap = side === "Top" ? r.top - rect(peer).bottom : rect(peer).top - r.bottom;
        if (gap < -0.5 || gap > 0.5) continue;
        if (solid(style(peer).backgroundColor) && parseFloat(s.borderRadius) > 0)
          add("highlight", e, `touches ${name(peer)} with no gap between the fills.`);
        if (parseFloat(s.borderRadius) && (separator(e, side) || separator(peer, other)))
          add("divider", e, `meets a separator on its ${side.toLowerCase()} edge.`);
      }
      if (
        parent.scrollHeight > parent.clientHeight &&
        parent.offsetWidth - parent.clientWidth > 4 &&
        rect(parent).left + parent.clientLeft + parent.clientWidth - r.right < 1
      )
        add("highlight", e, "runs into the scrollbar.");
    }
    for (const entries of columns.values()) {
      if (entries.length < 3) continue;
      const mid = entries.map(([, x]) => x).sort((a, b) => a - b)[Math.floor(entries.length / 2)];
      if (entries.filter(([, x]) => Math.abs(x - mid) < 1).length <= entries.length / 2) continue;
      for (const [e, x] of entries)
        if (Math.abs(x - mid) > 2) add("column", e, `starts its label ${Math.round(Math.abs(x - mid))} px away from its peers.`);
    }
  }
  // Chrome serialises mixed colours in several colour spaces. Composite
  // each translucent layer onto its actual solid backing before comparing.
  const colours = new Map();
  let pixel;
  const rgba = (colour) => {
    if (!colours.has(colour)) {
      if (!CSS.supports("color", colour)) return null;
      pixel ??= new OffscreenCanvas(1, 1).getContext("2d", { willReadFrequently: true });
      pixel.clearRect(0, 0, 1, 1);
      pixel.fillStyle = colour;
      pixel.fillRect(0, 0, 1, 1);
      const [r, g, b, a] = pixel.getImageData(0, 0, 1, 1).data;
      colours.set(colour, [r, g, b, a / 255]);
    }
    return colours.get(colour);
  };
  const over = (colour, base, opacity = 1) => base.map((v, i) => v + (colour[i] - v) * colour[3] * opacity);
  const luminance = (rgb) =>
    rgb.reduce(
      (n, c, i) => n + [0.2126, 0.7152, 0.0722][i] * (c / 255 <= 0.04045 ? c / 3294.6 : ((c / 255 + 0.055) / 1.055) ** 2.4),
      0.05
    );
  const backing = (e) => {
    const layers = [];
    for (let a = e; a; a = a.parentElement) {
      const s = style(a);
      if (s.backgroundImage !== "none" || +s.opacity !== 1) return null;
      const colour = rgba(s.backgroundColor);
      if (!colour) return null;
      if (colour[3] === 1) return layers.reduceRight((base, c) => over(c, base), colour.slice(0, 3));
      if (colour[3]) layers.push(colour);
    }
    return null;
  };
  for (const e of all(document, "button,[role=button],[role=combobox]")) {
    if (e.matches(":disabled,[aria-disabled=true]") || !e.innerText?.trim()) continue;
    const icons = all(e, "svg");
    if (icons.length !== 1) continue;
    const icon = icons[0],
      box = rect(icon),
      r = rect(e);
    if (e.matches("[aria-haspopup=listbox],[role=combobox]") && box.left > r.left + r.width / 2 && style(e).direction === "ltr") {
      const range = document.createRange();
      range.selectNodeContents(e);
      const text = [...range.getClientRects()].filter((t) => t.width && t.right <= box.left + 0.5);
      if (text.length) {
        const lead = Math.min(...text.map((t) => t.left)) - r.left,
          trail = r.right - box.right;
        if (Math.abs(lead - trail) > 3 || box.left - Math.max(...text.map((t) => t.right)) < 4)
          add(
            "picker-inset",
            e,
            `has ${Math.round(lead)} px before the label and ${Math.round(
              trail
            )} px after the arrow. Check the gap between them too.`
          );
      }
    }
    const inks = new Map();
    for (const shape of icon.querySelectorAll("path,rect,line,circle,polygon,polyline,ellipse,use")) {
      if (shape.closest("defs,mask,clipPath")) continue;
      const s = style(shape);
      if (s.visibility !== "visible" || !shape.getClientRects().length) continue;
      let opacity = 1;
      for (let a = shape; a !== e; a = a.parentElement) opacity *= +style(a).opacity;
      for (const kind of shape.matches("line,polyline") ? ["stroke"] : ["stroke", "fill"]) {
        const ink = s[kind];
        if (ink === "none" || !solid(ink)) continue;
        const alpha = opacity * +s[kind + "Opacity"];
        inks.set(ink, Math.max(inks.get(ink) ?? 0, alpha));
      }
    }
    if (inks.size !== 1 || Math.max(box.width, box.height) > 32) continue;
    const ground = backing(e);
    const [[colour, alpha]] = inks;
    const mark = rgba(colour),
      label = rgba(style(e).color);
    if (!ground || !mark || !label) continue;
    const bg = luminance(ground);
    const ratio = (c) => Math.max(c / bg, bg / c);
    const ink = ratio(luminance(over(mark, ground, alpha)));
    if (ink < 3 && ratio(luminance(over(label, ground))) >= 4.5)
      add("icon-tone", e, `has a readable label but an icon at ${ink.toFixed(2)}:1 against its fill. Reach 3:1.`);
  }
  for (const group of all(document, "nav,[role=toolbar],[role=listbox],[role=tree]")) {
    const seen = new Map();
    for (const e of all(group, "*")) {
      if (
        e.children.length ||
        e.scrollWidth <= e.clientWidth ||
        style(e).textOverflow !== "ellipsis" ||
        style(e).direction !== "ltr"
      )
        continue;
      const range = document.createRange(),
        node = e.firstChild;
      if (node?.nodeType !== Node.TEXT_NODE) continue;
      range.selectNodeContents(node);
      const c = document.createElement("canvas").getContext("2d");
      c.font = style(e).font;
      const width =
        e.clientWidth - parseFloat(style(e).paddingLeft) - parseFloat(style(e).paddingRight) - c.measureText("…").width;
      let n = 0;
      while (n < node.length && n < 256) {
        range.setEnd(node, n + 1);
        if (range.getBoundingClientRect().width > width) break;
        n++;
      }
      if (n === 256) continue;
      const prefix = node.data.slice(0, n);
      if (seen.has(prefix) && seen.get(prefix) !== node.data)
        add("names", e, `and "${seen.get(prefix)}" both truncate to "${prefix}…".`);
      seen.set(prefix, node.data);
    }
  }
  return findings;
}
