// check-ui's Chrome: started headless and spoken to over a pipe (fd 3 to
// Chrome, fd 4 from it, JSON messages ending in \0), so it needs no
// packages, only Node 18+. ui-audit.mjs uses it, and loads each board
// through load() here.
import { execFileSync, spawn } from "node:child_process";
import { rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { QUIET } from "./chrome-quiet.mjs";

const here = dirname(fileURLToPath(import.meta.url));

// Start Chrome at path. die(msg) is called when it stops while answers are awaited.
export function startChrome(path, die) {
  const profile = execFileSync(join(here, "scratch"), ["check-ui"], { encoding: "utf8", env: { ...process.env, SCRATCH_PID: String(process.pid) } }).trim();
  const args = ["--headless=new", "--remote-debugging-pipe", "--disable-gpu", "--hide-scrollbars", "--no-first-run",
    "--no-default-browser-check", "--allow-file-access-from-files", "--force-color-profile=srgb", ...QUIET, `--user-data-dir=${profile}`];
  // CI runners' kernels refuse Chrome's sandbox, and Chrome refuses it to root (a dev container, a cloud
  // agent's session); the pages are the project's own.
  if (process.env.CI || process.getuid?.() === 0) args.push("--no-sandbox");
  const chrome = spawn(path, [...args, "about:blank"], { stdio: ["ignore", "ignore", "pipe", "pipe", "pipe"] });
  let chromeErr = "";
  chrome.stderr.on("data", (d) => { chromeErr = (chromeErr + d).slice(-2000); });
  const cleanup = () => { try { chrome.kill(); } catch {} try { rmSync(profile, { recursive: true, force: true }); } catch {} };
  process.on("exit", cleanup);
  const toChrome = chrome.stdio[3], fromChrome = chrome.stdio[4];
  let id = 0, buf = "";
  const waiting = new Map(), events = [];
  fromChrome.on("data", (d) => {
    buf += d;
    let at;
    while ((at = buf.indexOf("\0")) >= 0) {
      const msg = JSON.parse(buf.slice(0, at));
      buf = buf.slice(at + 1);
      if (msg.id && waiting.has(msg.id)) { waiting.get(msg.id)(msg); waiting.delete(msg.id); } else events.push(msg);
    }
  });
  chrome.on("exit", (code) => { if (waiting.size) die(`Chrome stopped (exit ${code}): ${chromeErr.trim().split("\n").pop()}`); });
  const send = (method, params = {}, sessionId) => new Promise((ok, fail) => {
    const i = ++id;
    const timer = setTimeout(() => { waiting.delete(i); fail(new Error(`${method}: no answer in 60 s`)); }, 60000);
    waiting.set(i, (m) => { clearTimeout(timer); m.error ? fail(new Error(`${method}: ${m.error.message}`)) : ok(m.result); });
    toChrome.write(JSON.stringify({ id: i, method, params, ...(sessionId ? { sessionId } : {}) }) + "\0");
  });
  const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

  // --- Chrome's first page, with domains ("Page", "Runtime") enabled. In a container it failed half the
  // time with "Cannot read properties of undefined (reading 'targetId')": no page yet (Scops, 2026-11-16).
  // On a macOS runner Runtime.enable got no answer in 60 s (2026-11-25). Nothing is rendered or compared
  // yet, so a miss is asked again in a fresh page (common/testing.md), up to three times, and said.
  async function openPage(domains = []) {
    let last = null;
    for (let attempt = 1; attempt <= 3; attempt++) {
      try {
        const { targetInfos } = await send("Target.getTargets");
        let page = attempt === 1 ? targetInfos.find((t) => t.type === "page") : null;
        if (!page) page = await send("Target.createTarget", { url: "about:blank" });
        const { sessionId } = await send("Target.attachToTarget", { targetId: page.targetId, flatten: true });
        for (const domain of domains) await send(`${domain}.enable`, {}, sessionId);
        return sessionId;
      } catch (err) {
        last = err;
        if (attempt < 3) process.stderr.write(`Chrome: ${err.message}; asked once more in a fresh page.\n`);
        await sleep(400 * attempt);
      }
    }
    die(`Chrome didn't open a page in 3 tries (${last.message}). Fix: run it again; if it keeps failing, check that Chrome starts on its own: "${path}" --headless=new about:blank.`);
  }

  // Load url in the page (sessionId) under the media features given ({ "prefers-color-scheme": "dark" }),
  // every animation held still so each run measures the same frame, and wait for its fonts. name: for errors.
  async function load(sessionId, url, media, name) {
    const s = (m, p) => send(m, p, sessionId);
    await s("Emulation.setEmulatedMedia", { features: Object.entries(media).map(([n, value]) => ({ name: n, value })) });
    await s("Animation.setPlaybackRate", { playbackRate: 0 });
    events.length = 0;
    await s("Page.navigate", { url });
    const t0 = Date.now();
    while (!events.some((e) => e.method === "Page.loadEventFired" && e.sessionId === sessionId)) {
      if (Date.now() - t0 > 30000) throw new Error(`${name} didn't load in 30 s`);
      await sleep(25);
    }
    await s("Runtime.evaluate", { expression: "document.fonts.ready.then(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))))", awaitPromise: true });
  }

  return { send, events, sleep, openPage, load, cleanup };
}
