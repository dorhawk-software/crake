// The site's root (UI_ROOT) served on this machine only, so a page that links its style from the root ("/app/app.css") is measured
// as it is served: as a file, it was measured unstyled, and the findings looked real (issue 1). Node 18+, no packages.
import { createServer } from "node:http";
import { readFileSync, realpathSync, statSync } from "node:fs";
import { extname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";

const TYPE = { ".html": "text/html; charset=utf-8", ".css": "text/css; charset=utf-8", ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8", ".json": "application/json", ".svg": "image/svg+xml", ".png": "image/png", ".jpg": "image/jpeg",
  ".jpeg": "image/jpeg", ".webp": "image/webp", ".avif": "image/avif", ".woff2": "font/woff2", ".woff": "font/woff", ".ttf": "font/ttf", ".otf": "font/otf" };

const inside = (root, path) => path === root || path.startsWith(root + sep);

// The file a request names, within the root and nowhere else; null when there is none.
function fileAt(root, url) {
  try {
    let path = realpathSync(join(root, decodeURIComponent(url.split(/[?#]/)[0])));
    if (statSync(path).isDirectory()) path = realpathSync(join(path, "index.html"));
    return inside(root, path) ? path : null;
  } catch { return null; }
}

// urlOf(file): where Chrome opens a board: from the server inside the root, else as a file. root "": files only.
export async function serve(root, die) {
  if (!root) return { urlOf: (file) => pathToFileURL(resolve(file)).href };
  let top;
  try { top = realpathSync(root); } catch { die(`UI_ROOT is "${root}", which isn't a folder here. Fix: name the folder the site is served from.`); }
  const server = createServer((req, res) => {
    const path = fileAt(top, req.url);
    if (!path) return res.writeHead(404).end();
    res.writeHead(200, { "content-type": TYPE[extname(path).toLowerCase()] || "application/octet-stream" }).end(readFileSync(path));
  });
  await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
  server.unref();
  const at = `http://127.0.0.1:${server.address().port}/`;
  return { urlOf: (file) => {
    const path = realpathSync(file);
    return inside(top, path) ? at + relative(top, path).split(sep).map(encodeURIComponent).join("/") : pathToFileURL(path).href;
  } };
}
