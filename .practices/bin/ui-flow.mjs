// check-ui's flow check (ui/visual-craft.md, "A flow's steps keep their
// places"): the screens of one flow, read across boards. A flow is the
// frames that say "Step N of M" with the same M (the language's stepWords),
// or the frames marked data-flow="<its name>". On each, three anchors: the
// step's line, the first heading, and the labelled picture beside it
// (role=img with an aria-label, left of the heading and above its end).
// Each must start at the same place on every screen of the flow, within
// half a pixel, measured from its frame. The place most screens share is
// the flow's; a screen elsewhere is the finding.
//
// A run on a few boards (a hook's) compares them with the flow's other
// boards as their last full measure found them: kept in the git directory
// by each board's content, so a board changed since isn't trusted.
//
// Why: an app's five onboarding steps put the owl, "Step 2 of 5" and the
// question at five different heights, and its owner, going back and on,
// saw the screen jump up and down (2 Dec 2026). Each step matched its own
// board; the boards didn't match each other.
import { createHash } from "node:crypto";
import { execFileSync } from "node:child_process";
import { existsSync, readFileSync, writeFileSync } from "node:fs";

// --- What runs in the page: each frame's flow and anchors, relative to the frame.
function page(cfg) {
  const words = (e) => (e.innerText || e.textContent || "").replace(/\s+/g, " ").trim();
  const shown = (e) => {
    if (e.closest("[hidden], [aria-hidden=true], [inert], template")) return false;
    const r = e.getBoundingClientRect();
    return r.width > 0 && r.height > 0 && getComputedStyle(e).visibility !== "hidden";
  };
  const steps = Object.values(cfg.step).flat().filter(Boolean).map((w) => new RegExp(`^${w}$`));
  const frames = [...document.querySelectorAll("[data-frame]")];
  const out = [];
  for (const frame of frames.length ? frames : [document.body]) {
    if (frame.closest("[data-allow^='flow:'], [data-allow*='; flow:']")) continue;
    const said = [...frame.querySelectorAll("*")].filter((e) => !e.children.length && shown(e))
      .map((e) => [e, words(e).replace(/ /g, " ").toLocaleLowerCase()])
      .map(([e, t]) => [e, steps.map((r) => t.match(r)).find(Boolean)]).filter(([, m]) => m);
    const named = frame.closest("[data-flow]")?.getAttribute("data-flow");
    if (said.length > 1 || (!said.length && !named)) continue; // several steps on one frame: no screen to compare
    const f = frame.getBoundingClientRect();
    const at = (e) => {
      const r = e.getBoundingClientRect();
      return { x: Math.round((r.left - f.left) * 2) / 2, y: Math.round((r.top - f.top) * 2) / 2, w: Math.round(r.width), h: Math.round(r.height) };
    };
    const step = said[0]?.[0];
    const heading = [...frame.querySelectorAll("h1, h2, h3, [role=heading]")].find((h) => shown(h) && (!step || step.compareDocumentPosition(h) & 4));
    const hr = heading?.getBoundingClientRect();
    const picture = hr && [...frame.querySelectorAll("[role=img][aria-label], img[alt]:not([alt=''])")]
      .find((p) => shown(p) && p.getBoundingClientRect().right <= hr.left + 1 && p.getBoundingClientRect().top < hr.bottom);
    const name = named || `step:${said[0][1][2]}`;
    const anchors = {};
    if (step) anchors.step = at(step);
    if (heading) anchors.heading = at(heading);
    if (picture) anchors.picture = { ...at(picture), label: picture.getAttribute("aria-label") || picture.getAttribute("alt") };
    out.push({ flow: name, said: words(step || heading || frame).slice(0, 60), y: Math.round(f.top + window.scrollY), anchors });
  }
  return out;
}

export async function flowAnchors(s, cfg) {
  const r = await s("Runtime.evaluate", { expression: `(${page.toString()})(${JSON.stringify(cfg)})`, returnByValue: true });
  if (r.exceptionDetails) throw new Error(`the flow check failed in the page: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
  return r.result.value;
}

// --- The last full measure of every board, by its content (git's own hash, so `git hash-object` agrees).
export const blob = (file) => {
  const body = readFileSync(file);
  return createHash("sha1").update(`blob ${body.length}\0`).update(body).digest("hex");
};
// check-ui runs inside the project's repository (lib.sh stops otherwise).
export const storePath = (name = "practices-flow.json") =>
  execFileSync("git", ["rev-parse", "--path-format=absolute", "--git-common-dir"], { encoding: "utf8" }).trim() + "/" + name;

// seen: Map file → [{ render, entries }] of this run. Returns Map file → findings, each with its render.
export function flowFindings(seen) {
  const store = storePath();
  let kept = {};
  try {
    kept = existsSync(store) ? JSON.parse(readFileSync(store, "utf8")) : {};
  } catch {
    kept = {};
  }
  for (const [file, renders] of seen) kept[file] = { hash: blob(file), renders };
  const boards = Object.entries(kept).filter(([file, k]) => existsSync(file) && (seen.has(file) || blob(file) === k.hash));
  writeFileSync(store, JSON.stringify(Object.fromEntries(boards)));
  // Every screen of every board, by its flow and render.
  const groups = new Map();
  for (const [file, k] of boards) for (const { render, entries } of k.renders) for (const e of entries) {
    const key = `${e.flow}|${render}`;
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push({ file, render, ...e });
  }
  const found = new Map();
  for (const screens of groups.values()) {
    if (screens.length < 2) continue;
    for (const anchor of ["picture", "step", "heading"]) {
      const placed = screens.filter((x) => x.anchors[anchor]);
      if (placed.length < 2) continue;
      const place = (x) => `${x.anchors[anchor].x},${x.anchors[anchor].y}${anchor === "picture" ? `,${x.anchors[anchor].w}x${x.anchors[anchor].h}` : ""}`;
      const counts = new Map();
      for (const x of placed) counts.set(place(x), (counts.get(place(x)) || 0) + 1);
      const [usual, many] = [...counts].sort((a, b) => b[1] - a[1])[0];
      if (many === placed.length) continue;
      for (const x of placed.filter((p) => place(p) !== usual && seen.has(p.file))) {
        const [ux, uy, size] = usual.split(","), a = x.anchors[anchor];
        const what = anchor === "picture" ? `the picture "${a.label}"` : anchor === "step" ? `"${x.said}"` : "the heading";
        const off = [a.y !== +uy && `${Math.abs(a.y - uy)} px ${a.y > uy ? "lower" : "higher"}`, a.x !== +ux && `${Math.abs(a.x - ux)} px further ${a.x > ux ? "right" : "left"}`,
          size && `${a.w}x${a.h}` !== size && `drawn ${a.w}×${a.h} against ${size.replace("x", "×")}`].filter(Boolean).join(" and ");
        const text = `${what} stands ${off} than on ${many} of the flow's ${placed.length} screens (${x.flow.replace(/^step:/, "the steps of ")}).`;
        if (!found.has(x.file)) found.set(x.file, []);
        found.get(x.file).push({ render: x.render, rule: "flow", text, key: `${x.flow}|${anchor}|${x.said}`, y: x.y + a.y, where: "" });
      }
    }
  }
  return found;
}
