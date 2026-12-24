# F1 · Sign-in

Approved [interactive reference](../../proposals/sign-in-f.html?view=story) on the left,
Crake on the right. Each half is 680 physical pixels wide (340 logical at 2×).
The following pairs use the borderless macOS window, captured by window ID
with shadows excluded. The gallery converts the display profile to sRGB;
the archive retains the original PNGs with their profiles.

The captures predate the final contract check. Apply
`gzip -dc design/regressions/f1/after-contracts.patch.gz | git apply`
after the verified implementation patch to reproduce the committed view.
It removes redundant checks on wrapped lines, password labels, code
classification and colour and animation limits. The native tests ran again;
the gallery was not recaptured after those edits.

| State | Light | Dark |
|---|---|---|
| Browser | [Light](light-browser.png) | [Dark](dark-browser.png) |
| Password | [Light](light-password.png) | [Dark](dark-password.png) |
| Refused | [Light](light-refused.png) | [Dark](dark-refused.png) |
| Code | [Light](light-code.png) | [Dark](dark-code.png) |
| Certificate | [Light](light-certificate.png) | [Dark](dark-certificate.png) |
| First page | [Light](light-first.png) | [Dark](dark-first.png) |
| Changed host | [Light](light-host.png) | [Dark](dark-host.png) |
| Failed | [Light](light-failed.png) | [Dark](dark-failed.png) |
| Private report | [Light](light-hidden.png) | [Dark](dark-hidden.png) |
| Connected | [Light](light-done.png) | [Dark](dark-done.png) |

GPUI frames: [Tab](light-focused.png), [mouse down](light-pressed.png),
[Show and Remember](light-shown.png), [long code](light-long-filled.png).
Hover: [quiet](light-hover.png), [primary](light-hover-primary.png),
[Show](light-hover-show.png), [checkbox](light-hover-box.png).

## What the captures establish

* **Matching:** 32 pairs per theme and motion setting, 128 equal outer
  dimensions. The 298 × 96 landscape includes the lock, question marks,
  certificate seal, code strokes, failure cross and success check. The
  gateway stays in place during submission. All 248 matched button samples
  have equal y and height; maximum absolute x difference 0.641 logical px,
  width 0.812 px (GPUI rounds text widths). `button-deltas.json` rows give
  state, control, native minus Chrome x, y, width and height. These samples
  exclude unregistered controls and intermediate submit frames.
* **Refined and checked:** the first-page heading and three lines of body
  text now break at the same words. The previous host uses 13 px mono and
  the punctuation returns to the 14 px body face. The check is thicker.
  The empty box uses Chrome's light/dark edge colours (#767676/#858585),
  changing to #4f4f4f/#acacac on hover. The mark and empty interior are
  white or #3b3b3b. The checkbox and label use the default cursor. Primary
  and quiet hover fills, the pressed quiet fill and settled reversal
  matched RGB samples in both themes and motion modes.

### Deliberate design deviations accepted at the first review

Crake says “that password” because a refusal doesn't
  establish that it came from the keyring. It masks long secret answers
  because a gateway can use a single field for a PIN and a code. Live
  inputs show teal focus, including the final filled digit; HTML uses
  static boxes. Native motion fades incoming contents without retaining
  a picture of the previous credentials. Chrome blends old and new frames.
  Only the new content is rendered; no old credential frame is stored for
  animation. The report fades in and closes immediately. Window height
  follows content.

### Renderer differences and limits

* **Rasterization:** Chrome and GPUI round glyph origins, checkbox edges
  and SVG coverage differently, visible at 2× as single physical pixels
  along some outlines and text baselines. macOS clips the outer corners.
  Original window PNGs carry the monitor profile; GPUI and Chrome frames
  use sRGB. No geometry or ink correction is applied to individual objects.
* **Timing:** both use a 160 ms CSS ease curve with a shortened return from
  the current tint. The two processes don't share a frame clock. At (52,
  height − 94) in physical pixels the light return sample `reverse-4` was
  (253,254,254) in Chrome and (246,251,250) in GPUI. Both finish white.
  This is a measured intermediate difference; exact frame parity is open.
* **Unverified:** identical timing, every pointer shape and every object
  in every intermediate frame, other display scales and physical Linux
  and Windows windows. Synthetic checks cover sign-in, retry, redaction
  and dismissal. No real sign-in, browser launch or VPN journey was used.

## Evidence and reproduction

Start each run with a clean checkout of `766864b` on a 2× Mac. The full
revision is in each zip. `original.zip` contains the exact approved page
(Git blob `0f1bdca0b0aa59aaff67140c18aa26e435b42964`), earlier native
window and Chrome frames. The original fixture forces Remember off and
represents opening by the browser state. It cannot establish defaults.
`first.zip` preserves the line through the seal and early sizing errors.
`second.zip` preserves the missing focus ring (pointer moved after Tab),
whole-scene fade and wrapping. `third.zip` preserves the earlier heading
wrap and larger Show hit area. `review.zip` is the first review. The
unchanged gallery, notes and that archive are in `before-refinement.zip`.
`refined.zip` shows the missing checkbox hover, `final.zip` the intermediate
offset tick and grey edge. `candidate.zip` predates the checkbox helper
extraction; its reduced-motion report captured Close hovered.
**[verified.zip](verified.zip)** contains the current source patch,
separate capture instrumentation, metrics, bounds, frames and helpers.

Extract the original page at `design/proposals/sign-in-f.html`. Extract the
chosen zip under `dev/f1/`. For a fresh run, move the extracted `verified/`
and `html/` elsewhere first. From the root:

```sh
git apply dev/f1/implementation.patch
node dev/f1/board.mjs
swiftc dev/f1/window.swift -o dev/f1/window
git apply dev/f1/capture.patch
CRAKE_DEMO=1 CRAKE_SHOW=detail:acme CRAKE_MOTION=off F1_MAC=1 F1_OUT=dev/f1/verified/reduce nice -n 19 cargo run -p crake --bin crake --features gpui-kit/test-support >dev/f1/verified.log 2>&1
CRAKE_DEMO=1 CRAKE_SHOW=detail:acme F1_OUT=dev/f1/verified/no-preference nice -n 19 cargo run -p crake --bin crake --features gpui-kit/test-support >dev/f1/verified-moving.log 2>&1
git apply -R dev/f1/capture.patch
mkdir -p design/regressions/f1
uv run --with pillow python dev/f1/pairs.py
```

Use the archived capture patch with its own source. For `original` skip
the implementation patch. Earlier captures omit the Swift and gallery
steps and `F1_MAC`, using their own output names (`before`, `first`,
`second`, `third`); `first` used reduced motion only. The review helper
uses the production window options, bypasses engine startup and replaces
URL dispatch with an assertion. It sends clicks, key presses and pointer
events to the synthetic window. `submit-mid` is requested 65 ms after
Continue, `submit-end` another 240 ms later. `reverse-2` and `reverse-4`
sample hover before and after the pointer leaves. Scheduling, blink and
animation phase can vary. Only in `review.zip`, use `display-pairs.py`
to convert the display profile. The verified helper includes that step.
