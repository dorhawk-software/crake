// Validate the full script before performing its first action.
export function parseStep(spec, index) {
  const invalid = (why) => {
    throw Error(`Invalid data-walk step ${index + 1}: ${why}`);
  };
  const object = (v) => v && typeof v === "object" && !Array.isArray(v);
  const string = (v) => typeof v === "string" && v.trim().length > 0;
  const list = (v, n = 1) => Array.isArray(v) && v.length >= n && v.every(string);
  const map = (v, valid) => object(v) && Object.keys(v).length && Object.entries(v).every(([k, x]) => string(k) && valid(x));
  const integer = (v) => Number.isSafeInteger(v) && v >= 0;
  const actions = {
    click: [],
    pointer: ["edge"],
    drag: ["to"],
    focus: [],
    hover: [],
    fill: ["value", "caret"],
    select: ["value"],
    key: ["target", "current"],
    rapid: ["via", "follow", "rigid", "submit"],
    scroll: ["to", "inset"],
    copy: ["source", "success", "outcome", "change", "panel", "reset", "selected"],
  };
  if (!object(spec)) invalid("expected an object");
  const picked = Object.keys(actions).filter((k) => Object.hasOwn(spec, k));
  if (picked.length !== 1) invalid("choose exactly one action");
  const action = picked[0];
  const keys = [
    "expect",
    "absent",
    "steady",
    "inView",
    "unclipped",
    "actualSize",
    "disabled",
    "focused",
    "stopped",
    "slide",
    "independent",
    "still",
    "snapshot",
    "matchesSnapshot",
  ];
  for (const [k, v] of Object.entries(spec)) {
    let ok;
    if (k === "current" && action === "key") ok = typeof v === "boolean";
    else if (k === "fade" && action === "rapid") ok = !!spec.via && list(v, 2);
    else if (k === "travel" && action === "rapid") ok = !!spec.via && string(v);
    else if (k === "during" && action === "rapid") {
      const allowed = ["unclipped", "count", "text", "values", "attributes", "same", "focused", "inView", "exclude"];
      ok =
        spec.via &&
        Array.isArray(v) &&
        v.length === spec.rapid?.length &&
        v.every((frame) => {
          if (!object(frame) || !Object.keys(frame).some((key) => allowed.includes(key))) return false;
          const extra = frame.fill ? ["fill", "value"] : frame.hover ? ["hover"] : [];
          if (!Object.keys(frame).every((key) => allowed.includes(key) || extra.includes(key))) return false;
          parseStep(extra.length ? frame : { focus: "body", ...frame }, index);
          return true;
        });
    } else if (k === "via" && action === "rapid") ok = ["keyboard", "pointer"].includes(v);
    else if (k === "edge" && action === "pointer") ok = ["left", "right", "top", "bottom"].includes(v);
    else if (k === "rapid" || ["align", "same"].includes(k)) ok = list(v, 2);
    else if (["paint", "restore"].includes(k)) ok = list(v);
    else if (k === "lines") ok = map(v, (x) => integer(x) || string(x));
    else if (k === "count") ok = map(v, integer);
    else if (k === "separate") ok = string(v);
    else if (["text", "values"].includes(k)) ok = map(v, (x) => typeof x === "string");
    else if (k === "remember") ok = map(v, string);
    else if (k === "attributes") ok = map(v, (x) => map(x, (s) => s === null || typeof s === "string"));
    else if (k === "exclude" || k === "order") ok = map(v, (x) => list(x, k === "order" ? 0 : 1));
    else if (k === action || keys.includes(k)) ok = string(v);
    else if (actions[action].includes(k))
      ok = ["caret", "inset"].includes(k) ? integer(v) : k === "value" ? typeof v === "string" : string(v);
    if (!ok) invalid(`check ${k} for ${action}; see guides/how-it-works.md`);
  }
  if (action === "key" && !string(spec.target)) invalid("key needs target");
  if (action === "drag" && !string(spec.to)) invalid("drag needs a destination selector in to");
  if ((spec.follow || spec.rigid || spec.submit) && !spec.via) invalid("use via: pointer or keyboard for a sampled reversal");
  if (["fill", "select"].includes(action) && typeof spec.value !== "string") invalid(`${action} needs value`);
  if (action === "scroll" && !["start", "middle", "end"].includes(spec.to)) invalid("scroll needs to: start, middle or end");
  if (action === "copy" && (!string(spec.source) || !string(spec.success) || !["resolve", "reject"].includes(spec.outcome)))
    invalid("copy needs source, success and outcome");
  const selector = action === "rapid" ? spec.rapid[0] : action === "key" ? spec.target : spec[action];
  return { ...spec, action, selector };
}

// These functions run in the board's isolated tab. Return plain data:
// comparisons must survive a component replacing its DOM on each press.
export async function act(step, action, selector) {
  const issues = [];
  const node = document.querySelector(selector);
  const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));
  const usable = (e) =>
    e?.checkVisibility({ opacityProperty: true, visibilityProperty: true }) &&
    !e.closest("[inert],:disabled,[aria-disabled=true]");
  const local = (e) =>
    !e.closest("a[href],button[type=submit],form button:not([type]),input[type=submit],input[type=image],input[type=file]");
  if (!usable(node)) return { issues: [`cannot ${action} ${selector}`] };
  if (action === "fill") {
    if (!node.matches("input:not([type=file]),textarea") || typeof step.value !== "string")
      throw Error("fill needs a field and a string value");
    node.focus();
    node.value = step.value;
    if (step.caret != null) node.setSelectionRange(step.caret, step.caret);
    node.dispatchEvent(new InputEvent("input", { bubbles: true, inputType: "insertText", data: step.value }));
  } else if (action === "select") {
    if (!node.matches("select") || ![...node.options].some((o) => !o.disabled && o.value === step.value))
      return { issues: [`cannot choose that value at ${selector}`] };
    node.value = step.value;
    for (const type of ["input", "change"]) node.dispatchEvent(new Event(type, { bubbles: true }));
  } else if (action === "key") {
    if (step.current && document.activeElement !== node) return { issues: [`lost keyboard focus at ${selector}`] };
    if (!step.current) node.focus();
    if (document.activeElement !== node) issues.push(`cannot focus ${selector}`);
  } else if (action === "scroll") {
    if (!["start", "middle", "end"].includes(step.to)) throw Error("scroll needs to: start, middle or end");
    node.scrollTo({
      top: (node.scrollHeight - node.clientHeight) * { start: 0, middle: 0.5, end: 1 }[step.to],
      behavior: "instant",
    });
  } else if (action === "rapid") {
    for (const target of step.rapid) {
      const e = document.querySelector(target);
      if (!usable(e) || !local(e)) {
        issues.push(`cannot press ${target} during reversal`);
        break;
      }
      e.click();
      await frame();
    }
  } else if (action === "copy") {
    if (!local(node) || !["resolve", "reject"].includes(step.outcome) || !step.success || !step.source)
      throw Error("copy needs a local action, source, success label and outcome (resolve or reject)");
    const source = document.querySelector(step.source);
    if (!source) return { issues: [`missing preview ${step.source}`] };
    const expected = source.value ?? source.innerText;
    const writes = [],
      pending = [];
    const saved = navigator.clipboard.writeText;
    const box = (sel) => {
      const r = document.querySelector(sel)?.getBoundingClientRect();
      if (!r) return null;
      return [r.left, r.top, r.width, r.height];
    };
    const label = () => document.querySelector(selector)?.innerText.trim();
    const initial = label();
    const before = [selector, step.panel].filter(Boolean).map((sel) => [sel, box(sel)]);
    const check = () => {
      for (const [sel, start] of before) {
        const now = box(sel);
        if (!start || !now || now.some((n, i) => Math.abs(n - start[i]) > 0.5))
          issues.push(`${sel} moved or resized during copy`);
      }
    };
    navigator.clipboard.writeText = (text) =>
      new Promise((resolve, reject) => {
        writes.push(text);
        pending.push(() => (step.outcome === "resolve" ? resolve() : reject(new DOMException("Denied", "NotAllowedError"))));
      });
    try {
      node.click();
      await frame();
      check();
      document.querySelector(selector)?.click();
      await frame();
      check();
      if (label() === step.success) issues.push("confirmed before the clipboard write finished");
      if (writes.length !== 1) issues.push(`expected one write, saw ${writes.length} writes`);
      if (writes[0] !== expected) issues.push(`clipboard differs from preview ${step.source}`);
      if (step.change) {
        const change = document.querySelector(step.change);
        if (!usable(change) || !local(change)) throw Error("copy change needs a local preview control");
        change.click();
      }
      pending.forEach((end) => end());
      await frame();
      check();
      const ok = step.outcome === "resolve" && !step.change;
      if ((label() === step.success) !== ok) issues.push(`wrong confirmation after ${step.outcome} of ${selector}`);
      if (step.selected) {
        const field = document.querySelector(step.selected);
        const selection = window.getSelection();
        const full = field?.matches("textarea,input")
          ? document.activeElement === field && field.selectionStart === 0 && field.selectionEnd === field.value.length
          : field &&
            selection.rangeCount &&
            field.contains(selection.getRangeAt(0).commonAncestorContainer) &&
            selection.toString() === field.innerText;
        if (!full || !expected) issues.push(`preview not selected at ${step.selected}; select all text for manual copy`);
      }
      if (step.reset) {
        const reset = document.querySelector(step.reset);
        if (!usable(reset) || !local(reset)) throw Error("reset needs a local clock control");
        reset.click();
        await frame();
        check();
        if (label() !== initial) issues.push(`reset failed at ${selector}; restore the original label`);
      }
    } finally {
      navigator.clipboard.writeText = saved;
    }
  }
  return { issues };
}

export function verify(step, saved) {
  const issues = [],
    memory = {};
  const find = (sel) => {
    const e = document.querySelector(sel);
    if (!e) issues.push(`missing ${sel}`);
    return e;
  };
  const visible = (e) => e.checkVisibility({ opacityProperty: true, visibilityProperty: true });
  const id = (e) => e?.getAttribute("data-id") || e?.id;
  const state = (e) => ({
    value: e.value,
    caret: [e.selectionStart, e.selectionEnd],
    focus: document.activeElement === e,
    scroll: [e.scrollLeft, e.scrollTop],
    order: [...e.children].map(id),
  });
  for (const [key, selector] of Object.entries(step.remember || {})) {
    const e = find(selector);
    if (e) memory[key] = { selector, ...state(e) };
  }
  for (const key of step.restore || []) {
    const old = saved[key];
    if (!old) {
      issues.push(`no saved ${key}`);
      continue;
    }
    const e = find(old.selector);
    if (!e) continue;
    const now = state(e);
    if (old.value !== now.value) issues.push(`lost ${key} value at ${old.selector}`);
    for (const prop of ["caret", "focus", "scroll", "order"]) {
      if (JSON.stringify(old[prop]) !== JSON.stringify(now[prop])) issues.push(`wrong ${prop} on return to ${old.selector}`);
    }
  }
  if (step.actualSize) {
    const controls = [...document.querySelectorAll(step.actualSize)].filter(visible);
    if (!controls.length) issues.push(`no visible controls for actual size at ${step.actualSize}`);
    for (const e of controls) {
      const r = e.getBoundingClientRect();
      if (!r.width || !r.height || Math.abs(r.width - e.offsetWidth) > 0.51 || Math.abs(r.height - e.offsetHeight) > 0.51) {
        issues.push(
          `expected actual size at ${step.actualSize}: ${r.width.toFixed(1)} × ${r.height.toFixed(1)} px drawn for ${
            e.offsetWidth
          } × ${e.offsetHeight} px. Open the unscaled view before measuring.`
        );
        break;
      }
    }
  }
  if (step.unclipped) {
    const e = find(step.unclipped);
    if (e) {
      const range = document.createRange();
      range.selectNodeContents(e);
      const boxes = [...range.getClientRects()].filter((r) => r.width && r.height);
      const clipped = () => {
        for (let a = e; a; a = a.parentElement) {
          const s = getComputedStyle(a);
          if (s.overflowX === "visible" && s.overflowY === "visible") continue;
          const r = a.getBoundingClientRect();
          const sx = r.width / (a.offsetWidth || 1),
            sy = r.height / (a.offsetHeight || 1);
          const x = r.left + a.clientLeft * sx,
            y = r.top + a.clientTop * sy;
          if (
            boxes.some(
              (b) =>
                (s.overflowX !== "visible" && (b.left < x - 0.5 || b.right > x + a.clientWidth * sx + 0.5)) ||
                (s.overflowY !== "visible" && (b.top < y - 0.5 || b.bottom > y + a.clientHeight * sy + 0.5))
            )
          )
            return true;
        }
        return false;
      };
      if (!visible(e) || !boxes.length || clipped())
        issues.push(`clipped or hidden content at ${step.unclipped}; keep the entire line inside the fold`);
    }
  }
  if (step.inView) {
    const e = find(step.inView);
    if (e) {
      const r = e.getBoundingClientRect();
      const exposed = (y) => document.elementsFromPoint(r.left + r.width / 2, y).some((n, i) => !i && e.contains(n));
      if (!visible(e) || r.left < 0 || r.right > innerWidth || !exposed(r.top + 1) || !exposed(r.bottom - 1))
        issues.push(`outside the visible area or covered: ${step.inView}`);
    }
  }
  if (step.same) {
    const expected = id(find(step.same[0]));
    for (const sel of step.same.slice(1))
      if (!expected || id(find(sel)) !== expected) issues.push(`wrong identity at ${sel}; match data-id with ${step.same[0]}`);
  }
  if (step.align) {
    const boxes = step.align.map((sel) => find(sel)?.getBoundingClientRect()).filter(Boolean);
    if (boxes.some((r) => Math.abs(r.left - boxes[0].left) > 0.5 || Math.abs(r.right - boxes[0].right) > 0.5))
      issues.push(`not aligned on both sides: ${step.align.join(", ")}`);
  }
  if (step.separate) {
    const nodes = [...document.querySelectorAll(step.separate)];
    if (nodes.length < 2) issues.push(`need at least two distinct marks at ${step.separate}`);
    const boxes = nodes.map((e) => e.getBoundingClientRect());
    for (const [i, r] of boxes.entries()) {
      if (
        !visible(nodes[i]) ||
        !r.width ||
        !r.height ||
        r.top < 0 ||
        r.bottom > innerHeight ||
        r.left < 0 ||
        r.right > innerWidth ||
        !nodes[i].contains(document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2))
      ) {
        issues.push(`mark ${i + 1} is hidden or unreachable at ${step.separate}`);
      }
      const peer = boxes.findIndex(
        (b, j) =>
          j < i &&
          Math.min(b.right, r.right) - Math.max(b.left, r.left) > 0.5 &&
          Math.min(b.bottom, r.bottom) - Math.max(b.top, r.top) > 0.5
      );
      if (peer >= 0) {
        issues.push(`marks ${peer + 1} and ${i + 1} overlap at ${step.separate}; spread the targets when zooming`);
        break;
      }
    }
  }
  for (const [sel, attrs] of Object.entries(step.attributes || {})) {
    const e = find(sel);
    for (const [attr, want] of Object.entries(attrs)) if (e?.getAttribute(attr) !== want) issues.push(`wrong ${attr} at ${sel}`);
  }
  for (const [sel, order] of Object.entries(step.order || {})) {
    const e = find(sel);
    if (e && JSON.stringify(state(e).order) !== JSON.stringify(order)) issues.push(`wrong order at ${sel}`);
  }
  for (const [sel, terms] of Object.entries(step.exclude || {})) {
    const e = find(sel);
    if (!e) continue;
    const labels = [e, ...e.querySelectorAll("[title],[aria-label],[alt],[placeholder],input,textarea")];
    const text = [
      e.innerText,
      ...labels
        .filter(visible)
        .flatMap((node) => [node.value, ...["title", "aria-label", "alt", "placeholder"].map((attr) => node.getAttribute(attr))]),
    ].join("\n");
    if (terms.some((t) => text.includes(t)))
      issues.push(`exposed an excluded term in ${sel}; reset private details on each open`);
  }
  for (const key of ["text", "values", "count", "lines"]) {
    for (const [sel, want] of Object.entries(step[key] || {})) {
      const actual =
        key === "count"
          ? document.querySelectorAll(sel).length
          : key === "lines"
          ? find(sel)
              ?.innerText.split(/\r?\n/)
              .filter((s) => s.trim()).length
          : key === "text"
          ? find(sel)?.innerText?.trim()
          : find(sel)?.value;
      if (key === "lines" && typeof want === "string") {
        const total = document.querySelectorAll(want).length;
        if (!total || actual !== total)
          issues.push(`wrong line count in ${sel}: ${actual} lines for ${total} entries at ${want}; include folded matches`);
      } else if (actual !== want) issues.push(`wrong ${key === "values" ? "value" : key} at ${sel}`);
    }
  }
  if (step.disabled && !find(step.disabled)?.matches(":disabled,[aria-disabled=true]"))
    issues.push(`${step.disabled} not disabled`);
  if (step.focused && document.activeElement !== find(step.focused)) issues.push(`wrong focus at ${step.focused}`);
  if (
    step.stopped &&
    find(step.stopped)
      ?.getAnimations({ subtree: true })
      .some((a) => a.playState === "running")
  )
    issues.push(`${step.stopped} still moving`);
  return { issues, memory };
}

// A browser pointer sequence also exercises hit testing, capture and
// pointerdown handlers, unlike the intentional DOM activation in click.
export async function sendPointer(s, run, step, { x, y, destination }, whileDown) {
  const dispatch = (type, buttons, point) =>
    s("Input.dispatchMouseEvent", { type, ...point, buttons, button: "left", clickCount: type === "mouseMoved" ? 0 : 1 });
  let point = { x, y };
  await dispatch("mouseMoved", 0, point);
  const reached = await run(
    (sel, x, y) => document.querySelector(sel)?.contains(document.elementFromPoint(x, y)),
    step.selector,
    x,
    y
  );
  if (!reached) return [`${step.selector} moved away or was covered on hover`];
  await dispatch("mousePressed", 1, point);
  try {
    if (whileDown) await whileDown();
    if (destination) {
      for (let i = 1; i <= 8; i++) {
        point = { x: x + ((destination.x - x) * i) / 8, y: y + ((destination.y - y) * i) / 8 };
        await dispatch("mouseMoved", 1, point);
      }
    }
  } finally {
    await dispatch("mouseReleased", 0, point);
  }
  return [];
}

// Hold the animation clock while dispatching real input. Seek halfway
// before the next press, never finish the outgoing fold on its behalf.
export function fillTones(selectors) {
  const ctx = new OffscreenCanvas(1, 1).getContext("2d", { willReadFrequently: true });
  return selectors.map((sel) => {
    const e = document.querySelector(sel);
    if (!e?.checkVisibility({ visibilityProperty: true })) return null;
    ctx.clearRect(0, 0, 1, 1);
    ctx.fillStyle = getComputedStyle(e).backgroundColor;
    ctx.fillRect(0, 0, 1, 1);
    const [r, g, b, a] = ctx.getImageData(0, 0, 1, 1).data;
    return [(r * a) / 255, (g * a) / 255, (b * a) / 255, a];
  });
}

export async function reverse(s, run, step) {
  const issues = new Set();
  const sample = async (seek) =>
    run(
      (step, seek) => {
        const box = (sel) => {
          if (!sel) return null;
          const e = document.querySelector(sel);
          if (!e?.checkVisibility({ opacityProperty: true, visibilityProperty: true })) return null;
          const r = e.getBoundingClientRect();
          return [r.left + scrollX, r.top + scrollY, r.width, r.height];
        };
        const live = document
          .getAnimations()
          .filter((a) => a.playState === "running" && a.playbackRate && Number.isFinite(a.effect?.getComputedTiming().endTime));
        if (seek)
          for (const a of live) {
            const end = a.effect.getComputedTiming().endTime;
            a.currentTime = seek === "last" ? Math.max(0, end - 0.1) : (end + (a.currentTime || 0)) / 2;
          }
        const track =
          step.travel &&
          [...document.querySelectorAll(step.travel)].filter((e) =>
            e.checkVisibility({ opacityProperty: true, visibilityProperty: true })
          );
        return {
          travel: track?.length === 1 ? box(step.travel) : null,
          follow: box(step.follow),
          steady: box(step.steady),
          rigid: box(step.rigid),
          live: live.length,
        };
      },
      step,
      seek
    );
  const initial = await sample(false);
  const differs = (a, b, from = 0) => !a || !b || a.some((v, i) => i >= from && Math.abs(v - b[i]) > 0.5);
  const inspect = (frame) => {
    if (step.rigid && differs(initial.rigid, frame.rigid, 2))
      issues.add(`stretched or missing ${step.rigid}; clip the list instead of scaling its contents`);
    if (step.steady && differs(initial.steady, frame.steady)) issues.add(`${step.steady} moved during ${step.via} reversal`);
  };
  const motion = step.mode === "normal";
  if (motion) await s("Animation.setPlaybackRate", { playbackRate: 0 });
  try {
    for (const [index, selector] of step.rapid.entries()) {
      const point = await run(
        (sel, via) => {
          const e = document.querySelector(sel);
          if (
            !e?.checkVisibility({ opacityProperty: true, visibilityProperty: true }) ||
            e.closest(
              "[inert],:disabled,[aria-disabled=true],a[href],form button:not([type]),button[type=submit],input[type=file],input[type=submit],input[type=image]"
            )
          )
            return null;
          if (via === "keyboard") {
            e.focus({ preventScroll: true });
            if (document.activeElement !== e) return null;
          }
          const r = e.getBoundingClientRect();
          return { x: r.left + r.width / 2, y: r.top + r.height / 2, centre: r.left + r.width / 2 + scrollX };
        },
        selector,
        step.via
      );
      if (!point) return [`cannot activate ${selector} during ${step.via} reversal`];
      const before = await sample(false);
      const tones = motion && step.fade && (await run(fillTones, step.fade));
      if (step.via === "keyboard") await sendKey(s, "Enter");
      else for (const issue of await sendPointer(s, run, { selector }, point)) issues.add(issue);
      const after = await sample(false);
      const pressed = tones && (await run(fillTones, step.fade));
      inspect(after);
      if (motion && step.follow) {
        if (!after.live) issues.add(`no finite animation to reverse for ${step.follow}`);
        if (differs(before.follow, after.follow))
          issues.add(`${step.via} reversal jumps at ${step.follow}; start at the current frame`);
      }
      if (motion) {
        const middle = await sample(true);
        inspect(middle);
        if (step.travel) {
          const centre = (box) => (box ? box[0] + box[2] / 2 : NaN);
          const start = centre(before.travel),
            mid = centre(middle.travel);
          const progress = (mid - start) / (point.centre - start);
          if (differs(before.travel, after.travel) || !(progress > 0 && progress < 1))
            issues.add(
              `expected continuous horizontal travel of ${step.travel} toward ${selector}; move one fill from its current position`
            );
        }
        if (tones) {
          const current = await run(fillTones, step.fade);
          for (const [i, sel] of step.fade.entries()) {
            if (!tones[i] || !pressed[i] || !current[i]) issues.add(`missing highlight surface ${sel}`);
            else if (differs(tones[i], pressed[i])) issues.add(`on press ${selector}, ${sel} changes fill in one frame`);
            else if (!differs(tones[i], current[i]))
              issues.add(`midway through ${selector}, ${sel} still has its old fill. Begin fading on press.`);
          }
        }
        if (step.follow && !differs(after.follow, middle.follow)) issues.add(`${step.follow} did not move through the fold`);
      }
      if (step.during) {
        const frame = step.during[index];
        if (frame.fill) {
          const result = await run(act, frame, "fill", frame.fill);
          for (const issue of result.issues) issues.add(issue);
        } else if (frame.hover) {
          const point = await run((sel) => {
            const e = document.querySelector(sel),
              r = e?.getBoundingClientRect();
            if (!r) return null;
            const x = r.left + r.width / 2,
              y = r.top + r.height / 2;
            return e.contains(document.elementFromPoint(x, y)) ? { x, y } : null;
          }, frame.hover);
          if (point) await s("Input.dispatchMouseEvent", { type: "mouseMoved", ...point });
          else issues.add(`cannot hover ${frame.hover} during reversal`);
        }
        const checks = await run(verify, frame, {});
        for (const issue of checks.issues)
          issues.add(`${motion ? "midway" : "after"} press ${index + 1} (${selector}): ${issue}`);
      }
    }
    if (step.submit) {
      const result = await run(act, { rapid: [step.submit] }, "rapid", step.submit);
      for (const issue of result.issues) issues.add(issue);
    }
    if (motion && step.fade) {
      await sample("last");
      step.lastTones = await run(fillTones, step.fade);
    }
  } finally {
    if (motion) await s("Animation.setPlaybackRate", { playbackRate: 1 });
  }
  return [...issues];
}

export async function sendKey(s, key) {
  const codes = {
    Enter: 13,
    Tab: 9,
    Escape: 27,
    ArrowLeft: 37,
    ArrowUp: 38,
    ArrowRight: 39,
    ArrowDown: 40,
    Home: 36,
    End: 35,
    Space: 32,
  };
  if (!Object.hasOwn(codes, key)) throw Error(`Unsupported walk key ${key}`);
  const press = { key: key === "Space" ? " " : key, code: key, windowsVirtualKeyCode: codes[key] };
  await s("Input.dispatchKeyEvent", { ...press, type: "keyDown", text: key === "Enter" ? "\r" : key === "Space" ? " " : "" });
  await s("Input.dispatchKeyEvent", { ...press, type: "keyUp" });
}
