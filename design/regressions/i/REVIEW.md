# Notifications and recovery · I

Review candidate. Each comparison puts the approved HTML on the left and
the native Crake tray on the right. Open the PNG at full resolution for
type and line work. The gray below the shorter window is outside the UI.

| Case | Light | Dark | Before | First implementation |
|---|---|---|---|---|
| Two meanings | [Choose](refined/light-short.png) | [Defer](refined/dark-later.png) | [Original](original/light-short.png) | [First](first/light-short.png) |
| Two answers | [Paths](refined/light-both-open.png) | [Paths](refined/dark-both-open.png) | [Original](original/light-both.png) | [First](first/light-both-open.png) |
| First route | [Paths](refined/light-route-open.png) | [Undo](refined/dark-undo.png) | [Original](original/light-route.png) | [First](first/light-route-open.png) |
| Ask before routing | [Test](refined/light-ask-open.png) | [Leave it](refined/dark-leave.png) | [Original](original/light-ask.png) | [First](first/light-ask-open.png) |
| Lost gateway | [Retry](refined/light-lost-open.png) | [Retry](refined/dark-lost.png) | [Original](original/light-lost.png) | [First](first/light-lost-open.png) |
| Expired | [Impact](refined/light-expired-open.png) | [Refusal](refined/dark-refuse.png) | [Original](original/light-expired.png) | [First](first/light-expired-open.png) |
| Stopped | [Impact](refined/light-stopped-open.png) | [Failure](refined/dark-fail.png) | [Original](original/light-stopped.png) | [First](first/light-stopped-open.png) |
| No service | [Unavailable](refined/light-service.png) | [Restored](refined/dark-restore.png) | [Original](original/light-service.png) | [First](first/light-service.png) |

[Hover](refined/light-hover.png) · [Pressed](refined/light-pressed.png) ·
[Keyboard](refined/light-focus.png) · [Opening](refined/dark-route-mid.png) ·
[Reversing](refined/dark-route-reverse.png) · [Control measurements](refined-controls.csv)

## What the comparison covers

The HTML blob is `66a459e9ebc7771cca1549c1da3830dca999e08f`. The base is
`4c4b63a75582e9a9d8121b05e1fe743f5fd9ba7a` (H). Both panels are 452 logical
pixels wide at 2×. The native harness extracts `open_panel` options,
uses the placed popup, client frame, production inset and actual Panel,
and collects only the window with the test PID and expected width.
The test channel consumes requests locally. No daemon, VPN, credentials
or system notification is needed. The ordinary and reduced motion sets
each contain light and dark. `mac-` means the composited window; unprefixed
native PNGs are GPUI frames. Pairs use macOS where available. Intermediate
frames use GPUI. HTML animations are paused at 55 ms; native times include
two 25 ms waits plus rendering and scheduling. These aren't synchronized
measurements of animation speed.

The first archive preserves the initial implementation, including its
incorrect focus comparison (the second answer had keyboard focus on the
right), weak approval borders and interrupted signal jump. The review
capture uses keyboard traversal on both sides. The approved page is unchanged.

`review.zip` preserves the next iteration. Its [measurements](controls.csv)
show a 236 px impact link and 286 px first-route link. In `refined.zip`
these are 100 and 69 px, respectively. Both short-name answers are now at
the HTML coordinates within one logical pixel. Focus lands on ACME in both
captures; the native press changes the text and border to teal while HTML
darkens the fill. The native Not now target is about 3 px wider.

The final set has 156 pairs, 216 GPUI frames and 152 Mac window captures.
Of 320 sampled control occurrences, 268 match width and height within
one logical pixel, 48 differ more, and four have no corresponding action.
This counts repeated states and excludes position. The diagrams share the
office windows, bank columns, laptop prompt, server slots, lock, cross,
dashed paths and circular markers. The native charts and badges outside
the diagrams come from live panel components. At the sampled reversal the
native drawing is still being cropped while the HTML drawing is gone.

Lint and the normal build passed. Native tests: 619 passed, three ignored.
The parallel coverage run timed out at Reaching in the existing sign-in
test `a_page_on_another_domain_says_where_it_was_before`. The full coverage
run with `RUST_TEST_THREADS=1` passed at 81% (floor 75%). No timeout or
test was changed. The cause of the one timeout is unknown.

## Differences for review

- The native tray keeps the A3.1 status bird, connection counts, history
  legend and axis, real switches, policies and footer. The proposal isolates
  notices and uses a simpler surrounding tray. Rows and chart samples,
  timestamp labels, order, overall heights and scrolling therefore differ.
  The names, tunnel roles, host and primary 38 ms sample are synthetic.
- The miniatures and route artwork use the proposal's path geometry.
  Labels are native text. Font rasterization, baseline positions, line
  breaks, focus outlines, button widths, padding and border colors differ.
  The native signal uses the G1 easing and an interruptible height fold.
  The retry arrows are static in the native SVG. Native hover and press
  use Crake feedback; the hand cursor and screen reader output need a
  physical check. Long diagram labels truncate; adjacent text and controls
  carry the decision.
- A second answer has no recorded time. The native diagram leaves out
  the illustrative 51 ms. A host without a usable label reads “Host”.
  Recovery shows a second lane only when another tunnel is connected;
  it shows the first such tunnel. Host counts use the current snapshot.
  Try now and Dismiss remain available. Failure wording follows the
  recorded cause, and Diagnostics opens Settings. The actual sign-in
  window handles credentials. The proposal's simulated success and
  rejection buttons aren't production controls.
- [After switching](refined/dark-switch.png), the native action is Undo,
  which returns to direct routing. It does **not** switch back to ACME.
  The move record identifies the destination tunnel but only gives the
  former tunnel's display label in prose. This is the missing action in
  each of the four sets. [Leave it](refined/dark-leave.png) uses the first
  recorded address. [Restore](refined/dark-restore.png) repopulates the tray
  without adding the proposal's fictional service event. The connecting
  row has Cancel without the animated spinner. These differences are open
  for review.
- The browser's notification examples are in `dev/i/html` in the archive.
  The desktop controls layout, action support and lifetime. macOS receives
  plain text. Discreet alerts take no entry data; Say nothing suppresses
  routing alerts. Regular alerts can use the log message and reason.
  No visual equivalence to the browser's desktop mock is claimed.
- Outcomes such as switching, Undo, Redo, reconnecting and restoring the
  service are injected model states. The harness actually clicks the
  disclosure and deferral controls. Request tests separately check actions.
  The live journey is blocked here by the systemd-resolved stub requirement.
  Linux and Windows rendering, real delivery, assistive technology and
  live gateway behavior remain unverified.

## Reproduce on a Mac

Use a clean disposable checkout of the base. Extract `refined.zip` there.
Apply `implementation.patch` with `git apply`. The patch includes the
three authorized deletions from the contract baseline. Run `python3
dev/i/verify.py` with the archives in `design/regressions/i/` to verify
their CRCs, HTML identity, patch application and current review source.
The verification uses a temporary index. `original.zip` requires no
implementation patch. `first.zip` has its own patch and uses the original
HTML captures. Keep each extraction separate.

For a fresh review capture use an empty `dev/i/refined` output location
(move the extracted directory aside), move `dev/i/html` aside, then run:

```sh
swiftc dev/i/window.swift -o dev/i/window
node dev/i/board.mjs
python3 dev/i/run.py
uv run --with pillow python dev/i/measure.py
uv run --with pillow python dev/i/pairs.py refined
```

The pair writer requires a fresh gallery and ZIP location. The capture
runner applies and reverses the temporary main hook around compilation.
Keep the popup active. The original and first captures use the same build
with their own `capture.patch` and helpers, setting `CRAKE_DEMO=log`,
`I_MAC=1`, `I_OUT=dev/i/<run>/<mode>`, `CRAKE_MOTION=off` only for `reduce`
and `I_AFTER=1` only for the implementations. Regenerate the normal build
afterward. The browser helper requires Chrome in `/Applications`.
