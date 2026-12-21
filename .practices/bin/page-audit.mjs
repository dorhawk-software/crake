// check-page's measuring half: a proposal or review page, checked as its reader opens it, on a
// phone (ui/design-before-build.md, "Proposal pages pass a checklist before review"). check-page
// runs it; read that script for the settings.
//
//   node page-audit.mjs --chrome PATH [--widths "375 390"] [--lang LANG] [--copy-rules DIR] PAGE...
//
// At each width:
//   - sideways: nothing scrolls sideways (the document is no wider than the screen);
//   - one-letter-end: no one-letter word ends a line, in a language whose copy rules tie one-letter
//     words to the next (a rule with the id "one-letter-end" in copy-rules/<lang>.mjs: Czech), an
//     option's letter ("A", "B", "C") included; text in a language that names none takes --lang;
//   - image-width: no image runs past the screen;
//   - image-pixels: no image is drawn wider than its pixels at 2x (a blurred crop).
// Once per page: doctype, <!doctype html> on the first line; charset, <meta charset="utf-8">
// in the first 1024 bytes; lang, text that names no language while --lang is empty; reviewed,
// every mock (an element marked data-mock) carries data-reviewed="<reviewer> <YYYY-MM-DD>
// <hash>", the hash of the mock as it was reviewed, so a mock changed since says so; a page
// with no mock marked says why on <body> (data-allow="reviewed: <the reason>"). A mock that
// shows pictures (an <img>, an SVG <image>, a background image) hashes their bytes too, so a
// picture redrawn under the same name counts as a change. Another site's picture is hashed by its
// address, never fetched, so the hash doesn't change with the network.
//
// Exit 0: no findings. 1: findings, grouped by rule, each rule with its fix. 2: a page or Chrome
// it couldn't use: never "clean".
//
// Why: Scops' proposal pages went through three review rounds before the owner saw them
// (2026-11-20 to 23). Each round found what a script finds: "C / rozhodne", an option's letter
// ending a line, and a table that scrolled sideways at 375 px. reviewed: on 25 Nov 2026 an
// iPhone app built a warning box from a proposal's mock nobody had critiqued; its owner found
// it "kinda ai sloppy" on the device, with a broken corner. Pictures: on 7 Dec 2026 an app icon's
// dark-look ground was redrawn after its review; the page's markup, and so its hash, stayed the
// same, and only a second review the agent chose to ask for saw the new pictures.
import { readFileSync, existsSync } from "node:fs";
import { resolve } from "node:path";
import { missingText, startChrome, unsupplied } from "./ui-chrome.mjs";
import { serve } from "./ui-serve.mjs";
import { loadRules } from "./copy-audit.mjs";
import { illustrationReview, reviewIllustrations } from "./ui-artwork.mjs";

const opts = { chrome: "", widths: "375 390", lang: "", "copy-rules": "", root: "", supplied: "" };
const files = [];
const argv = process.argv.slice(2);
for (let i = 0; i < argv.length; i++) {
  if (argv[i].startsWith("--")) opts[argv[i].slice(2)] = argv[++i] ?? "";
  else files.push(argv[i]);
}
const die = (m) => { console.error(`check-page: ${m}`); process.exit(2); };
if (!files.length) die("no pages given");
if (!opts.chrome || !existsSync(opts.chrome)) die(`no Chrome at "${opts.chrome}". Fix: install Google Chrome or Chromium, or set UI_CHROME in .practices/config.`);
const widths = opts.widths.split(/\s+/).filter(Boolean).map(Number);
if (!widths.length || widths.some((w) => !(w > 0))) die(`PAGE_WIDTHS is "${opts.widths}": give widths in px, space separated ("375 390").`);

// The languages whose copy rules tie a one-letter word to the next.
let langs;
try { ({ langs } = await loadRules(opts["copy-rules"])); } catch (err) { die(`a copy-rules file is broken: ${err.message}`); }
const tie = Object.entries(langs).filter(([, l]) => l.rules.some((r) => r.id === "one-letter-end")).map(([k]) => k);

const RULE = {
  illustration: [...illustrationReview, illustrationReview[0]],
  missing: ["a page is measured with its style, scripts and fonts",
    "link it so it loads from here: relatively (app.css), or from the site's root with UI_ROOT=<the folder the site is served from> in .practices/config."],
  sideways: ["nothing scrolls sideways on a phone",
    "keep every block within the column: max-width: 100%, no fixed width over the screen's; a wide table goes in its own overflow-x: auto box."],
  "one-letter-end": ["no one-letter word ends a line where the language ties it, an option's letter included",
    "tie it to the next word with a no-break space: &nbsp; in HTML (\"C&nbsp;rozhodne\")."],
  "image-width": ["no image runs past the screen", "give the image max-width: 100% (and height: auto)."],
  "image-pixels": ["an image is drawn at most at half its pixel width (2x)",
    "crop at the device's 2x, and draw the crop at half its pixel width or less; link it to the whole picture."],
  doctype: ["the page starts with <!doctype html>", "put <!doctype html> on the first line: without it the page renders in quirks mode."],
  charset: ["the page says its charset", "put <meta charset=\"utf-8\"> first in <head>: without it letters like č and ř can show garbled."],
  lang: ["the page names its language", "set <html lang=\"…\">, or COPY_LANG in .practices/config: a line's end is checked by its language's rules."],
  reviewed: ["every mock is critiqued before it's shown, and again after it changes",
    "have the mock critiqued in its place (impeccable's critique, or an independent reviewer given the spec's sections and the six questions). Compare with the shipped size. Try the two closest choices, reverse mid-fold and repeat with reduced motion. Check the last frame and linked selection. For illustrations, cover the labels: what changed? Who acts next, and where? Hide the picture and check the words alone. Fix what the review finds, then mark it data-reviewed=\"<reviewer> <YYYY-MM-DD> <hash>\" with the hash the finding gives. Mark each screen mock data-mock=\"<its name>\"; a page with none says why on <body>: data-allow=\"reviewed: <the reason>\".",
    "Every mock is critiqued before it's shown, and again after it changes"],
};

// In the page, once: each mock's review record against the mock as it is now, its pictures' bytes
// included. A mock with no pictures hashes its markup alone, as before pictures counted.
const REVIEWS = `(async () => {
  const found = [];
  const fnv = (n, at) => { let h = 0x811c9dc5; for (let i = 0; i < n; i++) { h ^= at(i); h = Math.imul(h, 0x01000193) >>> 0; } return h.toString(16).padStart(8, "0"); };
  const hash = (t) => fnv(t.length, (i) => t.charCodeAt(i));
  const pictures = (m) => {
    const urls = [];
    for (const el of [m, ...m.querySelectorAll("*")]) {
      if (el.tagName === "IMG" && el.currentSrc) urls.push(el.currentSrc);
      if (el.tagName === "image") urls.push(new URL(el.href.baseVal, document.baseURI).href);
      for (const u of getComputedStyle(el).backgroundImage.matchAll(/url\\("?([^")]+)"?\\)/g)) urls.push(new URL(u[1], document.baseURI).href);
    }
    return [...new Set(urls)];
  };
  const bytes = async (u) => {
    if (!u.startsWith("data:") && new URL(u).origin !== location.origin) return "address";
    try { const b = new Uint8Array(await (await fetch(u)).arrayBuffer()); return fnv(b.length, (i) => b[i]); } catch { return "unread"; }
  };
  const mocks = [...document.querySelectorAll("[data-mock]")];
  const allow = (document.body.getAttribute("data-allow") || "").split(";").map((p) => p.split(":")).find((p) => p[0].trim() === "reviewed");
  if (!mocks.length) {
    if (!allow || (allow[1] || "").trim().split(/\\s+/).filter(Boolean).length < 3)
      found.push({ rule: "reviewed", text: "no mock is marked data-mock, and <body> says no reason in three words or more" });
    return found;
  }
  for (const m of mocks) {
    const name = m.getAttribute("data-mock") || "(unnamed)";
    const markup = m.outerHTML.replace(/\\sdata-reviewed="[^"]*"/g, "").replace(/\\s+/g, " ").trim();
    let seen = "";
    for (const u of pictures(m)) seen += "\\n" + u.replace(location.origin, "") + " " + await bytes(u);
    const now = hash(markup + seen);
    const record = (m.getAttribute("data-reviewed") || "").trim();
    const r = record.match(/^([\\w-]+) (\\d{4}-\\d{2}-\\d{2}) ([0-9a-f]{8})$/);
    if (!record) found.push({ rule: "reviewed", text: "mock '" + name + "' has no review record (its hash now: " + now + ")" });
    else if (!r) found.push({ rule: "reviewed", text: "mock '" + name + "' has a review record that isn't '<reviewer> <YYYY-MM-DD> <hash>': '" + record + "' (its hash now: " + now + ")" });
    else if (r[3] !== now) found.push({ rule: "reviewed", text: "mock '" + name + "' changed since its review by " + r[1] + " on " + r[2] + " (reviewed as " + r[3] + ", now " + now + "): its markup or a picture it shows changed" });
    if (!r || r[3] !== now) {
      const tasks = [];
      const has = selector => m.matches(selector) || m.querySelector(selector);
      if (has("nav,[role=tree],[aria-expanded],summary"))
        tasks.push("Watch the first press: inspect without navigating, then navigate without expanding. Return to the same selection and scroll.");
      if (has("[role=alert],[role=status],[role=dialog],textarea"))
        tasks.push("Interrupt a draft. Who needs to act? Defer, retry and return to the exact draft and caret.");
      if (has("svg,img,canvas,[data-art]"))
        tasks.push("What has already left this computer? Check that a preview or a test does not look like a send.");
      if (has("input[type=search],[role=search],[role=listbox],select"))
        tasks.push("Try two near-identical names. Keep the distinguishing part visible, even after filtering or reordering.");
      if (has("[role=toolbar]"))
        tasks.push("Try one row with the longest names. Which controls did the person expect together?");
      if (has("[role=tablist],[role=radiogroup]"))
        tasks.push("Reverse twice. Check the preview, explanation, selected item and submitted value agree.");
      if (tasks.length) found[found.length-1].text += ". " + tasks.join(" ") + " Use .practices/docs/templates/proposal-walk.md.example.";
    }
  }
  return found;
})()`;

// In the page, at width W: every finding, as { rule, text }.
const PROBE = (W, tieLangs, fallback) => `(() => {
  const found = [], tie = new Set(${JSON.stringify(tieLangs)});
  const sw = document.documentElement.scrollWidth;
  if (sw > ${W}) found.push({ rule: "sideways", text: "the page is " + sw + " px wide" });
  let unnamed = 0;
  const words = [];
  const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let n; (n = walk.nextNode());) {
    const p = n.parentElement;
    if (!p || p.closest("script, style, noscript, template") || !n.textContent.trim()) continue;
    const lang = ((p.closest("[lang]") || {}).lang || ${JSON.stringify(fallback)}).toLowerCase().split("-")[0];
    if (!lang) { unnamed++; continue; }
    for (const m of n.textContent.matchAll(/[^\\s]+/g)) {
      const r = document.createRange();
      r.setStart(n, m.index); r.setEnd(n, m.index + m[0].length);
      const q = r.getClientRects()[0];
      if (q && q.width > 0) words.push({ w: m[0], lang, top: q.top, bottom: q.bottom });
    }
  }
  if (unnamed) found.push({ rule: "lang", text: unnamed + " piece(s) of text name no language" });
  for (let i = 0; i < words.length - 1; i++) {
    const a = words[i], b = words[i + 1];
    if (tie.has(a.lang) && b.top >= a.bottom - 1 && /^[(„“"'‚«]?\\p{L}$/u.test(a.w))
      found.push({ rule: "one-letter-end", text: "\\"" + a.w + " / " + b.w + "\\" (" + a.lang + ")" });
  }
  for (const img of document.images) {
    const r = img.getBoundingClientRect(), src = img.getAttribute("src") || "", name = src.slice(0, 60);
    if (r.width < 1) continue;
    if (r.right > ${W} + 0.5) found.push({ rule: "image-width", text: name + " ends at " + Math.round(r.right) + " px" });
    const vector = /\\.svg(\\?|#|$)/i.test(src) || /^data:image\\/svg/i.test(src);
    if (!vector && img.naturalWidth && r.width * 2 > img.naturalWidth + 1)
      found.push({ rule: "image-pixels", text: name + " is " + img.naturalWidth + " px wide, drawn " + Math.round(r.width) + " px wide" });
  }
  return found;
})()`;

const { send, openPage, load, cleanup } = startChrome(opts.chrome, die);
const { urlOf } = await serve(opts.root, die);
const findings = [];
try {
  const session = await openPage(["Page"]);
  const s = (m, p) => send(m, p, session);
  for (const page of files) {
    const path = resolve(page);
    let src;
    try { src = readFileSync(path, "utf8"); } catch { die(`can't read ${page}`); }
    const add = (rule, text, width) => findings.push({ rule, page, text, width });
    if (!/^\s*<!doctype html>/i.test(src)) add("doctype", "no <!doctype html> on the first line");
    if (!/<meta\s+charset=["']?utf-8/i.test(src.slice(0, 1024))) add("charset", 'no <meta charset="utf-8"> in its first 1024 bytes');
    for (const W of widths) {
      await s("Emulation.setDeviceMetricsOverride", { width: W, height: 812, deviceScaleFactor: 2, mobile: true });
      const { missing } = unsupplied(await load(session, urlOf(path), {}, page), opts.supplied);
      for (const m of missing) add("missing", missingText(m), W);
      if (missing.length) break; // it isn't the page: nothing else about it is true
      const r = await s("Runtime.evaluate", { expression: PROBE(W, tie, opts.lang), returnByValue: true });
      if (r.exceptionDetails) die(`${page} couldn't be measured: ${r.exceptionDetails.exception?.description || r.exceptionDetails.text}`);
      for (const f of r.result.value) add(f.rule, f.text, W);
      for (const f of await reviewIllustrations(s)) add(f.rule, f.text, W);
      if (W !== widths[0]) continue;
      const v = await s("Runtime.evaluate", { expression: REVIEWS, returnByValue: true, awaitPromise: true });
      if (v.exceptionDetails) die(`${page}'s mocks couldn't be read: ${v.exceptionDetails.exception?.description || v.exceptionDetails.text}`);
      for (const f of v.result.value) add(f.rule, f.text);
    }
  }
} catch (err) {
  die(err.message);
}
cleanup();

// One line per fault, with every width it showed at.
const grouped = new Map();
for (const f of findings) {
  const k = `${f.rule}|${f.page}|${f.text}`;
  if (!grouped.has(k)) grouped.set(k, { ...f, at: [] });
  if (f.width) grouped.get(k).at.push(f.width);
}
const order = Object.keys(RULE);
const list = [...grouped.values()].sort((a, b) => order.indexOf(a.rule) - order.indexOf(b.rule) || a.page.localeCompare(b.page));
let last = "";
for (const g of list) {
  if (g.rule !== last) {
    last = g.rule;
    const n = list.filter((x) => x.rule === g.rule).length;
    console.log(`\n[${g.rule}] ${n} finding${n > 1 ? "s" : ""}. Rule: ${RULE[g.rule][0]} (.practices/docs/ui/design-before-build.md, "${RULE[g.rule][2] || "Proposal pages pass a checklist before review"}").`);
    console.log(`  Fix: ${RULE[g.rule][1]}`);
  }
  console.log(`  - ${g.page}: ${g.text}${g.at.length ? ` [${g.at.join(", ")} px]` : ""}`);
}
const n = grouped.size;
console.log(`\ncheck-page: ${files.length} page${files.length > 1 ? "s" : ""} at ${widths.join(" and ")} px: ${n ? n + " finding" + (n > 1 ? "s" : "") : "no findings"}.`);
process.exit(n ? 1 : 0);
