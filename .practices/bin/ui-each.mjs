// check-ui's checks that run in the page at every render, since what they
// measure depends on the width: a joined line's break (ui-join.mjs), a
// block's corners (ui-corner.mjs), rounded shapes inside rounded shapes
// (ui-concentric.mjs), columns that almost line up (ui-near.mjs), a broken row's
// short line (ui-lone.mjs), the action colour, the palette and the shapes
// DESIGN.md declares (ui-design.mjs), and stacked buttons, long menus,
// buttons that ask the person to load, steps without a way back and the
// held-open island (ui-controls.mjs). ui-audit.mjs
// calls eachRender once per board, theme and width; a flow's screens are
// compared across boards in ui-flow.mjs. No packages.
import { joinAudit } from "./ui-join.mjs";
import { cornerAudit } from "./ui-corner.mjs";
import { controlAudit } from "./ui-controls.mjs";
import { concentricAudit } from "./ui-concentric.mjs";
import { nearAudit } from "./ui-near.mjs";
import { loneAudit } from "./ui-lone.mjs";
import { designAudit } from "./ui-design.mjs";

export async function eachRender(s, words, design, targets) {
  return [...(await joinAudit(s)), ...(await cornerAudit(s)), ...(await concentricAudit(s)), ...(await nearAudit(s)), ...(await loneAudit(s)), ...(await designAudit(s, design, targets)), ...(await controlAudit(s, words))];
}
