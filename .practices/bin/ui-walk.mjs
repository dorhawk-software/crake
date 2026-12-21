import { contextChecks } from "./ui-context.mjs";
import { decodePng } from "./ui-pixels.mjs";
import { controlInk, searchCrop, searchRing, rowInk } from "./ui-control-ink.mjs";
import { act, verify, sendKey, sendPointer, parseStep, reverse, fillTones } from "./ui-journey.mjs";
import { artworkAudit } from "./ui-artwork.mjs";
import { inkAudit, beforeCleanup, afterCleanup, scrollInk, snapshotAudit, slideInk } from "./ui-ink.mjs";
// Runs in the same isolated Chrome tab as the board audit. Inspect dormant
// templates too: a dropdown behind an initially folded row escaped review.
function inspect(initial, resized = false) {
  const findings = [],
    crossings = [];
  function add(rule, node, text) {
    const name = node.localName + (node.id ? "#" + node.id : "");
    findings.push({
      rule,
      text: `${name} ${resized ? "after resize: " : ""}${text}`,
      key: `${name}|${text}`,
      where: "",
      y: Math.round(node.getBoundingClientRect().top + scrollY),
    });
  }
  const product = "[data-frame], [data-mock], .phone, .device, [data-custom-menus]";
  function pickers(root, inside, exemption) {
    for (const el of root.querySelectorAll("select,template")) {
      const mock = inside || el.closest(product);
      let reason = exemption;
      for (let a = el; a; a = a.parentElement) {
        const mark = a.dataset.allow?.split(";").find((s) => /^\s*picker\s*:/.test(s));
        if (mark) {
          reason = mark.split(":").slice(1).join(":").trim();
          break;
        }
      }
      if (el.localName === "template") pickers(el.content, mock, reason);
      else if (mock && !el.multiple && el.size <= 1 && (!reason || reason.split(/\s+/).length < 3))
        add("picker", el, `opens a system dropdown (${el.options.length} choices), even with a custom arrow.`);
    }
  }
  pickers(document);

  // Measure in screen pixels. A circle in SVG units can be an ellipse
  // on screen. Compare in one coordinate system even across nested groups.
  const dots = document.querySelectorAll("svg circle[data-dot], svg circle:has(> animateMotion)");
  for (const [dotIndex, dot] of dots.entries()) {
    if (!dot.getClientRects().length || !dot.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
    const inspectDot = (fraction) => {
      const matrix = dot.getScreenCTM(),
        box = dot.getBBox();
      const centre = new DOMPoint(box.x + box.width / 2, box.y + box.height / 2).matrixTransform(matrix);
      const { a, b, c, d } = matrix;
      const spread = Math.min(Math.hypot(a + d, b - c), Math.hypot(a - d, b + c)) * box.width;
      if (spread > 0.75) add("diagram", dot, `stretches by ${spread.toFixed(1)} px between its shortest and longest diameters.`);
      const ref = dot.dataset.dot || dot.querySelector("mpath")?.href.baseVal;
      if (ref) {
        const route = document.querySelector(ref);
        if (!(route instanceof SVGGeometryElement)) add("diagram", dot, `has no route matching ${ref}.`);
        else {
          const m = route.getScreenCTM(),
            length = route.getTotalLength();
          const steps = Math.max(1, Math.min(4096, Math.ceil(length * Math.hypot(m.a, m.b, m.c, m.d))));
          let distance = Infinity;
          for (let j = 0; j <= steps && distance > 1; j++) {
            const p = route.getPointAtLength((length * j) / steps).matrixTransform(m);
            distance = Math.min(distance, Math.hypot(p.x - centre.x, p.y - centre.y));
          }
          if (distance > Math.max(1, (length * Math.hypot(m.a, m.b, m.c, m.d)) / (2 * steps)))
            add("diagram", dot, `is ${distance.toFixed(1)} px off ${ref}.`);
        }
      }
      // Include pointer-transparent lines, without changing the saved markup.
      const svg = dot.ownerSVGElement,
        style = document.createElementNS(svg.namespaceURI, "style");
      style.textContent = "svg :is(circle,path,line,polyline,rect){pointer-events:visiblePainted!important}";
      svg.append(style);
      const stack = document.elementsFromPoint(centre.x, centre.y);
      style.remove();
      const index = stack.indexOf(dot);
      if (index <= 0) return;
      const shapes = [...svg.querySelectorAll("path,line,polyline,rect")];
      const covers = stack
        .slice(0, index)
        .map((el) => shapes.indexOf(el))
        .filter((i) => i >= 0);
      if (covers.length) {
        const x = Math.floor(centre.x) + scrollX,
          y = Math.floor(centre.y) + scrollY;
        const phase = fraction == null ? "at rest" : `at ${fraction * 100}%`;
        crossings.push({
          dotIndex,
          covers,
          x,
          y,
          time: svg.getCurrentTime(),
          phase,
          name: dot.id ? "circle#" + dot.id : "circle",
        });
      }
    };
    const motion = dot.querySelector("animateMotion");
    if (motion && motion.hasAttribute("dur")) {
      const svg = dot.ownerSVGElement,
        time = svg.getCurrentTime(),
        paused = svg.animationsPaused();
      svg.pauseAnimations();
      try {
        let start;
        try {
          start = motion.getStartTime();
        } catch {
          continue;
        } // unresolved event-based start
        const duration = motion.getSimpleDuration();
        if (!Number.isFinite(duration)) continue;
        for (const fraction of [0, 0.25, 0.5, 0.75]) {
          svg.setCurrentTime(Math.max(0, start + duration * fraction));
          inspectDot(fraction);
        }
      } finally {
        svg.setCurrentTime(time);
        if (!paused) svg.unpauseAnimations();
      }
    } else inspectDot();
  }
  const steps = [];
  if (initial)
    for (const script of document.querySelectorAll('script[type="application/json"][data-walk]')) {
      const list = JSON.parse(script.textContent);
      if (!Array.isArray(list) || !list.length) throw Error("data-walk needs a nonempty array of steps");
      steps.push(...list);
    }
  return { findings, steps, crossings, diagrams: dots.length };
}

// Hit order identifies candidate crossings, but a transparent or masked
// line should not fail. Compare the centre with and without that line.
async function inspectBoard(s, run, initial = false, resized = false) {
  const result = await run(inspect, initial, resized);
  for (const cross of result.crossings) {
    const previous = await run(({ dotIndex, covers, time }) => {
      const svg = document.querySelectorAll("svg circle[data-dot],svg circle:has(> animateMotion)")[dotIndex].ownerSVGElement;
      const prev = { time: svg.getCurrentTime(), paused: svg.animationsPaused() };
      svg.pauseAnimations();
      svg.setCurrentTime(time);
      svg.setAttribute("data-check-diagram", "");
      const shapes = svg.querySelectorAll("path,line,polyline,rect");
      for (const i of covers) shapes[i].setAttribute("data-check-crossing", "");
      return prev;
    }, cross);
    const capture = async () =>
      decodePng(
        Buffer.from(
          (await s("Page.captureScreenshot", { format: "png", clip: { x: cross.x, y: cross.y, width: 1, height: 1, scale: 1 } }))
            .data,
          "base64"
        )
      );
    try {
      const a = await capture();
      await run(() => {
        const st = document.createElement("style");
        st.id = "__check_crossing";
        st.textContent = "[data-check-crossing]{visibility:hidden!important}";
        document.head.append(st);
      });
      const b = await capture();
      if ([0, 1, 2].some((k) => Math.abs(a.px[k] - b.px[k]) > 5)) {
        const text = `${cross.name} is covered at its centre by a later line ${cross.phase}${resized ? " after resize" : ""}.`;
        result.findings.push({ rule: "diagram", key: text, text, where: "", y: cross.y });
      }
    } finally {
      await run((prev) => {
        document.getElementById("__check_crossing")?.remove();
        document.querySelectorAll("[data-check-crossing]").forEach((e) => e.removeAttribute("data-check-crossing"));
        const svg = document.querySelector("[data-check-diagram]");
        svg.removeAttribute("data-check-diagram");
        svg.setCurrentTime(prev.time);
        if (!prev.paused) svg.unpauseAnimations();
      }, previous);
    }
  }
  return result;
}

function stepInPage(step, before) {
  const { action, selector } = step;
  const visible = (el) => {
    if (!el?.checkVisibility({ opacityProperty: true, visibilityProperty: true })) return false;
    let { left, right, top, bottom } = el.getBoundingClientRect();
    for (let a = el.parentElement; a; a = a.parentElement) {
      const box = a.getBoundingClientRect(),
        style = getComputedStyle(a);
      if (style.overflowX !== "visible") {
        left = Math.max(left, box.left);
        right = Math.min(right, box.right);
      }
      if (style.overflowY !== "visible") {
        top = Math.max(top, box.top);
        bottom = Math.min(bottom, box.bottom);
      }
    }
    return right > left && bottom > top;
  };
  const rect = (el) => {
    const r = el.getBoundingClientRect();
    return [r.left + scrollX, r.top + scrollY, r.width, r.height];
  };
  const issues = [];
  const peer = step.independent && document.querySelector(step.independent);
  const peerState =
    peer && ["aria-selected", "aria-current", "aria-expanded", "aria-pressed", "aria-checked"].map((k) => peer.getAttribute(k));
  if (step.independent && !peer) issues.push(`missing independent target ${step.independent}`);
  const fills = step.slide && [...document.querySelectorAll(step.slide)].filter(visible).map(rect);
  const node = document.querySelector(selector);
  if (!before) {
    if (!visible(node) || node.closest("[inert], :disabled, [aria-disabled=true]"))
      return { issues: [`cannot ${action} ${selector}`] };
    node.scrollIntoView({ block: "nearest", behavior: "instant" });
    const anchor = step.steady && document.querySelector(step.steady);
    if (step.steady && !visible(anchor)) issues.push(`missing stationary control ${step.steady}`);
    const box = anchor && rect(anchor);
    const r = node.getBoundingClientRect();
    const dx = Math.min(2, r.width / 2),
      dy = Math.min(2, r.height / 2);
    const x = step.edge === "left" ? r.left + dx : step.edge === "right" ? r.right - dx : r.left + r.width / 2;
    const y = step.edge === "top" ? r.top + dy : step.edge === "bottom" ? r.bottom - dy : r.top + r.height / 2;
    const leaves = "a[href],button[type=submit],form button:not([type]),input[type=submit],input[type=image],input[type=file]";
    let destination;
    if (["pointer", "drag", "click"].includes(action) && node.closest(leaves)) throw Error("Use a local button in data-walk");
    if (action === "drag") {
      const target = document.querySelector(step.to);
      if (!visible(target) || target.closest(leaves + ",[inert],:disabled,[aria-disabled=true]"))
        issues.push(`cannot drag to ${step.to}`);
      else {
        const b = target.getBoundingClientRect();
        destination = { x: b.left + b.width / 2, y: b.top + b.height / 2 };
        if (!target.contains(document.elementFromPoint(destination.x, destination.y)))
          issues.push(`drag destination ${step.to} is covered or outside the viewport`);
      }
    }
    if (action !== "focus" && !node.contains(document.elementFromPoint(x, y)))
      issues.push(`${selector} is covered at its ${step.edge || "centre"}`);
    else if (action === "click") {
      node.click();
    } else if (action === "focus") node.focus();
    return { x, y, box, issues, peerState, fills, destination };
  }
  if (before.peerState && JSON.stringify(before.peerState) !== JSON.stringify(peerState))
    issues.push(`${selector} also fires or changes ${step.independent}`);
  if (step.slide && (before.fills?.length !== 1 || fills.length !== 1))
    issues.push(`expected one visible fill matching ${step.slide} before and after the switch`);
  else if (step.slide && step.mode === "normal") {
    const start = before.fills[0],
      end = fills[0];
    const axis = Math.abs(start[0] - end[0]) > Math.abs(start[1] - end[1]) ? 0 : 1;
    const delta = end[axis] - start[axis];
    if (!before.middle?.some((m) => (m[axis] - start[axis]) / delta > 0 && (m[axis] - start[axis]) / delta < 1))
      issues.push(`${step.slide} never travels between the two choices`);
  }
  if (action === "hover" && !node?.matches(":hover")) issues.push(`pointer did not reach ${selector}`);
  if (action === "focus" && document.activeElement !== node) issues.push(`focus did not reach ${selector}`);
  for (const [key, shown] of [
    ["expect", true],
    ["absent", false],
  ]) {
    if (step[key] && [...document.querySelectorAll(step[key])].some(visible) !== shown)
      issues.push(`expected ${step[key]} to be ${shown ? "visible" : "absent"}`);
  }
  if (before.box) {
    const anchor = document.querySelector(step.steady);
    if (!visible(anchor)) issues.push(`${step.steady} disappeared`);
    else {
      const shift = Math.max(...rect(anchor).map((n, i) => Math.abs(n - before.box[i])));
      if (shift > 0.5) issues.push(`${step.steady} shifted or resized by ${shift.toFixed(1)} px`);
    }
  }
  return { issues };
}

function evaluator(s) {
  return async function run(fn, ...args) {
    const expression = `(${fn.toString()})(...${JSON.stringify(args)})`;
    const reply = await s("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    if (reply.exceptionDetails)
      throw Error(`Board walk failed: ${reply.exceptionDetails.exception?.description || reply.exceptionDetails.text}`);
    return reply.result.value;
  };
}

// Bound the cost on large boards. A repeated row is one sample, not
// hundreds. Only exercise selectors actually present in the stylesheets.
function samples(menuOnly) {
  const selectors = new Set(),
    presses = new Set();
  function read(rules) {
    for (const rule of rules) {
      if (rule.selectorText?.match(/:(hover|focus|active)/)) {
        for (const part of rule.selectorText.split(",")) {
          if (/:(hover|focus|active)/.test(part)) {
            const selector = part.split(/:(hover|focus|active)/)[0].trim() || "*";
            selectors.add(selector);
            if (part.includes(":active")) presses.add(selector);
          }
        }
      }
      if (rule.cssRules) read(rule.cssRules);
    }
  }
  for (const sheet of document.styleSheets) {
    try {
      read(sheet.cssRules);
    } catch (e) {
      if (e.name !== "SecurityError") throw e;
    }
  }
  if (menuOnly) selectors.add("[role=menuitem],[role=option],[role=menu] button,[popover] button");
  else selectors.add("[data-row],[role=option],[role=treeitem]");
  const found = new Map(),
    activeNodes = new Set();
  for (const selector of presses) {
    try {
      for (const node of document.querySelectorAll(selector)) activeNodes.add(node);
    } catch {
      // A prefix ending inside :is() isn't a stand-alone selector.
    }
  }
  const product = "[data-frame], [data-mock], .phone, .device";
  const framed = [...document.querySelectorAll(product)].some((el) => el.getClientRects().length);
  for (const selector of selectors) {
    let nodes;
    try {
      nodes = document.querySelectorAll(selector);
    } catch {
      continue;
    }
    const peers = [...nodes].filter((e) => e.matches("[role=option],[role=treeitem],[role=menuitem],[data-row]"));
    const sample = new Set([peers[0], peers[Math.floor(peers.length / 2)], peers.at(-1)]);
    for (const node of nodes) {
      if (menuOnly && !node.closest("[role=menu],[role=listbox],[role=menuitem],[popover]")) continue;
      if (framed && !node.closest(product)) continue;
      if (
        !node.matches(
          "button,a[href],summary,[role=button],[role=option],[role=tab],[role=treeitem],[data-row],[role=menuitem]"
        ) ||
        node.closest("[inert], :disabled, [aria-disabled=true]")
      )
        continue;
      const r = node.getBoundingClientRect(),
        x = r.left + r.width / 2,
        y = r.top + r.height / 2;
      if (!r.width || !r.height || !node.contains(document.elementFromPoint(x, y))) continue;
      const key =
        menuOnly || sample.has(node)
          ? node
          : [selector, node.localName, node.className, getComputedStyle(node).backgroundColor, getComputedStyle(node).color].join(
              "|"
            );
      if (found.has(key)) continue;
      const path = [];
      for (let e = node; e; e = e.parentElement)
        path.unshift(`${e.localName}:nth-child(${1 + [...e.parentNode.children].indexOf(e)})`);
      found.set(key, {
        selector: path.join(">"),
        x,
        y,
        press: activeNodes.has(node),
        focus: node.tabIndex >= 0 && (sample.has(node) || !!node.closest("[role=menu],[role=listbox],[role=tree]")),
        name:
          node.localName +
          (node.id ? "#" + node.id : "") +
          ` "${(node.innerText || "").trim().replace(/\s+/g, " ").slice(0, 40)}"`,
      });
      if (!menuOnly && found.size === 6) return [...found.values()];
    }
  }
  return [...found.values()];
}

function hoverState(selector, action) {
  const e = document.querySelector(selector);
  if (!e) return null;
  if (action === "focus") e.focus({ preventScroll: true });
  if (action === "blur") e.blur();
  const s = getComputedStyle(e);
  const allowed = [];
  for (let a = e; a; a = a.parentElement)
    for (const part of (a.dataset.allow || "").split(";")) allowed.push(part.split(":")[0].trim());
  const animations = e.getAnimations();
  const tween = animations.some((a) => a.effect.getKeyframes().some((k) => k.backgroundColor != null || k.background != null));
  const fgTween = animations.some((a) => a.effect.getKeyframes().some((k) => k.color != null));
  for (const a of e.getAnimations({ subtree: true })) if (a instanceof CSSTransition) a.finish();
  const r = e.getBoundingClientRect();
  const box = [r.x, r.y, r.width, r.height];
  for (const child of e.querySelectorAll(":scope > span,:scope > svg")) {
    const b = child.getBoundingClientRect();
    box.push(b.left, b.top, b.width, b.height);
  }
  return {
    allowed,
    tween,
    fgTween,
    hover: e.matches(":hover"),
    focused: document.activeElement === e,
    bg: s.backgroundColor,
    fg: s.color,
    box,
  };
}

export async function openedAudit(s, audit) {
  const run = evaluator(s);
  const { findings } = await inspectBoard(s, run);
  findings.push(...(await run(contextChecks)));
  const menu = await run(() =>
    [...document.querySelectorAll("[role=menu],[role=listbox],[role=menuitem],[popover]")].some((e) =>
      e.checkVisibility({ opacityProperty: true, visibilityProperty: true })
    )
  );
  if (menu) {
    findings.push(...(await controlInk(s, run)));
    const state = await audit(true);
    findings.push(...state.findings.filter((f) => f.rule === "contrast"));
    await run(() => document.getElementById("__check_ui_hide")?.remove());
    findings.push(...(await hoverAudit(s, audit, true, state)).findings);
  }
  return findings;
}

// A programmatic focus alone misses handlers that distinguish pointer
// and keyboard use. Start Tab just before the field, without submitting.
async function searchAudit(s, run) {
  const fields = await run(() =>
    [...document.querySelectorAll("input[type=search], [role=search] input")]
      .map((e, index) => ({
        index,
        shadow: getComputedStyle(e).boxShadow,
        live:
          e.matches("input:not(:disabled)") &&
          !e.closest("[inert]") &&
          e.checkVisibility({ opacityProperty: true, visibilityProperty: true }),
      }))
      .filter((f) => f.live)
      .slice(0, 6)
  );
  const findings = [];
  for (const field of fields) {
    for (const via of ["click", "Tab"]) {
      const point = await run(
        (index, via) => {
          const e = document.querySelectorAll("input[type=search], [role=search] input")[index];
          if (!e?.matches("input:not(:disabled):is([type=search],[type=text],:not([type]))") || e.closest("[inert]")) return null;
          e.scrollIntoView({ block: "nearest", behavior: "instant" });
          const r = e.getBoundingClientRect(),
            x = r.left + r.width / 2,
            y = r.top + r.height / 2;
          if (document.elementFromPoint(x, y) !== e) return null;
          if (via === "Tab") {
            const start = document.createElement("span");
            start.tabIndex = -1;
            start.style.cssText = "position:fixed;width:0;height:0;pointer-events:none";
            e.before(start);
            start.focus({ preventScroll: true });
            start.remove();
          }
          return { x, y };
        },
        field.index,
        via
      );
      if (!point) continue;
      const crop = await searchCrop(s, run, field.index);
      if (via === "Tab") await sendKey(s, "Tab");
      else
        for (const type of ["mousePressed", "mouseReleased"])
          await s("Input.dispatchMouseEvent", { type, ...point, button: "left", clickCount: 1 });
      const rings = await run(contextChecks, { ...field, via });
      findings.push(...(rings.length ? rings : await searchRing(s, run, field.index, via, crop)));
      await run(() => document.activeElement?.blur?.());
    }
  }
  return { findings, tried: !!fields.length };
}

export async function hoverAudit(s, audit, menuOnly = false, openingState = null) {
  const run = evaluator(s),
    findings = [];
  const targets = await run(samples, menuOnly);
  const baseline = targets.length ? openingState ?? await audit(true) : null;
  const known = new Set(baseline?.findings.filter((f) => f.rule === "contrast").map((f) => f.key));
  if (targets.length) await run(() => document.getElementById("__check_ui_hide")?.remove());
  const context = new Set(targets.length ? (await run(contextChecks)).map((f) => f.rule + "|" + f.key) : []);
  const move = (x, y) => s("Input.dispatchMouseEvent", { type: "mouseMoved", x, y });
  const readState = async (action, name, selector) => {
    const tag = `${action.startsWith("midway") ? "" : "On "}${action} of ${name}: `;
    const rows = action === "hover" || action === "focus" ? await rowInk(s, run, selector) : [];
    for (const f of [...(await run(contextChecks)), ...(await controlInk(s, run, selector)), ...rows]) {
      if (!context.has(f.rule + "|" + f.key)) findings.push({ ...f, key: tag + f.key, text: tag + f.text });
    }
    const state = await audit(true);
    for (const f of state.findings.filter((f) => f.rule === "contrast" && !known.has(f.key)))
      findings.push({ ...f, key: tag + f.key, text: tag + f.text });
    await run(() => document.getElementById("__check_ui_hide")?.remove());
  };
  for (const { selector, x, y, name, focus, press } of targets) {
    for (const action of focus ? ["hover", "focus"] : ["hover"]) {
      const before = await run(hoverState, selector);
      if (!before) continue;
      if (action === "hover") await move(x, y);
      if (
        action === "hover" &&
        (await run(async (sel) => {
          const e = document.querySelector(sel);
          if (!e) return false;
          const transitions = e
            .getAnimations({ subtree: true })
            .filter(
              (a) => a instanceof CSSTransition && ["background-color", "color", "fill", "stroke"].includes(a.transitionProperty)
            );
          for (const a of transitions) {
            a.pause();
            const { delay, duration } = a.effect.getComputedTiming();
            a.currentTime = delay + duration / 2;
          }
          // A pending pause can still advance between the ink and blank crops.
          await Promise.allSettled(transitions.map(a => a.ready));
          if (transitions.length) await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
          return transitions.length > 0;
        }, selector))
      )
        await readState("midway through hover", name, selector);
      const after = await run(hoverState, selector, action);
      if (after && (action === "hover" ? after.hover : after.focused)) {
        const add = (rule, text) => {
          if (!after.allowed.includes(rule))
            findings.push({
              rule,
              text: `${name} ${text} on ${action}.`,
              key: selector + "|" + rule + "|" + text,
              where: "",
              y: Math.round(y),
            });
        };
        if (before.bg !== after.bg && !after.tween) add("pop", "changes its background in one frame");
        if (before.fg !== after.fg && !after.fgTween) add("pop", "changes its foreground in one frame");
        if (after.box.some((n, i) => Math.abs(n - before.box[i]) > 0.5)) add("state", "moves or resizes");
        await readState(action, name, selector);
        // Force only the CSS press state. A real release could submit a
        // form, remove a menu or follow a link before the next sample.
        if (press && action === "hover") {
          await s("DOM.enable");
          await s("CSS.enable");
          const { root } = await s("DOM.getDocument", { depth: 0 });
          const { nodeId } = await s("DOM.querySelector", { nodeId: root.nodeId, selector });
          if (nodeId) {
            await s("CSS.forcePseudoState", { nodeId, forcedPseudoClasses: ["active"] });
            try {
              await run(hoverState, selector);
              await readState("press", name, selector);
            } finally {
              await s("CSS.forcePseudoState", { nodeId, forcedPseudoClasses: [] });
            }
          }
        }
      }
      await move(-1, -1);
      await run(hoverState, selector, "blur");
    }
  }
  const search = await searchAudit(s, run);
  findings.push(...search.findings);
  return { findings, tried: !!targets.length || search.tried, samples: targets.length };
}

export async function walkAudit(s, result, audit, reload) {
  const run = evaluator(s);
  await run(() => document.getElementById("__check_ui_hide")?.remove());
  const { findings, steps, diagrams } = await inspectBoard(s, run, true);
  const plan = steps.map(parseStep);
  result.findings.push(...(await controlInk(s, run)), ...(await rowInk(s, run)));
  if (await run(() => !!document.querySelector("[data-centred],[data-baseline],[data-mask-once],[data-cap-gap]"))) {
    await run(() => document.getElementById("__check_ui_hide")?.remove());
    result.findings.push(...(await inkAudit(s, run)));
  }
  result.findings.push(...findings, ...(await run(contextChecks)));
  if (diagrams) {
    const size = await run(() => ({
      width: innerWidth,
      height: innerHeight,
      deviceScaleFactor: devicePixelRatio,
      mobile: false,
    }));
    try {
      await s("Emulation.setDeviceMetricsOverride", { ...size, width: size.width > 600 ? size.width - 80 : size.width + 32 });
      await run(() => new Promise((resolve) => requestAnimationFrame(() => requestAnimationFrame(() => resolve(true)))));
      result.findings.push(...(await inspectBoard(s, run, false, true)).findings.filter((f) => f.rule === "diagram"));
    } finally {
      await s("Emulation.setDeviceMetricsOverride", size);
      await reload("reduce");
    }
  }
  result.walkSteps = steps.length;
  if (!steps.length) return;
  const seen = new Set(result.findings.map((f) => f.rule + "|" + f.key));
  for (const mode of ["reduced", "normal"]) {
    if (mode === "normal") {
      await reload("no-preference");
      await s("Animation.setPlaybackRate", { playbackRate: 1 });
    }
    const saved = Object.create(null);
    const snapshots = new Map();
    for (const [index, spec] of plan.entries()) {
      const { action, selector } = spec;
      const step = { ...spec, mode };
      await run(() => document.getElementById("__check_ui_hide")?.remove());
      const compare = step.still && mode === "normal";
      const slide = step.slide && mode === "normal";
      if (compare || slide) await s("Animation.setPlaybackRate", { playbackRate: 0 });
      const initialInk = slide ? await slideInk(s, run, step.slide, "start") : [];
      const before = await run(stepInPage, step);
      const prefix = `Step ${index + 1} ${mode} (${action} ${selector})`;
      if (!before.issues.length && step.via) {
        before.issues.push(...(await reverse(s, run, step)));
      } else if (!before.issues.length && ["pointer", "drag"].includes(action)) {
        const held = async () => {
          for (const f of await controlInk(s, run, selector, true)) {
            result.findings.push({ ...f, key: prefix + "|press|" + f.key, text: `${prefix} on press: ${f.text}` });
          }
        };
        before.issues.push(...(await sendPointer(s, run, step, before, action === "pointer" ? held : null)));
      } else if (!before.issues.length && !["click", "focus", "hover"].includes(action)) {
        const extra = await run(act, step, action, selector);
        before.issues.push(...extra.issues);
        if (action === "key" && !before.issues.length) await sendKey(s, step.key);
      }
      if (step.hover && !before.issues.length)
        await s("Input.dispatchMouseEvent", { type: "mouseMoved", x: before.x, y: before.y });
      if ((step.steady || step.slide) && !before.issues.length) {
        const sample = await run(
          (step, box) => {
            const issues = [],
              middle = [];
            const live = document
              .getAnimations()
              .filter(
                (a) =>
                  a.playState === "running" && a.effect && Number.isFinite(a.effect.getComputedTiming().endTime) && a.playbackRate
              );
            for (const fraction of [0.25, 0.5, 0.75]) {
              for (const a of live) a.currentTime = a.effect.getComputedTiming().endTime * fraction;
              if (step.slide) {
                const fills = [...document.querySelectorAll(step.slide)].filter((e) =>
                  e.checkVisibility({ opacityProperty: true, visibilityProperty: true })
                );
                if (fills.length > 1) issues.push(`two or more fills visible at once for ${step.slide}`);
                if (!fills.length) issues.push(`missing ${step.slide} during transition`);
                if (fills.length === 1) {
                  const r = fills[0].getBoundingClientRect();
                  middle.push([r.left + scrollX, r.top + scrollY]);
                }
              }
              const anchor = box && document.querySelector(step.steady);
              if (anchor) {
                const r = anchor.getBoundingClientRect();
                if ([r.left + scrollX, r.top + scrollY, r.width, r.height].some((v, i) => Math.abs(v - box[i]) > 0.5))
                  issues.push(`${step.steady} moved mid-transition`);
              }
            }
            return { middle, issues: [...new Set(issues)] };
          },
          step,
          before.box
        );
        before.middle = sample.middle;
        before.issues.push(...sample.issues);
        if (slide && sample.middle.length === 3) {
          await run(() => {
            for (const a of document.getAnimations()) {
              const end = a.effect?.getComputedTiming().endTime;
              if (a.playState === "running" && Number.isFinite(end) && a.playbackRate) a.currentTime = end / 2;
            }
          });
          before.issues.push(...(await slideInk(s, run, step.slide, "middle")));
        }
      }
      const crops = compare && (await beforeCleanup(s, run, step.still));
      await run(async () => {
        // The board clock is frozen for stills. Advance finite transitions
        // through their callbacks without starting the decorative loops.
        const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));
        for (let pass = 0; pass < 6; pass++) {
          await frame();
          const live = document
            .getAnimations()
            .filter(
              (a) => a.playState === "running" && Number.isFinite(a.effect?.getComputedTiming().endTime) && a.playbackRate !== 0
            );
          if (!live.length) break;
          for (const a of live) a.finish();
        }
        await frame();
      });
      const after = await run(stepInPage, step, before);
      if (step.lastTones) {
        const final = await run(fillTones, step.fade);
        for (const [i, sel] of step.fade.entries()) {
          const last = step.lastTones[i];
          if (!last || !final[i] || last.some((v, k) => Math.abs(v - final[i][k]) > 3))
            after.issues.push(`cleanup changes the fill of ${sel}. Keep the final tone after removing animation styles.`);
        }
      }
      if (slide) after.issues.push(...initialInk, ...(await slideInk(s, run, step.slide, "end")));
      if (step.snapshot || step.matchesSnapshot) after.issues.push(...(await snapshotAudit(s, run, step, snapshots)));
      if (compare) {
        after.issues.push(...(await afterCleanup(s, run, step.still, crops)));
      }
      if (compare || slide) await s("Animation.setPlaybackRate", { playbackRate: 1 });
      if (step.scroll && step.inset != null) after.issues.push(...(await scrollInk(s, run, selector, step.inset)));
      const checked = await run(verify, step, saved);
      Object.assign(saved, checked.memory);
      if (step.paint)
        for (const f of await artworkAudit(s, step.paint))
          result.findings.push({ ...f, key: prefix + f.key, text: `${prefix}: ${f.text}` });
      for (const text of [...before.issues, ...after.issues, ...checked.issues])
        result.findings.push({
          rule: "walk",
          text: `${prefix}: ${text.replace(/\.$/, "")}.`,
          key: prefix + text,
          where: "",
          y: Math.round(before.y || 0),
        });
      const rendered = [...(await controlInk(s, run, null, !!step.fill || !!step.hover)), ...(await rowInk(s, run))];
      const next = await audit();
      result.measured.contrastMeasured += next.measured.contrastMeasured;
      result.measured.contrastSkipped += next.measured.contrastSkipped;
      for (const f of [...next.findings, ...rendered, ...(await inspectBoard(s, run)).findings, ...(await run(contextChecks))]) {
        const key = f.rule + "|" + f.key;
        if (seen.has(key)) continue;
        seen.add(key);
        result.findings.push({ ...f, text: `${prefix}: ${f.text}` });
      }
    }
    if (steps.some((step) => step.hover)) await s("Input.dispatchMouseEvent", { type: "mouseMoved", x: -1, y: -1 });
  }
  await reload("reduce");
}
