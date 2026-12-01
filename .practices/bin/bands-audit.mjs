// check-bands' measuring half: the tallest empty band on each screenshot. A row of pixels is empty
// when it is the row above it again: the ground, a card's straight sides and a glow's slow fade
// repeat; a glyph, an icon or an edge across doesn't. No packages: the PNG decoder is check-ui's.
import { readFileSync, readdirSync, statSync, existsSync } from "node:fs";
import { join, basename } from "node:path";
import { decodePng } from "./ui-pixels.mjs";

const die = (m) => { console.error(`check-bands: ${m}`); process.exit(2); };
const args = process.argv.slice(2);
let max = 48, scale = 0, allowFile = "", list = false;
while (args[0] && args[0].startsWith("--")) {
  const flag = args.shift();
  if (flag === "--list") { list = true; continue; }
  const value = args.shift();
  if (flag === "--allow") { if (!value) die("--allow takes a file."); allowFile = value; continue; }
  if (flag !== "--max" && flag !== "--scale") die(`no such option: ${flag}`);
  if (!(Number(value) > 0)) die(`${flag} takes a number above 0.`);
  if (flag === "--max") max = Number(value); else scale = Number(value);
}
if (args.length !== 1) die("usage: check-bands [--max PT] [--scale N] [--allow FILE] [--list] SHOTS (a PNG, or a folder of them)");
const [shots] = args;
if (!existsSync(shots)) die(`no such file or folder: ${shots}`);
const files = statSync(shots).isDirectory()
  ? readdirSync(shots).filter((n) => n.endsWith(".png")).sort().map((n) => join(shots, n))
  : [shots];
if (!files.length) die(`no PNGs in ${shots}: nothing was measured.`);

// "Screen name | reason", one per line.
const allow = new Map();
if (allowFile) {
  if (!existsSync(allowFile)) die(`no such file: ${allowFile}`);
  readFileSync(allowFile, "utf8").split("\n").forEach((raw, n) => {
    const line = raw.replace(/^\s+|\s+$/g, "");
    if (!line || line.startsWith("#")) return;
    const [name, ...rest] = line.split("|"), reason = rest.join("|").trim();
    if (reason.split(/\s+/).filter(Boolean).length < 3) die(`${allowFile}:${n + 1}: "${line}" needs its reason: "Screen | why, in three words or more".`);
    allow.set(name.trim(), { reason, used: false });
  });
}

// A channel moving by 10 or less is a fade or anti-aliasing; a glyph moves further. Four pixels of it,
// so a rounded corner's one or two don't count as content.
const MOVES = 10, ENOUGH = 4;
function bands({ w, h, bpp, px }) {
  const stride = w * bpp, out = [];
  let last = -1; // the last row that differs from the one above it
  for (let y = 1; y < h; y++) {
    let n = 0;
    for (let x = 0; x < w && n < ENOUGH; x++) {
      const i = y * stride + x * bpp, j = i - stride;
      if (Math.abs(px[i] - px[j]) > MOVES || Math.abs(px[i + 1] - px[j + 1]) > MOVES || Math.abs(px[i + 2] - px[j + 2]) > MOVES) n++;
    }
    if (n < ENOUGH) continue;
    // Between two pieces of content only: the margins above the first and below the last aren't bands.
    if (last >= 0) out.push({ top: last, height: y - last });
    last = y;
  }
  return out;
}

const findings = [];
for (const file of files) {
  const name = basename(file, ".png");
  let img;
  try { img = decodePng(readFileSync(file)); } catch (e) { die(`${file} can't be read: ${e.message}`); }
  const s = scale || (img.w > 900 ? 3 : img.w > 500 ? 2 : 1);
  const tall = bands(img).filter((b) => b.height / s > max).sort((a, b) => b.height - a.height);
  if (list) console.log(`${name}: ${bands(img).map((b) => Math.round(b.height / s)).sort((a, b) => b - a).slice(0, 4).join(", ") || "none"} pt`);
  if (!tall.length) continue;
  const ok = allow.get(name);
  if (ok) { ok.used = true; continue; }
  findings.push(`${name}: ${tall.map((b) => `${Math.round(b.height / s)} pt empty from ${Math.round(b.top / s)}`).join(", ")}.`);
}
// An exception whose screen was measured and is fine now must go; one whose screen isn't in this run stays.
const measured = new Set(files.map((f) => basename(f, ".png")));
for (const [name, a] of allow) if (!a.used && measured.has(name)) findings.push(`${name}: listed in ${allowFile}, and has no such band any more: delete its line.`);

if (!findings.length) {
  console.log(`check-bands: ${files.length} screen${files.length === 1 ? "" : "s"}: no empty band over ${max} pt between content.`);
  process.exit(0);
}
console.log(`[bands] ${findings.length} finding${findings.length === 1 ? "" : "s"}. Rule: A row is as tall as what it holds (.practices/docs/ui/visual-craft.md).`);
console.log("  Fix: find what took the spare height (a row or card that stretched, a Spacer inside a full-height sheet) and give it its content's height; a sheet is as tall as what it holds. A screen meant to be that empty goes in the --allow file with its reason.");
for (const f of findings) console.log(`  - ${f}`);
process.exit(1);
