# G1 · Decision log · approved

[Approved interactive HTML](../../proposals/decision-log-g.html?view=inline) on
the left, the running Mac window on the right. Open the PNGs at full size.
Each side is 1,960 pixels wide. The shorter side has transparent space below
it. Nothing is scaled or stretched to make the two heights match.

| State | Light | Dark |
|---|---|---|
| Direct and tunnel attempts | [Light](light-race.png) | [Dark](dark-race.png) |
| Pointer over the sentence | [Light](light-row-hover.png) | [Dark](dark-row-hover.png) |
| Pointer leaves | [Light](light-row-out.png) | [Dark](dark-row-out.png) |
| Chart inspection | [Light](light-plot.png) | [Dark](dark-plot.png) |
| Three misses | [Light](light-group.png) | [Dark](dark-group.png) |
| Lost gateway | [Light](light-lost.png) | [Dark](dark-lost.png) |
| Refused directly | [Light](light-refused.png) | [Dark](dark-refused.png) |
| Name lookup | [Light](light-dns.png) | [Dark](dark-dns.png) |
| Undone | [Light](light-undo.png) | [Dark](dark-undo.png) |
| No matches | [Light](light-empty.png) | [Dark](dark-empty.png) |
| Previous day | [Light](light-yesterday.png) | [Dark](dark-yesterday.png) |
| Helpdesk preview | [Light](light-report.png) | [Dark](dark-report.png) |

## What was checked

The HTML blob is `0ddfd37159de6ae238be7f3dea7f49004455f83c`. The native
base is `dd7720b`. `final-reference.zip` and `verified.zip` contain the two
sets of full-resolution captures. Each theme and motion setting has 27
paired states. The native archive also includes intermediate frames,
the tunnel menu, keyboard focus, the bottom of the list and 54 captures
by macOS window ID. The gallery converts the display profile to sRGB;
original profiles are in the archive. GPUI-only frames omit OS chrome.

The fixture reads the three days and byte series from the proposal.
Today ends at 14:07. The loss is at 12:40:18, recovery at 12:41:00, so the
displayed minutes and the recorded 42-second outage agree. No engine
starts. The sample names, addresses, answers and report are synthetic.

The control measurements cover Help, tunnel, day, zoom and grouping
where present. Each `control-deltas.json` row is state, ID, then native
minus HTML x, y, width and height in logical pixels. Across 384 samples
outside DNS, Undo and the four transition frames the maximum absolute differences were
1.625, 1.5, 2 and 0 respectively. The 2 px width difference is the
two-days-ago picker. All 500 measurements are retained. In the two
scrolled states the chart and its controls were 458 px above their
positions in the full-page reference.

`summary-deltas.json` compares the Today sentence buttons in display order.
Across the same settled, unscrolled states, 656 measurements matched x, y
and height exactly. Width differed by at most 0.672 logical px. The full
944 measurements include scrolled and moving states. Earlier days and the
mouse-down frame have no sentence measurements. The regression test
checks the button starts after the time and rail and the badge keeps its
bounds when the pointer enters. The first rail fades in over 22 px.

The chart, tick pairs, hollow circles, axis, baseline, count labels,
row signs, outage line, illustration layers, lane ends, badges and
grouped times were inspected in the captured states. The tests exercise
keyboard selection, revealing a filtered decision, a search by local time,
repeats, earlier days, short-name questions, the report and the motion
curve. These checks do not establish pixel equality for every object.

## Accepted behaviour

- The normal Mac window keeps the system buttons and the title moves
  right to clear them. The 980 × 860 test window scrolls below the
  filters. The HTML grows with the list (1,318 px for the open race).
  DNS and Undo are shown after scrolling in Crake. The browser dialog
  centres on the browser viewport; the native dialog centres on Crake.
- Crake lists retained dates, omits the sample-day count, and shows
  “No traffic recorded” when it has no samples. It groups consecutive
  misses only if the stored host list, message, reason and tunnel agree.
  The report uses Crake's existing redaction wording, including “a host”.
  The native host link opens tunnel detail; the HTML uses a sample dialog.
  The native window, scrolling, retained dates, grouping, redaction and
  real tunnel navigation were accepted at the first review.

## Accepted rendering and motion differences
- Atkinson glyph rasterization, rounded corners, fractional text widths
  and line wrapping can differ. The native menu, focus ring and scroll
  indicator use GPUI. Machine-specific reasons retain host highlighting.
  A row lights on hover, focus or expansion. Its summary and tunnel
  action are separate tab stops. The outer window gutters do not activate
  the summary. Keyboard focus can keep the badge visible after pointer exit.
- The filter sheet and row height use 220 and 240 ms and the proposal's
  cubic curve. Filters and grouping fold the measured result area as a
  whole. Crake crossfades outgoing, inert entries under the new controls
  over 190 ms. HTML only reveals the new list and also redistributes a
  batch's height across its members. Crake keeps the new controls live.
  Row tint uses 160 ms CSS ease, shortened on reversal. Reduced motion
  skips the fades and folds.
  The capture scripts request intermediate frames at different points
  in the frame cycle. The images show the direction and interruption,
  not identical elapsed times. `bounds-moving.txt` records the frame number
  and elapsed milliseconds after dispatch. In light mode the Left alone
  result measured 570, 320.5, 158.5 and 86 px at 27, 54, 102 and 229 ms.
  The interrupted Routed selection went from 697 to 580 px, then back
  through 673 and 773.5 px. Exact timing, every pointer boundary and every focus transition
  remain unverified.
- Loading and disabled states have no equivalent in this in-memory list.
  Clipboard failure, physical Linux and Windows cursors, and the live
  gateway journey were not exercised. The test clipboard is in memory.

## Reproduce on a Mac

Use a clean checkout of `dd7720b` with the project toolchain, Chrome,
Node, Swift and screen capture permission. Run from the repository root.
Extract `final-reference.zip` and `verified.zip` there. Both contain identical
copies of the proposal. The capture patch only instruments the demo build.

```sh
git apply implementation.patch
git apply dev/g1/capture.patch
swiftc dev/g1/window.swift -o dev/g1/window
node dev/g1/board.mjs
CRAKE_DEMO=log CRAKE_SHOW=log CRAKE_MOTION=off G1_MAC=1 G1_OUT=dev/g1/replay/reduce nice -n 19 cargo run -p crake --bin crake --features gpui-kit/test-support >dev/g1/replay.log 2>&1
CRAKE_DEMO=log CRAKE_SHOW=log G1_OUT=dev/g1/replay/no-preference nice -n 19 target/debug/crake >dev/g1/replay-moving.log 2>&1
git apply -R dev/g1/capture.patch
uv run --with pillow python dev/g1/pairs.py replay
```

For the archived frames, copy `bounds.txt` and `bounds-moving.txt` to
`dev/g1/verified.log` and `dev/g1/verified-moving.log` and run the
last command with `verified` instead of `replay`. The helper writes
the pairs under `dev/g1/pairs` and gallery selections here. Create this
directory first on a checkout without the gallery.

## Earlier evidence

The commit hook found redundant guards after approval. To reproduce the
committed source, apply `after-contracts.patch.gz` with `gzip -dc` piped
to `git apply` after `implementation.patch` and before instrumentation.
Both motion modes were recaptured. All 142 reduced-motion PNGs, including
the 54 window captures, matched the approved RGB pixels exactly. The
timed frames use a live clock and aren't claimed to match pixel for pixel.
The final timestamp argument and nonempty-day lookup simplifications
were tested after that capture. The patch includes both.

`before-refinement.zip` preserves the first review's notes, gallery,
100 pairs and hashes of `candidate.zip` and `reference.zip`. The
`refined.zip` intermediate build still had a 3 px offset after grouped
attempts. `final.zip` corrected the total height but spaced the inner
timestamps 23 px apart. `verified.zip` restores the 25 px spacing by
sharing the gap between the explanation and its times.

Use each archive in its own clean checkout. Each has its own helpers
and `revision`; apply its own implementation patch, then capture patch.
Use `original.zip` for the old implementation (skip the implementation
patch). The early helpers use fewer states and the older HTML capture
sequence. Never apply two implementation patches together.

- `original.zip`: the old log and unchanged proposal, with matching data.
- `first.zip`: short timing lanes, wrong chart proportions, old signs,
  a solid outage line and an underlined host link. Some OS captures
  show a stale frame; use the raw GPUI captures to inspect the intended state.
- `second.zip`: the capture helper requested a frame outside paint and
  aborted. It contains only the first raw frame.
- `third.zip`: refreshed Mac frames, still with the wrong timing lanes,
  old signs and inconsistent outage seconds.
- `fourth.zip`: corrected lanes and outage, highlight clipped at both ends.
- `fifth.zip`: inset highlight and moving selection. The chart hint
  encroached on the repeat control.
- `review.zip`: the hint overlap on inspection and the wider date
  picker. `candidate.zip` moves the hint into the axis and uses
  “Two days ago”. All archives passed ZIP integrity checks. Each
  implementation and capture patch applied in order against its base.
