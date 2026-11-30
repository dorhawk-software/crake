// check-ui's checks that run in the page at every render, since what they
// measure depends on the width: a joined line's break (ui-join.mjs), a
// block's corners (ui-corner.mjs), and stacked buttons, long menus and
// buttons that ask the person to load (ui-controls.mjs). ui-audit.mjs
// calls eachRender once per board, theme and width. No packages.
import { joinAudit } from "./ui-join.mjs";
import { cornerAudit } from "./ui-corner.mjs";
import { controlAudit } from "./ui-controls.mjs";

export async function eachRender(s, words) {
  return [...(await joinAudit(s)), ...(await cornerAudit(s)), ...(await controlAudit(s, words))];
}
