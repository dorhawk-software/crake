// Separate from the one-shot pop sample: a checked value should commit
// immediately, even when the knob and its track are still moving.
export const cycleSelector =
  "input[type=checkbox],[role=switch],[role=checkbox],summary,[aria-expanded]:not([aria-haspopup])";

function discover(selector) {
  return [...document.querySelectorAll(selector)].map((e, index) => {
    const fold = e.matches("summary,[aria-expanded]");
    const kind = fold ? "fold" : e.role === "switch" ? "switch" : "checkbox";
    const name = e.localName + (e.id ? "#" + e.id : ` ${e.ariaLabel || e.innerText.trim().slice(0, 32) || index}`);
    const family = [kind, e.localName, e.className, e.id, String(e.onclick), Object.keys(e.dataset).sort()].join("|");
    const skip =
      e.closest("a[href],[inert],[aria-disabled=true],:disabled") ||
      (e.type === "submit" && e.form) ||
      !e.checkVisibility({ opacityProperty: true, visibilityProperty: true }) ||
      !e.getClientRects().length ||
      e.closest('[data-allow*="lifecycle:"]');
    return { index, kind, name, family, skip: !!skip, y: Math.round(e.getBoundingClientRect().top + scrollY) };
  });
}

// Re-query after each press; a framework may replace either element.
async function sample(selector, item, phase) {
  const e = document.querySelectorAll(selector)[item.index];
  if (!e || (item.id && e.id !== item.id)) return null;
  const row = e.parentElement.closest("[data-row],[role=row],[role=listitem],li,.row,.tunnel");
  const details = e.closest("details");
  const panel =
    document.getElementById(e.getAttribute("aria-controls")) ||
    (e.matches("summary")
      ? details
      : e.nextElementSibling?.matches("section,[role=region],ul,ol")
      ? e.nextElementSibling
      : null);
  const fold = item.kind === "fold";
  const frame = () => new Promise((resolve) => requestAnimationFrame(resolve));
  if (phase === "start") e.scrollIntoView({ block: "center", behavior: "instant" });
  const root = fold && panel ? panel : e;
  const animations = () =>
    root
      .getAnimations({ subtree: true })
      .filter((a) => Number.isFinite(a.effect?.getComputedTiming().endTime) && a.playState === "running");
  if (phase === "mid") {
    for (const a of animations()) {
      const { delay, duration } = a.effect.getComputedTiming();
      a.currentTime = delay + duration / 2;
    }
  }
  if (phase === "end") {
    for (const a of animations()) if (a.playbackRate) a.finish();
    await frame();
    await frame();
  }
  const r = e.getBoundingClientRect();
  const x = r.x + r.width / 2,
    y = r.y + r.height / 2;
  const peer = row?.querySelector(":scope > button:not([role=switch],[role=checkbox]),:scope > [role=button]");
  let beside = null;
  if (!fold && row && !row.closest("label,a,form") && !peer?.matches(":disabled,[aria-disabled=true]")) {
    const box = (peer || row).getBoundingClientRect();
    const left = peer
      ? box.left + box.width / 2
      : r.left - box.left > box.right - r.right
      ? box.left + 10
      : box.right - 10;
    const top = box.top + box.height / 2;
    const target = document.elementFromPoint(left, top);
    if (target && (peer?.contains(target) || target === row) && !e.contains(target) && !target.closest("a,label,input"))
      beside = { x: left, y: top };
  }
  const knob = e.querySelector("[class*=knob],[class*=thumb],i,span:empty");
  const state = fold
    ? e.matches("summary")
      ? String(details?.open)
      : e.ariaExpanded
    : e.matches("input")
    ? String(e.checked)
    : e.ariaChecked;
  // Both Crake designs paint the knob with generated content. The tray
  // puts the track on a child, Settings on the switch itself.
  let offset = knob ? knob.getBoundingClientRect().left - r.left : null;
  let track = getComputedStyle(e).backgroundColor;
  if (item.kind === "switch") {
    for (const host of [knob, e].filter(Boolean)) {
      const css = getComputedStyle(host, "::before");
      if (css.content !== '""' || !parseFloat(css.width)) continue;
      track = getComputedStyle(host).backgroundColor;
      offset = (parseFloat(css.left) || 0) + new DOMMatrix(css.transform === "none" ? undefined : css.transform).m41;
      break;
    }
  }
  return {
    x,
    y,
    id: e.id,
    state,
    track,
    beside,
    hit: e.contains(document.elementFromPoint(x, y)),
    row:
      row &&
      [
        row.ariaSelected,
        row.ariaExpanded,
        row.ariaCurrent,
        row.classList.contains("active"),
        row.classList.contains("selected"),
      ].join(),
    knob: offset,
    height: fold && panel ? panel.getBoundingClientRect().height : null,
    moving: animations().length > 0,
  };
}

// A document transition can put the root hit target over the entire
// board. Confirm with a second trusted click at the unchanged location.
async function transitionTarget(selector, index, point) {
  const transition = document.activeViewTransition;
  if (!transition) return null;
  const deadline = new Promise((resolve) => {
    let frames = 12;
    const tick = () => (--frames ? requestAnimationFrame(tick) : resolve(false));
    requestAnimationFrame(tick);
  });
  const ready = await Promise.race([
    transition.ready.then(
      () => true,
      () => false
    ),
    deadline,
  ]);
  if (!ready) return false;
  const e = document.querySelectorAll(selector)[index];
  if (!e || e.id !== point.id) return false;
  const r = e.getBoundingClientRect();
  if (Math.abs(r.x + r.width / 2 - point.x) > 1 || Math.abs(r.y + r.height / 2 - point.y) > 1) return false;
  const layers = document.getAnimations().filter((a) => a.effect?.pseudoElement?.startsWith("::view-transition"));
  if (!layers.length) return false;
  for (const layer of layers) {
    layer.pause();
    layer.currentTime = layer.effect.getComputedTiming().duration / 2;
  }
  if (document.elementFromPoint(point.x, point.y) !== document.documentElement) return false;
  document.addEventListener(
    "click",
    (event) => {
      if (event.isTrusted && event.target === document.documentElement)
        document.documentElement.setAttribute("data-check-ui-intercepted", "");
    },
    { capture: true, once: true }
  );
  return true;
}

export async function lifecycle(s, result, reload, seen) {
  const run = async (fn, ...args) => {
    const expression = `(${fn})(...${JSON.stringify(args)})`;
    const r = await s("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    if (r.exceptionDetails)
      throw Error(`Interaction sample: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
    return r.result.value;
  };
  const coverage = (result.cycles = { rows: 0, skipped: 0, partial: [], types: [], reduced: 0 });
  const items = await run(discover, cycleSelector);
  for (const item of items) {
    if (item.skip || seen.has(item.family)) {
      coverage.skipped++;
      continue;
    }
    const read = (phase) => run(sample, cycleSelector, item, phase);
    const issue = (text) =>
      result.findings.push({
        rule: "lifecycle",
        key: item.name + "|" + text,
        y: item.y,
        where: "",
        text: `${item.name} ${text}`,
      });
    let completedModes = 0;
    for (const mode of ["reduce", "no-preference"]) {
      let complete = true;
      await reload(mode);
      const start = await read("start");
      if (!start?.hit || !["true", "false"].includes(start.state)) continue;
      item.id = start.id;
      const press = async (point) => {
        for (const type of ["mousePressed", "mouseReleased"])
          await s("Input.dispatchMouseEvent", { type, x: point.x, y: point.y, button: "left", clickCount: 1 });
      };
      const fold = item.kind === "fold";
      let point = start;
      // Interrupt once, then let both directions finish. The loader
      // holds animation time still so slow CI cannot skip the reversal.
      for (const phase of ["mid", "reverse", "open", "close"]) {
        if (!point.hit) {
          complete = false;
          break;
        }
        await press(point);
        // A modal asks for confirmation. A View Transition swaps the
        // entire tree asynchronously. Neither is a local toggle failure.
        const intercepted = await run(transitionTarget, cycleSelector, item.index, point);
        if (intercepted !== null) {
          if (intercepted) {
            await press(point);
            if (await run(() => document.documentElement.hasAttribute("data-check-ui-intercepted")))
              issue(
                "starts a page transition that swallows the second press. Animate just the affected controls so they remain clickable."
              );
          }
          await run(() => document.activeViewTransition?.skipTransition());
          complete = false;
          break;
        }
        if (await run(() => !!document.querySelector("dialog[open]"))) {
          complete = false;
          break;
        }
        const next = await read(phase === "mid" ? "mid" : "now");
        if (!next) {
          complete = false;
          break;
        }
        if (next.state === point.state || !["true", "false"].includes(next.state)) {
          if (fold && phase === "mid") {
            complete = false;
            break;
          }
          issue(
            `does not ${phase === "reverse" ? "reverse" : "change"} its ${
              fold ? "expanded" : "checked"
            } state on press. Commit the new value once, before animating.`
          );
          complete = false;
          break;
        }
        if (!fold && start.row !== next.row)
          issue("also changes its row selection or expansion. Separate the two click handlers.");
        if (phase === "mid") {
          point = next;
          continue;
        }
        const end = await read("end");
        if (!end) {
          complete = false;
          break;
        }
        if (
          fold &&
          mode === "no-preference" &&
          phase !== "reverse" &&
          next.height != null &&
          Math.abs(point.height - end.height) > 2 &&
          next.height === end.height &&
          !next.moving
        ) {
          issue(
            `cuts to its ${
              end.state === "true" ? "open" : "closed"
            } height. Animate the panel in both directions and unmount only after collapse.`
          );
        }
        if (phase === "reverse" && point.moving && mode === "no-preference") {
          for (const key of ["height", "knob"]) {
            if (point[key] != null && Math.abs(point[key] - start[key]) > 2 && Math.abs(next[key] - point[key]) > 1)
              issue(`jumps its ${key} on reversal. Start the return at the current position.`);
          }
        }
        if (end.state !== next.state)
          issue("loses its new state during cleanup. Cancel the previous completion callback.");
        if (phase === "open" && mode === "no-preference" && item.kind === "switch") {
          if (start.knob != null && end.knob != null && Math.abs(start.knob - end.knob) > 2 && next.knob === end.knob)
            issue("jumps its knob. Transition its position from the current offset.");
          if (start.track !== end.track && next.track === end.track)
            issue("snaps its track colour. Interpolate the fill with the knob.");
        }
        if (fold && phase !== "open" && start.height != null && Math.abs(end.height - start.height) > 1)
          issue(
            `leaves the panel at ${end.height}px after ${phase}, originally ${start.height}px. Restore its resting height after cleanup.`
          );
        if (mode === "reduce" && next.moving && (next.height !== end.height || next.knob !== end.knob))
          issue("still moves with reduced motion. Land at the target position immediately.");
        point = end;
      }
      if (!complete) continue;
      completedModes++;
      if (mode === "reduce") coverage.reduced++;
      if (point.beside) {
        await press(point.beside);
        const after = await read("end");
        if (after && after.state !== point.state)
          issue("changes when pressing its separate row action. Bind the switch to its own hit target.");
        if (after) coverage.rows++;
      }
    }
    if (completedModes === 2) coverage.types.push(item.kind);
    else coverage.partial.push(item.name);
    seen.add(item.family);
  }
}
