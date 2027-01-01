---
version: alpha
name: Crake
description: A quiet VPN client that routes only what needs a tunnel; one teal accent that means "Crake made a decision", on warm neutrals.
colors:
  primary: "#0F766E"
  primary-dark: "#2DD4BF"
  accent-ink: "#FFFFFF"
  accent-ink-dark: "#0B1514"
  accent-soft: "#E2F1EF"
  accent-soft-dark: "#17332F"
  panel: "#FFFFFF"
  panel-dark: "#1E2022"
  surface: "#F1F1EE"
  surface-dark: "#2A2D30"
  line: "#E2E2DE"
  line-dark: "#33363A"
  line-strong: "#BDBDB8"
  line-strong-dark: "#4A4E53"
  ink: "#1A1C1E"
  ink-dark: "#ECEDEE"
  muted: "#5A5F64"
  muted-dark: "#A9AEB4"
  bars: "#D8D9D5"
  bars-dark: "#3E4246"
  track: "#BDBDB8"
  track-dark: "#4A4E53"
  danger: "#B42318"
  danger-dark: "#F97066"
  on-danger: "#FFFFFF"
  on-danger-dark: "#0B1514"
  warning: "#BF7E12"
  warning-dark: "#F5B740"
  warning-soft: "#FCF4E4"
  warning-soft-dark: "#2C2618"
  warning-line: "#EFD9AE"
  warning-line-dark: "#5C4A22"
  on-warning: "#1A1C1E"
  on-warning-dark: "#1A1408"
  nav-hover: "#F9F9F7"
  nav-hover-dark: "#242729"
  desk: "#DCDCD8"
  desk-dark: "#121314"
typography:
  window-title:
    fontFamily: "Atkinson Hyperlegible Next"
    fontSize: 28px
    fontWeight: 700
  step-title:
    fontFamily: "Atkinson Hyperlegible Next"
    fontSize: 22px
    fontWeight: 700
  name:
    fontFamily: "Atkinson Hyperlegible Next"
    fontSize: 17px
    fontWeight: 700
  row-emphasis:
    fontFamily: "Atkinson Hyperlegible Next"
    fontSize: 15px
    fontWeight: 600
  body:
    fontFamily: "Atkinson Hyperlegible Next"
    fontSize: 14px
    fontWeight: 400
    lineHeight: 20px
  secondary:
    fontFamily: "Atkinson Hyperlegible Next"
    fontSize: 13px
    fontWeight: 400
    lineHeight: 19px
  machine:
    fontFamily: "Atkinson Hyperlegible Mono"
    fontSize: 12px
    fontWeight: 400
rounded:
  window: 12px
  panel: 10px
  card: 8px
  control: 6px
  button: 6px
  badge: 4px
  switch: 9999px
spacing:
  space-2: 2px
  space-4: 4px
  space-6: 6px
  space-8: 8px
  space-10: 10px
  space-12: 12px
  space-14: 14px
  space-16: 16px
  space-20: 20px
  space-24: 24px
components:
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.accent-ink}"
    rounded: "{rounded.button}"
  notice-warning:
    backgroundColor: "{colors.warning-soft}"
    textColor: "{colors.ink}"
    rounded: "{rounded.card}"
---

# Crake design

This file is the source of truth for how Crake looks, sounds and behaves. The
screens in `design/screens/` show it; this explains it. When the two disagree,
fix the screen.

The front matter above holds the design's tokens in Google's DESIGN.md
format (github.com/google-labs-code/design.md), read by the practices'
`check-design`; the prose says how to use them, and the tokens win where
the two disagree. Their values are `crates/crake/src/theme.rs`'s, by its
names in kebab case (`line_strong` is `line-strong`), with one exception
the format asks for: the accent is `primary`. A token's `-dark` twin is
its value in the dark theme. Written 2026-12-06 from the code and the
sections below (Colors' table, Typography, Shapes), all agreed before.

## Overview

Crake is an **instrument, not an app**. You switch it on and forget it. It
connects to one or more VPN gateways, routes nothing by default, and only sends
a host through a tunnel when that host doesn't answer directly but does answer
through the tunnel. Then it tells you, in one plain sentence, and lets you undo.

You open it rarely: to see what it did, to switch a tunnel, or to read a line to
your helpdesk. So the main surface is a **compact panel that drops from the
tray**, not a big window. Everything else (log, settings, tunnel detail, new
tunnel) is a secondary window opened from that panel.

The name: the corncrake (*Crex crex*) is a shy meadow bird, heard far more often
than seen. Crake works the same way. Its personality comes from behaviour
(quiet, honest, explains itself, always undoable), not from decoration.

## Directions we tried and rejected

Don't drift back into these. Each was tried and dropped for a reason.

- **The dorhawk.software website look** (mountains, sky, flags, condensed
  uppercase, orange striped tags). Crake is a sibling of that site, not a copy.
- **A "tern" reskin** (three-pane inbox, sidebar switcher, status card at the
  bottom). That shape is right for an app you live in. Crake isn't one.
- **Skeuomorphic hardware** (screws, LEDs, paper recorder, typewriter type).
  Charming, but it reads as a toy, fails contrast, and won't pass IT review.
- **Generic dashboard** (grey plus three saturated primaries, cards with numbers).
  Correct and lifeless.
- **Imperfection for its own sake.** Every irregularity must mean something.
- **Breathing or pulsing status dots** (the `breath` animation in
  tray-panel.html). Reads as an AI-made-UI tell. Status is said in words;
  motion is kept for things that happen.
- **A coloured edge down one side of a box** (a 3 px amber line on a
  notice's left, design/proposals/leftover-warning.html, 2). An AI-made-UI
  tell, like the breathing dots: a notice says what it is with its words,
  its icon and, when it needs you, its whole surface.
- **Two OpenVPNs to choose from** ("OpenVPN" beside "OpenVPN 3 profile",
  design/proposals/openvpn-tunnel.html's first draft, B), and **an action
  inside a list's menu** ("Choose a .ovpn file…" as the menu's first row,
  its A): two cards that sound alike, and one action in two places. Chosen
  by the user (2026-10-18): one "OpenVPN" card, "Import .ovpn…" in the
  label's row (as ovpn-import.html, A), and importing a .ovpn picks
  OpenVPN by itself.
- **"Import .ovpn…" in every state, and a protocol list that stays open
  after a choice** (design/proposals/ipsec-tunnel.html, 1): with IPsec
  chosen, the import pointed at a file that had nothing to do with it
  ("why would I still want to import a .ovpn file? This is confusing
  design", the user, 2026-10-19), and the open list pushed what the
  chosen protocol needs (IPsec's key) 600 px down, under the fold. Chosen
  by the user: the list folds once a protocol is chosen ("Choose the
  protocol yourself" opens it again), and "Import .ovpn…" shows only
  while the protocol is "Detect automatically" or OpenVPN.
- **Teal text actions** (Import .ovpn…, Copy for helpdesk, About's links,
  the new-version notice's Restart and Download, "Copied"; text-actions.html,
  C: teal written into the rule as "something you can click"), and **small
  bordered buttons for them** (its B, the panel's Dismiss everywhere: two
  looks, since a link in a sentence stays text, and a faint fill in dark).
  A was chosen (see Colour).
- **The gateway's certificate behind a link under the key** ("No key? It has
  a certificate", design/proposals/ipsec-certificates.html, 1, B), and
  **"and a password" as a tick under Certificate** (its 2, B): the second
  way hidden in a help line, so someone with no key stops at a field they
  can't fill, and a second decision hidden inside the first. Chosen by the
  user (2026-10-21): two cards in step 1, "A key" / "Its certificate",
  with IT's certificate authority in the key's slot; a third card in step 2,
  "Certificate and password".
- **An IPsec tunnel's domains in step 3** (ipsec-tunnel.html, 2, B):
  beside "Only what I list", whose list takes names for another purpose
  (what may go through, not where a name is asked). Chosen: step 1, under
  the gateway's key (A).
- **The tray's badge behind the head** (9/32 of the icon, between pixels:
  4.5 px across at 16 px, its "!" a smudge of half-inked pixels; "extremely
  teeny tiny", the user, 2026-10-18), the same corner on whole pixels (no
  room for a "!" up to 22 px), and **half the icon at the bottom right**
  (it takes the breast and the sleeping bill's tip): design/proposals/
  tray-badge.html, Today, A and C; B was chosen.
- **Tray marks above the head** (design/proposals/tray-marks-above.html).
  The bar icon is a fixed square: room above the head shrinks the bird.
  The call marks stay off the beak and the "!" on the back of the head.
- **A debugging dump beside the everyday copy** ("Save a report…" next to
  "Copy for helpdesk" in the log's title row, design/proposals/report.html,
  A): two answers to "what do I send?", side by side, and a tool for
  someone helping you shown to everyone who opens the log. The report is
  in Settings → Diagnostics (design/proposals/report-in-settings.html, A,
  chosen by the user 2026-10-19), where a helper sends you. Also there:
  a button that changes its words while working ("Saving…"), which
  resizes it and moves the row; the button stays, and what's under way is
  said in a box of its own with the dashed head.
- **What's new as a link in the panel's header** ("What's new in 0.15.0"
  beside "Listening"), and **a word before each change in a mono badge**
  ("New", "Fixed"; design/proposals/whats-new.html, round one, B): the
  header carries only status and the link had no dismissal; the badges were
  an icon per kind in another form (the user chose "quieter"), and mono is
  for machine facts. Chosen (2026-10-21): the notices' shape in the panel
  ("Crake is now 0.15.0: 9 changes since 0.13.1.", What's new, Not now), and
  the kinds as small muted headings in the window.
- **What the reference pass left out** (design/proposals/reference-pass.html,
  research in design/research/; the user took all twelve gaps and three
  moments, 2026-10-29): a map of connections ("the internet is never
  drawn"); state told by colour (Mullvad's green and red padlock, Windows'
  accent shield); marks that need a legend (Tailscale's dot grid, Little
  Snitch's coloured buttons); blinking, flashing, a shimmer or a pulsing
  "trying again" (the breathing dot in another form); counters and charts
  as reassurance (Proton's NetShield counts, lifetime stats); a modal
  alert that holds the connection (Little Snitch, LuLu); a three-pane
  monitor; per-app routing; "Expires in" on a hand-added host; "Today /
  Earlier" headings in Learned; GNOME's header capitals, a bottom toast in
  the panel, an illustrated empty state, a summary notification ("3 hosts
  routed"); confetti or a louder call for the first route. Also, from its
  review: **a sentence for the helpdesk under tunnel detail's facts** (it
  repeated the four facts right above it; the helpdesk copy carries it),
  and **a two-tunnel question that replaces the route's reason** (the
  reason stays; the question is a line of its own, with both answers).
  Written down for later, not drawn: "Last heard from the gateway 6 s ago"
  (openconnect's keepalives don't reach craked) and the other names on a
  routed address per row (craked doesn't keep names per address).

## Principles

1. **Say what happened, in a sentence.** "Sent git.acme.internal through ACME."
   with the reason under it: "It didn't answer directly. Through ACME it
   answered in 38 ms."
2. **Every decision is undoable** where it's shown.
3. **Policy is visible.** Every tunnel says who decides and what's allowed.
   Managed tunnels say so. A full-tunnel policy says Crake won't learn there.
4. **Quiet by default.** No numbers or charts that don't answer a real question.
5. **Nothing leaves the machine.** Say it where it matters (privacy, log); don't
   repeat it everywhere.
6. **Readable on a helpdesk screen share.** Body text 14 px, nothing under
   12 px, AA contrast or better.

## Colors

One accent. Teal means **"Crake made a decision"**: the ticks, "Sent …
through"; and with it the **on or chosen state** of a control (a switch, the
Listening dot, a chosen filter or step card, "Recommended") and the **one
primary action**. Never information: a path in a graph, an acknowledgement
("Got it"), a confirmation ("Found a gateway" wears a plain check), or
something under way (the dashed head beside "Asking the gateway…" and
"Saving the report…" is ink; the user, 2026-10-19: "teal is for
decisions"). Where
a way is told apart, it's by its name (the audit of 2026-10-17,
design/proposals/audit-2026-10-17.html, settled this: the Traffic graph's
teal paths had made teal mean "through a tunnel"). Two status colours,
each with one meaning too: red, **something stopped or failed**, and a
destructive action only when it's **armed** (pointed at, or in its confirm
step; quiet until then);
amber, **it needs you, nothing has broken yet** (relaxed 2026-10-15, asked for
by the user: "it must be tasteful, but maybe some colour, and an icon here
and there"; design/proposals/leftover-warning.html). Amber colours a whole
notice (its tint, its hairline) and its icon, the bird's head with an amber
triangle; never an edge on one side of a box, never decoration.

**Small actions and links** (chosen by the user 2026-10-19,
design/proposals/text-actions.html, A): ink, 13 px, semibold, with an ink
underline, as Settings → Diagnostics' Open and Show in folder; the hand
when pointed at; nothing changes size. One look for an action in a label's
row (Import .ovpn…, Edit…, Show, Change…), beside a sentence it acts on
(Copy for helpdesk) and a link to the web (About's). Never teal: the only
teal you click is the one primary action. A dismissal ("Not now") stays
muted and plain, quieter than the action beside it. "Show the 14 lines
before your last answer", in the box of a client's own words, is regular,
not semibold: the client's words come first (kept by the user, 2026-12-30;
design/proposals/client-words.html). A command line's Copy
is the leftover notice's segment (a hairline, the clipboard, Copy, then
the check and Copied in place). "Copied" after a host's name, and after
Copy for helpdesk for 3 s, is muted with the app's check (an
acknowledgement). Keyboard focus keeps the 2 px accent ring, with 2 px of
room inside an underlined action so it clears the letters.

**Notices** (a short name's question, the leftover process, "acting as AnyConnect", no tray, a new
version, the service's approval on macOS) share one shape: a title at 600,
a body, and an actions row of a bordered action and a muted text dismiss
("Not now"); "Got it" is that bordered button. The leftover notice's
command line, with Copy and Got it on it, is the user's choice (A2,
2026-10-15) and stays.

**Scrollbars** (asked for by the user, 2026-10-21): every area that
scrolls has one when there's more than fits, shown while the pointer is
over that area: fading in (0.15 s) as it enters, held 0.3 s after it
leaves, then fading out (0.3 s); an open drop-down's while it's open. A
thumb in lineStrong (muted when pointed at) on no track, over the
content, never taking its width (`controls::over`,
`Theme::sync_components`). Not gpui-kit's own "hover", which means
pointing at the bar's strip, not at what scrolls.

The bar belongs to the margin (approved by the user, 2026-12-31, from
design/proposals/tray-redesign.html, Traffic): it stands exactly in the
middle of the margin past the rows, so its room is there whether it shows
or not and the rows never move. A 4 px thumb, 6 px once pointed at or
held; the whole margin takes hold of it. The rows end where the heading's
button ends. A list that scrolls is cut in the middle of a row, so it says
there's more before the bar does; rows that all fit have no bar
(`controls::Bar::in_margin`). In every window that scrolls (approved the
same day). Highlights end at the margin, never in it: a row's text stands
12 px inside its highlight in the Log and Traffic, 8 px in the tray panel,
so the panel's tunnels and decisions start 8 px in from its headings.
Drop-downs, which have no margin, keep the bar over their rows.

**What's new** (design/proposals/whats-new.html, chosen by the user
2026-10-21): after an update, the panel's notice, neutral (the surface
tint: nothing needs you, nothing was decided). The window: every window's
title row, its subtitle "Since 0.13.1, the version you had"; each version's
number (17, 700) and date (mono, as the changelog writes it), its changes
under New, Better, Changed, Fixed and Underneath (13, 600, muted), each a
headline (15, 600) and its sentences (14, muted), whole, as CHANGELOG.md has
them; three versions in full, then "Show earlier versions". No teal.

| Token | Light | Dark | Use |
| --- | --- | --- | --- |
| desk | `#DCDCD8` | `#121314` | behind windows (mockups only) |
| panel | `#FFFFFF` | `#1E2022` | window and panel background |
| surface | `#F1F1EE` | `#2A2D30` | grouped areas, badges, sidebar |
| line | `#E2E2DE` | `#33363A` | hairlines, control borders |
| lineStrong | `#BDBDB8` | `#4A4E53` | input borders, chart baseline, off switch |
| ink | `#1A1C1E` | `#ECEDEE` | text |
| muted | `#5A5F64` | `#A9AEB4` | secondary text (passes AA on panel) |
| bars | `#D8D9D5` | `#3E4246` | chart volume bars |
| accent | `#0F766E` | `#2DD4BF` | decisions, on-state, primary button |
| accentInk | `#FFFFFF` | `#0B1514` | text on accent |
| accentSoft | `#E2F1EF` | `#17332F` | selected row background |
| danger | `#B42318` | `#F97066` | a destructive action when it's armed (pointed at, or in its confirm step; quiet until then), a failed step; a window's × pointed at |
| onDanger | `#FFFFFF` | `#0B1514` | the × on danger |
| warning | `#BF7E12` | `#F5B740` | the triangle on the bird's head: needs you (light was #E39A1B, 2.4:1 on the panel; audit-2026-10-17, 9) |
| warningSoft | `#FCF4E4` | `#2C2618` | a notice that needs you: its tint |
| warningLine | `#EFD9AE` | `#5C4A22` | its hairline, and the border of a field in it |
| onWarning | `#1A1C1E` | `#1A1408` | the "!" on the triangle |
| navHover | `#F9F9F7` | `#242729` | a Settings section pointed at: halfway from the sidebar to the current section |

Follow the system light/dark setting. Never add a second accent, or another
status colour without one meaning of its own. Tunnels are
told apart by name, not colour.

## Typography

- **Atkinson Hyperlegible Next** for everything you read (400, 600, 700).
- **Atkinson Hyperlegible Mono** for machine facts only: hosts, addresses,
  times, paths, protocol codes.
- Sizes: 26–28 window title, 22 step title, 17 panel/window name, 15 emphasised
  row, 14 body, 13 secondary, 12 minimum (mono labels, badges).

## Layout

Compact, not breathy. The spacing steps in the front matter (`space-8` is
8 px) are the ones the code writes most (`px(8.)`, `px(10.)`, `px(12.)`…); every window's
title row starts 20 px from the left and its hairline sits at 56 (Shapes).
The code also writes other values (Known gaps).

## Shapes

- Window 12 px radius, panel 10, groups and cards 8, controls 6, badges 4.
- **One title row.** Every window's starts 20 px from the left and its
  hairline sits at 56; the same × in the same corner; a window differs
  only in its actions (measured 2026-10-17: the app's windows had begun
  at 20, 22, 24, 22, 25, 23 and 29).
- 1 px hairlines. No heavy borders, no offset shadows, no gradients.
- Switches are the standard rounded pill; that's the platform's language.
- The internet is never drawn. There's no map; the log and charts carry it.
  Two exceptions. One (`proposals/settings-h.html`, December 2026): an example in
  Settings may draw a public site as one page at the end of its route.
- **The other exception: the drawing on sign-in's three cards** (the owner,
  2026-12-30, after a review found it against the rule above). It shows the
  way from what you have (the browser, the code, this computer) to the
  gateway, drawn as a gate. Only in this drawing may `primary` and
  `accent-soft` be used as its colours, and the gate's lock means "you sign
  in here", not "managed". The words below say the same without it.

## The signature: the two-stroke tick

Crake's one ownable mark is a **two-stroke tick**: a taller and a shorter
vertical bar side by side, the "crex crex" call. It means **routed**.
Beside a host (Traffic's graph and its Way column) it marks every host
Crake itself decided to send through, and stays when the user pins it; a
host the user added, a network, or one sent direct has none (wiki was
learned by DNS, then pinned, and lost its tick: the user, 2026-10-17).

- **Icon and legend:** the production legend before A3.1 (`a5101ad`,
  user decision 2026-12-24) takes precedence over the HTML. Two 3 px
  filled bars, 11 and 8 px tall, with a 2 px gap, flat on the same
  baseline and semicircular tops. Scale the whole 8 × 11 mark uniformly.
- **Plotted events:** retain each chart's tall height, with the shorter
  bar exactly 8/11 as high, the same 3 px widths and 2 px gap. Both grow
  from the baseline. Use the helper below; never use
  `stroke-linecap="round"` for chart bars (round caps poke through the baseline).

```js
const bar = (x, top, base, w) =>
  `M${x - w / 2} ${base}V${top + w / 2}a${w / 2} ${w / 2} 0 0 1 ${w} 0V${base}Z`;
```

Related marks in the same family (18 px grid, filled bars for routed,
stroke 2.4 and round caps for left alone and undone; the
pin and the gate are from the icon set, 24 px grid, stroke 1.8):

| Meaning | Path | Colour |
| --- | --- | --- |
| routed | `bar(6.5, 4, 15, 3)` and `bar(11.5, 7, 15, 3)` | accent |
| left alone | `M4 9.5h10` | muted |
| undone | `M7 5L3.5 8.5L7 12M3.5 8.5H11a3.5 3.5 0 0 1 0 7H9` | muted |
| pinned (kept) | `M8 4h8M10 4v6l-3.5 3.5h11L14 10V4M12 13.5V21` | ink |
| set by gateway | `M6 20V6M18 20V6M3.5 6h17M12 11v9` | muted |
| unreachable (chart) | hollow circle r 4–4.5, muted stroke | muted |

## Keyboard

Every control is reachable from the keyboard (critique 2026-10-15): Tab
and Shift+Tab move through a window's controls in reading order, Enter or
Space acts as a click does, Escape closes. The control in focus wears a
2 px ring in the accent with a 2 px gap in the panel colour, following the
control's own corners, and only when the focus came from the keyboard (a
mouse click shows no ring). New tunnel moves between its fields as before.

## Charts

One rule across every chart:

- **Grey bars = how much traffic.** Square ends, sitting on the baseline. The
  chart title says which traffic ("Last hour" in the panel = direct,
  "Today" in the log = everything, "Today through ACME" in tunnel detail).
- **Teal two-stroke ticks = the moment Crake routed a host.**
- **Two kinds of traffic in one chart: two greys.** Traffic's "Last 5
  minutes" stacks through tunnels (`muted`, on the baseline) under direct
  (`bars`); never teal for volume, which would make teal mean "through a
  tunnel" instead of "Crake decided" (critique 2026-10-15,
  `design/proposals/critique-2026-10-15/`). Its 5 s bars are narrower than
  a tick, so a tick stands at its slot's right edge, notching the
  neighbouring bars rather than hiding one.
- **Hollow grey circle = a host Crake tried and left alone.**
- Baseline: 1 px lineStrong. Time labels in mono 11 px, muted, under the
  baseline: start, middle, "now".
- **A tick keeps clear of the bars.** A two-stroke tick gets a 1.5 px gap in
  the panel colour around it, so it never runs into the traffic, and the
  bars stay: hiding them would suggest no traffic happened then
  (`design/proposals/tick-over-bars.html`, option A).
- **Decisions close together share one tick.** Ticks (or circles) less than
  about a minute and a half apart merge into one mark; when it stands for
  more than one, its count sits above it in mono 11 px, accent.
- **The log's day chart zooms** (`design/proposals/log-zoom.html`): scroll
  over it to zoom around the pointer (whole day down to 15 minutes), drag to
  move along the day, double-click or "Whole day" to go back. Bars get finer
  as it zooms (the finest of 1, 2, 5, 10, 15 or 30 minutes that keeps them
  about 6 px apart); merged ticks separate. Zoomed, the header says what's
  shown ("09:00–11:00 · 1-minute bars", mono 13 px muted) with a "Whole day"
  button; "Scroll to zoom · drag to move" sits under the chart (12 px,
  muted). Labels stay at round times. The list below doesn't follow.
- **Pointing at a chart reads it** (`design/proposals/chart-hover.html`): a
  dotted 1 px lineStrong hairline marks the minute, the bar there turns
  muted, and the time row under the chart becomes one line about that
  minute, in the log's words: mono time, then e.g. "6.7 MB went direct",
  "Sent git.acme.internal through ACME.", "Left 10.62.0.77 alone.", or for a
  merged tick "Sent git, iam.intranet and wiki through ACME." Nothing is
  drawn over the chart and the panel keeps its size.
  A mark pointed at wears a line around it (2026-12-01;
  `design/proposals/pointing-and-grouping.html`, A): 1.5 px of the panel,
  then 2 px of lineStrong along its shape, under the other marks; a ring
  turns ink. The hairline stands in the mark's middle and ends 3 px above
  the tallest thing there, and above a merged tick's count. The panel, a
  tunnel's Today and the log's day.

## Icons

24 px grid, stroke 1.8 (2.0–2.2 when drawn at 12–16 px), round caps and joins,
`currentColor`. Shield = policy from IT, person = your own profile, circle with
slash = full tunnel required, lock = managed.

### Tray icon

**In the bar: the crake, calling** (design/proposals/bird-calling.html,
chosen 2026-10-17 after four rounds: richer-bird.html, bird-redrawn.html).
Top bars are small and app icons beside it are solid squares, so the tray
icon is the bird's bust, solid, filling the slot: the head raised in the
corncrake's call, a short stout bill parted at the tip (a mouth, even at
bar size), the eye a square hole on whole pixels (the bar shows through),
the folded wing one straight cut across the breast, the base running off
the bottom edge. Its richness is cuts, not shading, and each cut is a
feature: the mouth, the eye, the wing. One geometry, drawn by
`crates/crake/src/tray/art.rs` at every size a tray asks for with the eye
snapped to that size's pixels, anti-aliased at every size, 16 px included
(the spec copies are `design/icons/tray-head-*.svg`). Rejected: 16 px
placed pixel by pixel with no anti-aliasing (0.10.0): beside the bar's
other icons it read as pixelated, and it lost the wing's cut (the user,
2026-10-17).
White; the states:

| State | Shape |
| --- | --- |
| off | asleep: the head drops on its neck to 25° below level, the eye a slit, the ink dimmed to 45 % (an eye alone was too small a difference at 16 px; design/proposals/tray-off-vs-on.html, D; the base stays put, so nothing swings out of the slot) |
| connecting | the outline dashed, the bill shut |
| listening | the bird, eye open, bill parted |
| routed (a few seconds) | the bill open in the call, the two call marks in front of it, **teal** |
| trouble | a **red** badge with "!" at the bottom right, over the breast (14/32 of the icon: 7 px at 16 px), clear of the eye and the bill, on the bird as it would be without it: asleep when nothing is up, dashed while another tunnel connects, awake while one is up (design/proposals/dismiss-trouble.html, tray-badge.html B) |
| needs you | an **amber** triangle with "!" in the same place, on the bird as it is: an OpenVPN 3 process left running, until it ends or "Got it" (design/proposals/leftover-warning.html); a short name's question, until you choose, Not now, or an hour (waiting-for-you.html). Red wins: a tunnel that stopped shows trouble's badge instead |

The badge is drawn on each size's whole pixels, as the eye is: the circle
an odd or even number of pixels across and centred to match, its "!" a
stem a sixth of the circle wide, a space and a dot as wide as the stem,
on the circle's middle (at 16 px: a 1 px stem three rows tall, a gap, a
1 px dot), and none where the circle has no room for one. On a light bar
(Windows' light taskbar, macOS' light menu bar) the bird is drawn dark and
the badge takes the light theme's danger and warning (#B42318 with a white
"!", #BF7E12 with a dark one), and the call marks its accent (#0F766E): the
dark ones are 2.4:1, 1.5:1 and 1.6:1 against a light bar.

The bird changes shape, never colour; only the state marks are coloured
(dark-mode accent, danger and warning, the bar is dark), with a gap cut
into the bird around them so they read on any bar colour. Motion
(`tray/motion.rs`): routed, the bill opens as the first mark draws and the
second follows, twice (crex, crex); going to sleep, the eye closes, then
the head drops and dims. The whole bird with grass
(`crake-*-symbolic.svg`: the same bust standing in the grass) stays for
places with room; `CRAKE_TRAY=bird` shows it in the bar.

**On the Mac** (design/proposals/menu-bar-mac.html, C, chosen 2026-10-25):
the menu bar's neighbours are glyphs about 15 pt tall with room around
them, not solid squares, so filling the slot made the bird the largest icon
in the bar. The Mac gets its own image (`Art::svg_mac`): 44 px, which the
tray library shows at 22 pt, 2 px a point; in it the 32 px drawing 1:1 on
whole pixels, its middle on the neighbours' line, the same place in every
state. Its eye is round and a little larger, which a Retina screen can
hold; asleep it is dimmed to 70 %, not 45 % (beside the Mac's
full-strength icons 45 % read as disabled). Rejected there: the same bust
only scaled down (A: its 3 px square eye barely showed), a one-pixel wing
cut (a grey hairline, as the thin cuts above), and the bird as a line (B:
the bill became a bump, a cartoon seal).

Rejected for the bar (bird-calling.html and the rounds before it): detail
on the old dome (cut lines, a shaded throat, nape streaks, feather
chevrons: still a ghost, thin cuts grey at 16 px); a bust with the bill
level (a penguin in one ink); long straight cuts along straight edges (a
door frame with a play button: cuts have to cross curves); bars across the
wing for the barred flank (stripes on a sail at real size); the head raised
at 16 px (the grid can't hold the angle); tipping the whole bird to sleep
(its base swung out of the slot); the bird in the corncrake's colours, in
the bar (the bill fades into the breast, a light bar needs a second colour
rule, and the one-ink rule above goes) and on the app icon (dropped by the
user 2026-10-17: one ink everywhere).

Whole bird (larger places):

| State | Shape |
| --- | --- |
| off | grass only |
| connecting | the outline dashed |
| listening | the bird in the grass |
| routed (a few seconds) | the bird calling, two marks in front of the bill |
| trouble | the bird plus the red badge at its bottom right |

**One drawing everywhere.** The panel header's bird (`bird.svg`, with the
call marks in accent or the bar's badge over it), the leftover notice's
head with the triangle cut out, the first-run bird that rises from the
grass, About's bird, the whole-bird symbolic icons and the app icon all
come from the tray's geometry: `cargo test -p crake write_bird_assets --
--ignored` writes the files and `the_bird_assets_are_current` keeps them
so. The app icon (`assets/icons/app/crake.svg`, then `scripts/make-icons.sh`)
is the panel header's bird in the dark theme's text colour (#ECEDEE) on
the dark panel tile, its eye and wing cut, calling in accent: the same
mark as dorhawk.software/crake's.

## Copy voice

- Short declaratives. Subject first. "Left 10.62.0.77 alone."
- The reason on the second line, in plain words, with the one number that
  matters. "Refused directly. Through Nordbank it answered in 61 ms."
- Name the actor: "ACME IT allows learning for **.acme.internal", "Full tunnel
  required by Globex IT. Crake won't learn here."
- Buttons name the action, not the state: Pin / Unpin, Undo / Redo,
  "Send it direct instead", "Copy for helpdesk". Sign-in's card, when it
  can't connect, has "Review helpdesk report" (underlined) instead: it opens
  the report to read before it's copied (the owner, 2026-12-30).
- The way out names what stays: New tunnel's "Don’t add it", the sign-in
  window's "Don’t connect" (the trust question's word too). Until
  2026-11-16 both said "Cancel", which could answer either question
  (practices 1.6, "Every button names its outcome"; the user chose the
  words).
- **Buttons are words only** (the user, 2026-11-16). The practices ask for
  a drawn icon on every main button; Crake's buttons stay quiet, the way
  its settings rows and What's new are (the user chose "quieter",
  2026-10-21). The boards mark it (`data-allow="icon: …"` on each screen's
  root). Icons stay where they carry meaning: the bird, the policy signs
  under Icons, the × and the back chevron.
- "Everything Crake decides stays on this machine. It sends nothing to
  anyone, including the people who make it." Until 2026-11-16 "including
  us": Crake speaks as itself, never as "we" (practices 1.6).
- No exclamation marks, no "Oops", no emoji, no marketing.
- Settings that need more than their one-line explanation get a "?" after
  their name (15 px, muted; teal while open). Hovering or clicking it opens
  a card below it: 340 px, panel colour, `lineStrong` border, 8 px radius,
  13/19 px text. Plain words anyone can follow, then an example ("Example:
  with ACME off, looking up git.acme.internal simply fails at once."). VPN, DNS
  ("the internet's phone book") and the like are explained the first time.
  Requested by the user: some settings read as jargon.
- A tunnel's row in Settings carries a picture of a building, one for a
  tunnel IT set up and one for the rest (`proposals/settings-h.html`).
- An example in Settings starts with "Example" and says what *would*
  happen. "See it with" shows another value; the setting stays as it is.
- Settings rows carry no icons, with one exception: the bird's own row
  ("Show the bird in the tray", "…in the menu bar" on macOS; never "top
  bar" or "panel", which is Crake's popover) shows the bird after its
  title, 18 px on a 4 px-rounded square in the bar's colour (dark
  #2B2D30, or light #EEEEEE with the head dark where Windows and macOS
  draw it so), and its "?" lists each look of the bird with a sentence
  (design/proposals/tray-setting-after.html; impeccable critique
  2026-10-16).
- When nothing shows tray icons (design/proposals/no-tray-after.html): the
  bird row keeps its switch and says why the bird isn't there, with what
  would help under it (a bordered "Switch on AppIndicator" or "Open
  Extensions", or the install command on one line with Copy). Started by
  hand, the panel opens near the top of the screen with a neutral note
  (surface, no amber: the tray is optional; no teal: a bordered action and
  a muted "Not now"); at login, one notification instead of a window.
- How long hosts are kept is said once, over the list, not on every row:
  tunnel detail's tabs each carry one muted line of the same height
  ("Crake forgets a learned host after 7 days unused.", "Pinned hosts are
  kept until you forget them.", "ACME's gateway sent these when it
  connected."), so the list doesn't move between tabs. An empty tab names
  its tunnel: "Nothing learned through ACME yet."
- The log's routed row, pointed at or focused, shows **Show in ACME** in its
  badge's place (a small action), tinted `navHover` up to the margin;
  it opens tunnel detail on that host's row.
- The panel's moments (`tray-panel.html?moment=…`): Crake's **first route**
  gets a notice under its row, once per install ("Crake's first route." /
  "Only git.acme.internal goes through ACME. Everything else still goes
  direct. Each time Crake sends a host through a tunnel, it shows here, and
  Undo puts it back.", Got it); a tunnel that **lost its gateway** keeps
  its switch on and says "Lost the gateway · trying again…" after the
  dashed head (ink), and the log says "ACME lost the gateway. Trying
  again." / "Its 5 hosts can't be reached until it's back. Everything else
  goes direct as usual.", then "ACME is back." / "Gone for 42 s. Its 5
  hosts go through it again."; **two tunnels answered** with "When two
  tunnels answer: Ask me": under the route's reason, "Nordbank answers for
  it too." with Use Nordbank (small action) and Keep ACME (muted dismiss),
  until one is chosen; a **short name** ("expert", typed on its own) a
  tunnel's DNS knows waits for you (design/proposals/waiting-for-you.html,
  chosen by the user 2026-11-04, after it scrolled out of sight unseen):
  for an hour it's the needs-you notice, first under the header, with the
  amber triangle on the bird in the bar and the header: "ACME knows expert
  as expert.corp.acme.internal." / "Public DNS doesn't know a name that
  short. Until you choose, expert doesn't open.", or, when two tunnels
  know it, "ACME and Nordbank know expert." / "As
  expert.corp.acme.internal and expert.nordbank.internal. Until you
  choose, expert doesn't open.", with Use ACME's and Use Nordbank's
  (bordered, in try order, none recommended) and Not now; meanwhile What
  Crake did leaves its line out. After Not now or the hour, the line is
  back with its Use (small actions), and the log's row keeps Use for the
  rest of the day; the row's help mark is amber while the notice shows,
  muted after (never teal: nothing was decided), with both tunnels' chips.
  A name ending in s takes an apostrophe alone (Use ACME Holdings').
  Chosen, "expert is expert.corp.acme.internal now." wears the
  pin (kept until forgotten) with Undo; forgotten, "Forgot expert." the
  undone mark with Redo. Notifications offer the same buttons and Not
  now; the Mac's (no buttons, on the lock screen) the title only.
- The tray's menu (and the tooltip, the Mac's menu) opens with what the
  bird would say: "Listening · ACME, Nordbank · last route 13:21", "· nothing
  routed today" without one, "Listening · 4 tunnels" past three. On GNOME
  it's the only place the bird's state is in words: the AppIndicator
  extension shows no tooltips; while a short name's question waits, it
  ends "· a question about expert".
- Copy for helpdesk opens with "Crake sends only the hosts that need a
  tunnel through one. Everything else goes direct." and each tunnel's line
  says since when, to which gateway, with which engine and from which
  address ("ACME: Connected · 5 hosts, since 08:31 to vpn.acme.example with
  openconnect, address 10.40.12.7"); hiding names leaves the gateway and
  the address out.
- Segmented controls frame the chosen segment in its own colour (each
  segment draws its own edges): a grey rim around dark teal reads as blur
  in light mode, as it did in settings.html and log.html.

## The identity pass (in progress)

The canvas "Crake — identity" (a Design canvas, drawn 2026-11-11; the
owner has the link) is the pass's second iteration: "Crake keeps to the
line". **None of it is built, and nothing above changes until the owner
agrees to the parts**; the screens in `design/screens/` stay the spec.
What it proposes: a 1.5 px line down What Crake did and the log (the day,
newest first), and six objects on it: the line, the branch with the tick
(a host routed; the only teal), the crossbar (left alone), the return
(undone), the race (why: two grey lanes, timed), the dot (it happened to
a tunnel).

Decided on the canvas so far (the owner, 2026-11-27):

- **Only decisions branch.** Routed and undone leave the line; a tunnel
  that connected, was lost or came back is an ink dot on it. Rejected:
  lost and back drawn as ink branches (a branch then meant two things).
- **A tunnel lost is a dotted stretch**: a dot where it was lost, a dot
  where it came back, the line dotted between. Rejected: the dotted
  branch (six dots that read as "…" at log size), dots alone, dots with
  the sentence in semibold.
- **Icons are signs, never a button's ornament** (Buttons are words
  only, above): Undo, Copy, Add, Log and System left the proposed set;
  the pin stays on a pinned host, the lens in the search field, and the
  policy shield stays as drawn here, with nothing inside it. General is
  "the tick, set" (two strokes with their stops; rejected: the stock
  three sliders, one line with a stop). Gateway is "the gate" (two posts
  under a beam, the line through; rejected: two posts and two rails, an
  H; a door).
- **Settings' wait stays the segmented control** of `settings.html`.
  Rejected: a slider with 1, 2, 3 and 5 s at equal steps.

- **An action is a quiet box**, as the screens have it (Pin, Unpin,
  Forget, Switch off, Copy for helpdesk, Show in ACME, Add): a hairline
  box around the word. Rejected: underlined words (an underline reads as
  a link, and the target has no edge).
- **The panel's foot is one tinted bar**, Full log and Copy for helpdesk
  as its two halves with a short hairline between; the half pointed at
  takes navHover to the bar's own edges and corner, at once, and the
  keyboard's ring sits inside the half. Rejected: the two bordered
  buttons of `tray-panel.html` (which changes with the build).
- The opened log row's tint is navHover, as this document says; Log,
  Settings and Tunnel detail are drawn in both themes.

- **An opened row draws the race in the sentence's place.** Closed, a
  routed row keeps its sentence; opened, the two lanes say the same and
  how long Crake waited directly, once. Rejected: the sentence and the
  lanes both in full (said twice), the lanes with only their times
  ("3 s" leaned on the × to say what it counts).
- **The log's chip always names the tunnel**, on a tunnel's own event
  too (connected, lost the gateway, back); a row about two tunnels has
  two chips. Rejected: the "System" chip of `log.html` (the chip column
  then meant two things; the dot already says it was an event).

- **The line stays with the day.** It appears only where time passes
  and Crake decides: the panel and the log. New tunnel, sign-in, Traffic
  and What's new hold the identity through type, tone, the marks and
  quiet boxes. Rejected (found by an independent review, 2026-11-27):
  the line as New tunnel's steps (dotted would mean "not reached",
  against "gone"), as sign-in's checks (an ink dot would mean "passed"),
  as What's new's versions.
- **Traffic is the first of three parts in the panel's foot**: Traffic,
  Full log, Copy for helpdesk. Rejected: a quiet box beside the chart's
  legend.
- **A setting keeps its "?"** (it opens the explaining card) and its
  one-line sentence where it has one. Rejected: the sentence only (the
  longer explanations would go), the mark only.
- Drawn in the identity, not yet built: New tunnel's first step (steps
  as numbered tabs, the protocol list grouped by tone); sign-in's three
  stages (single sign-on, a code, "Couldn't reach": a check for what
  passed, the waiting points for what Crake waits for, danger's × for
  the failed step, the main action first and the way out last); Traffic
  (nodes by tone, a direct row has no mark); What's new (the changelog's
  own sentences, dates in mono); "Forget all…" on tunnel detail; the
  panel's notices (a question, a notice with a command, the first route
  beside the line, never across it) and its first run (the bird silent).
  A notice's Copy is a word, as every button; the app's still has an
  icon.
- Asked in place (the user, 2026-11-27): a confirmation is a tinted
  block where it was asked (a tunnel's question keeps the row's number
  between its neighbours), two quiet boxes, the keeping answer first and
  the removing one marked only by danger's ink, no icon. Forget all's
  "Cancel" becomes "Keep them": a button names its outcome. Rejected: a
  filled danger button; keeping "Cancel".
- The gateway's certificate (the user, 2026-11-27): "Trust it", then
  "Don't connect", both quiet boxes, the fingerprint in the tinted box.
  The way out is last in every stage of the sign-in window. Rejected:
  "Don't connect" first (it changed sides between stages).
- The help card (the user, 2026-11-27): it opens inside its row as a
  tinted card and the mark turns accent while it is open; the rows below
  move down. Rejected: the floating card the app has, which covers the
  next setting's name and control.
- A notice's way out ("Not now") is muted words without a box; its
  answers are quiet boxes 30 px high, as the panel's "Got it".
- Drawn, not built: the other Settings sections (Tunnels, General,
  Names, Privacy & log, Managed by IT, Diagnostics, About): rows on
  hairlines with no card outline, the promise and the coffee note as
  tinted notes, a pushed domain as a tinted chip naming whose DNS, "What's
  new" as a box (it opens a window) beside two underlined web links.
- Found by the round's reviewer, not fixed: in dark, a box on a tinted
  block is darker than the block (it reads as a hole where light reads
  raised); the map is the whole canvas's, so it waits for the build.
- The last windows, drawn 2026-11-30 (the user picked each; drawn, not
  built): New tunnel's steps 2 and 3 and its protocols, sign-in's other
  questions, the profile editor, the notifications.
  - **A step that is done wears the check** in place of its number, in
    regular weight; the current step keeps its number and the accent's
    underline. Rejected: every step keeping its number (nothing said a
    step was done).
  - **Every choice is one block of rows** (sign-in methods, the four
    routing modes, the protocols, how an IPsec gateway proves itself):
    the chosen row on the accent's tint, 2 px between rows, the block
    rounding its outer corners and every piece square where it meets the
    next. Rejected: step 3's four cards two by two (a second anatomy for
    the same job). The fold "Choose the protocol yourself" is the block's
    last row; drawn first with its own radius under a square row, a notch
    the user found (2026-11-30), now a check of the kit's (check-ui,
    corner, practices 1.23.1).
  - The opened protocol list is two groups, "Used with real gateways" and
    "Beta: not yet tried with a real gateway": the group says Beta once,
    no row wears a chip. With a protocol picked by hand the fold says
    "8 more" (the app says 9, counting the one above it).
  - **The profile editor's way out is "Close", then "Don't save"** once a
    line changed. Rejected: "Cancel"; "Don't save" in both states.
  - **The two-answered notification keeps by name: "Keep ACME"** beside
    "Use Nordbank". Rejected: "Keep it". A notification is the system's
    drawing: Crake's part is the bird, the log's sentence, the reason and
    at most two answers, the one that changes something first.
  - In a window's footer the step's outcome is last, at the right edge
    (New tunnel, the profile editor); in a sign-in card the main action
    is first. Both as drawn.
  - "Certificate from" keeps Settings' segmented control, its chosen
    segment filled. The reviewer would tint it instead (two filled things
    with Continue); left as the agreed control is, to settle with the
    build.
- Found on the way, for the build: "Nordbank didn't accept that username
  or password." shows on a card with no username on it.

Built so far (the rest of the app still shows the old look):

- 2026-11-30, the panel: "What Crake did" on the line (the branch with
  the tick, the bar across, the return; the line fades under the last
  row; a pin and a question stay signs beside it), and the foot as one
  tinted bar of three parts. `tray-panel.html` changed with it. Compared
  by eye with the canvas's Panel board from a capture of the running app,
  light and dark; not yet the pixel comparison.

- 2026-11-30, the log's rows: on the line, with the dot for a tunnel's
  own event and the tunnel's name on its chip (no "System" chip; an event
  of no one tunnel has none). `log.html` changed with it.

- 2026-12-01, the log's race and dotted stretch: craked writes both into
  the entry (crake-proto `line.rs`), so nothing is read back out of a
  sentence, and an older entry keeps its sentence. A press (or Enter) on a
  raced row opens its race, another closes it; pointing only tints it and
  offers "Show in ACME" (the user, 2026-11-30). A stretch is drawn only
  with both its dots shown. `log.html` changed with it
  (`?opened=13:21`). Compared by eye with the canvas's Log board from
  captures of the running app, light and dark. A direct attempt
  refused or unreachable is the same dotted lane as no answer, only short
  and with no time: one look for every failed attempt (the owner,
  2026-12-01; rejected: a short whole line, no line). The board doesn't
  draw it.

- 2026-11-30, tunnel detail: the facts are four columns over one
  hairline, the policy plain beside its shield, hosts without hairlines,
  Add a host under one. `tunnel-detail.html` changed with it.

- 2026-11-30, Settings: every section on hairlines, the drawn section
  icons (About is the bird), the lock with its keyhole everywhere, the
  help card in its row (pressed, no longer on pointing: a row that grows
  under the pointer would move what is below it), the two questions in
  place, words-only buttons. `settings.html` changed with it. Kept though
  the board doesn't draw them: a tunnel row's grip and chevron (how it is
  dragged and opened). Not taken from the board: "Nordbank and ACME both
  answer for a host." under "When two tunnels answer" (it reads as
  something that happened).

- 2026-11-30, New tunnel: the steps as tabs (a done one wears the check),
  every choice one block of rows, the folds and the quiet boxes, "8 more"
  with a protocol picked by hand, "Certificate from" as the segmented
  control, "Stay signed in" under every way of signing in (craked keeps
  the session whichever it was; it was shown for the browser only), and
  the way out of editing a tunnel is "Don't save" (it said "Don't add
  it"). `new-tunnel.html` changed with it. Otherwise than the boards
  were, settled as the app is (below; the boards redrawn, canvas version 30): "Import .ovpn…" stays hidden once another
  protocol is picked (chosen earlier, ipsec-tunnel.html, 1; the IPsec and
  Fortinet boards draw it); "Only what I list" keeps its chips and Add
  (the board draws a text box) and its "Forget hosts unused for" (a
  listed host is still learned and forgotten).
- The same day, the Settings build's Beta tag lost its semibold weight
  (its commit doesn't say so).

- 2026-11-30, sign-in: what happened as a tinted block (no mark for a
  step not reached, the plain × where it failed), the main action first
  and the way out last, "Show" as a word, a choice as one block, the
  fingerprint in a tinted box between two quiet answers. `sign-in.html`
  changed with it. Still
  as it was: "didn't accept that username or password" on a card without
  a username.

- 2026-11-30, Traffic: the boxes by tone, every line ending before the
  ticks' column, a direct row without a mark, the chart taller with square
  legend keys, what it holds 28 px in as the board draws it (it was 20,
  the title row's). The demo's direct hosts are made-up names. The board's
  sentence about the moving points is a note for the canvas.

- 2026-11-30, What's new: the board's sizes, no hairline between
  versions, curled quotes, code in mono, "Show earlier versions" as a
  quiet box (not on the board; as the log's "Show earlier days"). The
  mono words were not seen in a capture.

- 2026-12-31, what may go through a tunnel (the user;
  design/proposals/what-may-go-through.html, 1, A and 2, B): the limit
  stands over the hosts it let through, with the shield, the list in mono
  (more than three entries: two, then "and 13 more") and "Change the
  list…", which opens Edit at Routing; it was at the window's end, under
  "Routing". IT's list stands there too, without the action. "Forget
  all…" is an underlined action at the end of the line that says how long
  a learned host stays, in every tunnel's window (it sat in the tabs' row,
  on their line). In Edit, a second list under the first, "Never send
  through Nordbank", named after its tunnel: "a tunnel" read as this one,
  and Settings' list is the one for every tunnel. When something is on it,
  the limit's second line says so first. Rejected: the limit as a tab, and
  `!name` alone, which nothing on the screen would teach (it works, and
  lands in the second list).

- 2027-01-01, every name of a learned host (the user;
  design/proposals/names-of-a-learned-host.html, A): "and 2 more", an
  underlined action 8 px after the name, folds the other names open under
  it (mono 14/22 px; ten in all, then "and 30 more") and reads "Show
  fewer"; the grey line gains the address they share, in mono. "Used now",
  Pin and Forget stay beside the first name, the rows below move down.
  The names are those this tunnel's DNS gave for the address in the last
  30 days. A host without one says "Crake saw no name for it". Rejected:
  every name in the grey line, which cuts the second already.

- 2027-01-01, what can be clicked (the user;
  design/proposals/what-can-be-clicked.html): 1, A: every tab's words are
  in ink over a 2 px line of its own (`line-strong`, `muted` when pointed
  at, `accent` under the open one; `controls::tab`, in tunnel detail and
  in Traffic); the closed ones were muted words without a line, like the
  text below them. 2: Traffic's × is last, after Pause motion and Details,
  where Crake draws it (Windows, Linux); tunnel detail's "Details" is a
  button like Switch off beside it, it read as a heading; Diagnostics'
  "Preview sample report" stands with Save report, the sample opening
  under it, not under "Names and addresses". Rejected: one joined control
  for the tabs, the strongest colour in the window.

- 2027-01-01, why a name doesn't work (the user;
  design/proposals/why-a-name-fails.html): A, Traffic's "Check a host" is a
  field for any name or address (37 px, mono 13, "Any name or address")
  with "Check" beside it, in place of the list of open connections it was;
  a host picked on the left goes in the field, with its port where it
  isn't 443, and is explained as before until it's checked. Under it a
  part for each step ("Finding its address", "Reaching it"; semibold 13):
  rows of who (138 px), what came of it and how long (muted), why those
  servers in muted 13/19, then the verdict in semibold 14, what to do,
  "Copy this result" where a tunnel's IT could use it, and "Checked at
  13:24. Nothing was changed." What Crake has stepped aside from is said
  first. Typing something else clears the result. Rejected: a live list of
  every name asked (it shows the other sites opened meanwhile).

- 2026-11-30, the profile editor and what is asked in place: "Close", then
  "Don't save"; "Save and reconnect" tinted until a line changed; "Leave
  without saving?" under the title (it was the footer); the text in
  Crake's own mono and its numbers on the panel. Forget all asks with
  "Keep them" first. The trust question's sentence is ink. Kept: "Don't
  save" still asks "Leave without saving?" (nothing is thrown away by one
  press, critique-2026-10-15, 1); a changed line's tint covers its text
  and the numbers sit close, both the editor component's.

- 2026-11-30, the notices, first run and notifications: the first route
  beside the line, answers as quiet boxes 30 px high and "Not now" as
  muted words, every Copy a word (New tunnel's NixOS line and Settings'
  tray command too), the first run's sizes, and the notification's "Keep
  ACME". `tray-panel.html` changed with it. Kept: the first run's bird in
  its grass, peeking (first-run-bird.html, B); the board drew it still
  until 2026-12-01.
  Not taken: the two-answered notification's own sentences (the app shows
  the log's).

- 2026-11-30, the icons: Settings in the panel's header is General, the
  tick, set; the policy signs, the pin, the gate and the lens are the
  board's drawings. At 15 and 16 px the stroke is 2, as the Panel and Log
  boards and "Icons" here say (the icons board draws 1.8 at every size).
  Eight drawings nothing used left the app. `tray-panel.html`, `log.html`
  and `tunnel-detail.html` changed with it. The gate (From the gateway) was
  not captured.

- 2026-11-30, what the boards and captures laid side by side showed: hosts
  and addresses in mono inside Crake's sentences (`said.rs`), "left alone"
  in the panel's legend, a row's time on its first line, and the log's
  filters as one tinted bar with the rows' marks and the tunnel menu at
  the right. `tray-panel.html` and `log.html` changed with it. Still apart: a
  pin is the icons board's while the Tunnel board draws the older.

- 2026-11-30, settled with the user: sign-in shows six boxes for a code where
  the gateway's own words say six digits and nothing else is taken, one
  field otherwise (`code.rs`, `sign-in.html`, captured the same day, light and
  dark, as the board; "Don't ask on this computer for
  12 hours" and "From your authenticator app" left); New tunnel stays as
  the app is where its boards differ (Import .ovpn hides with another
  protocol, names are chips with Add, "Forget hosts unused for" stays); every
  routed row in the panel offers Undo.

- 2026-12-01, Settings' eight sections laid beside the Settings boards: a
  chip's cross is 16 px, hosts in a setting's words are in mono, and a row
  that can't be changed yet has muted words and only its switch dimmed
  (`settings.html` too). Still apart: the rows' grips and arrows in
  Tunnels, and no words under "When two tunnels answer".

- 2026-12-01, the no-tray note's command is the Notices board's: its own
  box and Copy beside it, one drawing with the leftover notice
  (`controls::command_box`); "Not now" first on its line starts where the
  note's words do.

- 2026-12-01, the first run's bird stands between two tufts
  (`proposals/first-run-grass.html`, A, chosen by the user, who saw that it
  wasn't between the bushes: the grass was still the older, smaller
  bird's). At rest it is sunk and cut by the ground, its base never lifts;
  the peek and its turn stay as chosen in October. Rejected: B, taller
  bushes (busier, the wing a nick at rest); C, no grass; blades across the
  bird (noise at 56 px). A short name a question is about is in mono.

- 2026-12-01, a tab's label is 600 whether it's open or not, its count
  regular in the same face and size (tunnel detail's was 12 px mono, the
  open tab bold, which moved the others when it was pressed).

- 2026-12-01, the open tab's underline is 2 px on the bar's line
  (`controls::tab_bar`; as the bar's border the line was painted over it),
  and New tunnel's Name is 240 px, as its Group. IPsec's key keeps 1 to 1.4.

- 2026-12-01, the log: the search's words 8 px from its sign, a row's time
  on its first line, the list at the canvas's distance under the chart. The
  chart's hint, shown while it's pointed at, is at the right end under the
  axis (until then its empty line held the list 22 px lower).

- 2026-12-01, sign-in: a host in a sentence is in mono; a certificate's
  field says "Password". A name of 28 characters or fewer moves to the next
  line whole, everywhere; a longer one breaks after a dot. The gateway's
  own words are muted on every card (the board of stages draws the code's
  in ink, the board of questions all in muted).

- 2026-12-01, help cards and the trust card: the choices a help card
  explains are semibold and its hosts in mono; the trust card's box starts
  with the gateway. A sentence drawn through `said` has its apostrophes as
  ’ (craked writes the typewriter's mark; copies and the log's file keep
  what was written).

- 2026-12-01, menus (the canvas draws none open): a menu is at least as
  wide as its control, and 180 px; New tunnel's words start under the
  chosen one.

- 2026-12-05, a browser sign-in names the page's host (the user picked E
  with D of design/proposals/sign-in-page-host.html): the row "Waiting
  for you in Firefox" says "on login.nordbank.example" on a line of its
  own, in mono, for every browser sign-in. A container's client asks
  first for a host its tunnel hasn't opened ("The client in nordbank-vpn
  asks to open a page", the host in a box of its own, in mono and ink,
  Open the page and Don't connect quiet, Don't connect focused); a host
  opened once opens at once after that, listed in Edit with Forget. A
  host on another domain than the ones opened before says so ("…'s
  sign-in page is on a new host"). A page on the tunnel's own gateway
  opens at once once Crake knows the client's gateway (not yet).
  Edit's list (design/proposals/edit-sign-in-pages.html, 2026-12-05):
  step 2, under the command's hint, "Hosts whose sign-in pages open
  without asking", the hosts between two lines as tunnel detail's rows (14 px mono, a
  34 px quiet Forget by the first line, 8 px row padding: Edit is a
  form), then the muted "Forget works at once, saved or not: Crake asks you
  again before it opens a page there. Nothing else changes." It goes with the last host.

- 2026-12-06, a client Crake doesn't know, in its own words (the user
  picked B of design/proposals/client-words.html): the box shows what the
  client said since your last answer, in ink, its question last in bold;
  what came before is behind "Show the 14 lines before your last answer"
  (a small action, Hide once open), muted above a `line-strong` hairline
  when shown. The box is at most 12 lines of 19 px, kept at its end, the
  scrollbar over it; the fold closes at each new question. The count is
  the client's own lines, blank ones too, of the last 40 Crake keeps.

- 2026-12-06, a client's question in Crake's own words (the user picked
  A of design/proposals/client-asks.html; B, Crake's own cards with the
  client's words folded, was turned down: it hid "Login failed." on a
  retry). Read from the client's last line (`link::asked`), in order:
  openconnect's certificate question word for word; a yes-or-no form at
  the line's end (`[y/N]`, `[Y/n]`, `(y/n)`, `(yes/no)`); a secret's word
  (the field labelled Password, PIN, Passphrase, Code for a passcode or a
  one-time password, Secret); a username's line alone. That line leaves
  the box. A yes-or-no question is "ACME asks: “…”" (14 px top, semibold)
  over the choice block's Answer yes and Answer no, the muted 13 px "Answer
  no is the client’s no. Don’t connect ends the sign-in." 8 px below; the
  keyboard starts on the form's capital letter, else on neither. The
  certificate is "Trust the gateway’s certificate?" and its sentence over
  Trust it this time and Don't connect, both quiet, the keyboard on Don't
  connect. Small actions (13 px semibold, 8 px apart, 14 px above the
  buttons): Show the certificate, Type the answer yourself, which asks it
  as built, and Answer with the buttons back. Don't connect ends the
  sign-in at every question, the certificate's too (the board called it
  the client's no; sending openconnect "no" would end on a failure card).

- A certificate comes from a file or a smart card, the file first
  (2026-12-01; "System keyring" had nothing to choose and connected
  without one, the user's decision). Editing a tunnel whose certificate
  Crake keeps says "Kept in your keyring" with "Choose another…", as
  IPsec's does. With none in the keyring, sign-in stops at "No certificate
  for ACME", and "Choose the certificate…" opens Edit.

- Added names (2026-12-01; design/proposals/added-names.html, options A, C
  and E). What "Add a host" took is in Pinned, the newest first, over the
  pinned hosts: the pin, "Added by you · every name under it · 4
  addresses", only Forget. A line under the field says what else it takes,
  or in red why it can't take what's typed, which stays there. The tab's
  line: "Pinned hosts and those you added are kept until you forget them."

- Traffic's Right now is a row for each destination (2026-12-01;
  `design/proposals/pointing-and-grouping.html`, B): a name, port and way,
  TCP and UDP together, a nameless host by its address. "2 connections"
  after the name, muted; where it has several addresses "3 connections · 2
  addresses" and an arrow (14 px) that opens them, each with its own count,
  speed and time. Speeds are summed before they're rounded; the time is the
  longest open.
- What was refused is said for 8 seconds in red between the last tunnel and
  the panel's bar of three: the bar is always the foot.
- A dot is teal for a tunnel that's up, red for trouble, grey for off and for
  one still connecting, in tunnel detail as in the panel. A full tunnel's
  Learned tab has no line about keeping: "Everything goes through Globex:
  there is nothing to learn."
- A tunnel through another machine (2026-12-04, built as
  `design/proposals/another-machine.html` and `through-a-machine.html`
  chose, M and O). In the panel the profile line ends " · in acme-vpn",
  the name in mono, cut with the line, unless a line under the row names
  the machine: "Waiting for you" with "Sign in inside acme-vpn.", "Its
  VPN is down" with what waits for it, "Stopped" with Dismiss, the line
  and Start it (a container only), "Starting…" with the dashed head.
  Tunnel detail: Protocol "Its own VPN client", "Container" (or
  "Machine") with its name, the policy box "Your profile, learning as it
  goes." over "The company's check sees acme-vpn, not this computer.".
  Settings shows the machine where others show their gateway. Traffic:
  the machine is a frame in the `line` tone, 6 px wider than the
  tunnel's box each side and below, its name above in mono 12/16, muted,
  cut and whole when pointed at; the lines end at the frame's edges.

Nothing on the canvas is open. Iteration 3, the whole app, has its
inventory: `design/identity-inventory.md` (955 lines from the code,
2026-11-27: two inventories made apart and reconciled against the code;
its proof and counts are in its section 8). Every line is "not seen"
until someone grades it from a picture. Then the redraws, and the build
(`log.html`, `tray-panel.html` and the code change with it).

## Screens

| File | What it shows |
| --- | --- |
| `tray-panel.html` | The main surface: last hour, what Crake did, tunnels with policy ("Your profile · Learn as it goes"), full log / copy for helpdesk. `?moment=first` (the first route's notice), `back` (a tunnel that lost its gateway), `ask` (two tunnels answered), `short` (a short name two tunnels know) |
| `tray-menu.html` | The desktop's own menu, the fallback and the Mac's: the summary line, tunnels with checks, Open Crake, New tunnel…, Settings…, Quit |
| `helpdesk-copy.html` | What Copy for helpdesk puts on the clipboard |
| `new-tunnel.html` | Three steps: server and protocol (auto-detect, AnyConnect/ocserv, GlobalProtect, Ivanti/Pulse, Juniper NC, Fortinet, F5, Array), sign-in method, routing mode |
| `settings.html` | General, Learning, Names (DNS), Privacy & log, Managed by IT, Diagnostics (the report), About; plus Tunnels, first (`proposals/settings-tunnels.html`): the tunnels in traffic order, Edit / Remove…, New tunnel |
| `log.html` | Day chart and decisions as sentences (craked's own), filters, search, Copy for helpdesk. `?pointed=13:21`: the routed row pointed at, with Show in ACME; `?opened=13:21`: its race |
| `tunnel-detail.html` | Facts, policy, today's chart, learned / pinned / gateway hosts with how long each is kept, short names chosen for the tunnel (their tab once there are any: the pin, "expert.corp.acme.internal · chosen at 13:02", Forget), what was added by hand (kept, with the pinned hosts), add a host |
| `sign-in.html` | Browser sign-on waiting, one-time code, couldn't reach gateway |

Open any of them directly in a browser. Add `?dark=true` or `?dark=false` to
force a theme.

## Platform notes (Ubuntu / GNOME)

- The tray uses StatusNotifierItem/AppIndicator. Its native menu can't be
  styled, so the rich panel is Crake's own popover window anchored under the
  icon. Keep a plain native menu as a fallback (the summary line, tunnels
  with check marks, Open Crake, New tunnel…, Settings…, Quit:
  `tray-menu.html`).
- Notifications use the system's. Default: a quiet notification per routed
  host with an Undo action. Optional "crex crex" sound, off by default.
- Passwords live in the system keyring (Secret Service), never in Crake's files.

## Components

- **Primary button** (`button-primary`): the one primary action of a
  screen, filled `primary`, its label `accent-ink`, `rounded.button`.
- **Notice that needs you** (`notice-warning`): tinted `warning-soft`,
  its hairline `warning-line`, the bird's head with the `warning` triangle
  and the `on-warning` "!". Notices' shape: Colors, "Notices".
- **Switch**: the platform's pill (`rounded.switch`), on in `primary`,
  off on `track`.

## Do's and Don'ts

### Do:
- **Do** use `primary` (`primary-dark` at night) for a decision Crake made, the on or chosen state, and the one primary action.
- **Do** set the label on `primary` in `accent-ink` (`accent-ink-dark` at night).
- **Do** fill a selected row with `accent-soft` (`accent-soft-dark` at night).
- **Do** lay windows and the panel on `panel` (`panel-dark` at night).
- **Do** use `surface` (`surface-dark`) for grouped areas, badges and the sidebar.
- **Do** draw hairlines and control borders in `line` (`line-dark`).
- **Do** draw input borders, the chart's baseline and the scrollbar thumb in `line-strong` (`line-strong-dark`).
- **Do** set text in `ink` (`ink-dark`).
- **Do** use `muted` (`muted-dark`) for secondary words, at 4.5:1 or more on `panel`.
- **Do** draw chart volume bars in `bars` (`bars-dark`).
- **Do** draw an off switch's track in `track` (`track-dark`).
- **Do** use `danger` (`danger-dark`) for something stopped or failed, and a destructive action only when it's armed.
- **Do** draw the × on `danger` in `on-danger` (`on-danger-dark`).
- **Do** use `warning` (`warning-dark`) for the triangle on the bird's head: it needs you, nothing has broken yet.
- **Do** tint a notice that needs you with `warning-soft` (`warning-soft-dark`).
- **Do** draw that notice's hairline, and a field's border in it, in `warning-line` (`warning-line-dark`).
- **Do** draw the "!" on the triangle in `on-warning` (`on-warning-dark`).
- **Do** use `nav-hover` (`nav-hover-dark`) for a Settings section pointed at.
- **Do** put mockups on `desk` (`desk-dark`), behind the windows.
- **Do** set reading text in Atkinson Hyperlegible Next, machine facts (hosts, addresses, times, paths) in its Mono.
- **Do** round windows with `window`, the panel with `panel`, groups and cards with `card`, controls and buttons with `control` and `button`, badges with `badge`.

### Don't:
- **Don't** use `primary` or `primary-dark` for information, an acknowledgement, a path in a graph, something under way, or a link.
- **Don't** use `accent-ink` or `accent-ink-dark` anywhere but on `primary`.
- **Don't** use `accent-soft` or `accent-soft-dark` as decoration: only a selection.
- **Don't** put a window on anything but `panel` or `panel-dark`.
- **Don't** use `surface` or `surface-dark` as a second page colour inside a group.
- **Don't** draw a heavy border: `line` and `line-dark` are 1 px hairlines.
- **Don't** use `line-strong` or `line-strong-dark` for a box's outline where `line` would do.
- **Don't** set text in pure black or white: `ink` and `ink-dark` are the inks.
- **Don't** set anything that must be read at a glance in `muted` or `muted-dark`.
- **Don't** draw anything but chart volume in `bars` or `bars-dark`.
- **Don't** use `track` or `track-dark` for anything but an off switch.
- **Don't** use `danger` or `danger-dark` as decoration, or for a destructive action at rest.
- **Don't** use `on-danger` or `on-danger-dark` anywhere but on `danger`.
- **Don't** use `warning` or `warning-dark` for something that broke (that's `danger`), or as an edge on one side of a box.
- **Don't** tint anything but a notice that needs you with `warning-soft` or `warning-soft-dark`.
- **Don't** use `warning-line` or `warning-line-dark` outside that notice.
- **Don't** use `on-warning` or `on-warning-dark` anywhere but on the `warning` triangle.
- **Don't** use `nav-hover` or `nav-hover-dark` anywhere but Settings' sidebar.
- **Don't** draw `desk` or `desk-dark` in the app: it is the mockups' background only.
- **Don't** add a second accent, or a status colour without one meaning of its own; tunnels are told apart by name, never by colour.

## Known gaps

- The code writes more spacing values than the steps above: 27 in all
  (counted 2026-12-06: also 1, 3, 5, 7, 9, 11, 13, 17, 18, 21, 22, 28, 30,
  32, 34, 36, 44). The scale isn't agreed with the owner yet; the steps
  are the code's most used values.
- Type sizes the code writes that Typography doesn't name: 11 (four
  uses, under the 12 px minimum stated there), 16, 18 and 20. The window
  title is 28 in one window and 26 in another (Typography: 26–28).
- Radii the code writes that Shapes doesn't name: 5 (once) and 14 (once).
- The practices' checks don't read GPUI's Rust yet: the drift between
  these tokens and `theme.rs`, and the scale in the code, are checked by
  review only (the kit's ROADMAP has it).
