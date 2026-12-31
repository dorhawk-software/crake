# Settings H · native review

> This compares the version of 24 December 2026. The design was corrected
> on 31 December: "See it with" shows another value without changing the
> setting, the wording says what would happen, and teal marks choices
> only. The app follows the corrected page; the pictures below show the
> earlier one.

The approved [interactive H](../../proposals/settings-h.html?layout=story)
is on the **left** of each pair. The **right** is Crake. Open the PNG
at full resolution to inspect the letters and drawings. Grey fills the
unused area under the shorter window. No content was stretched to fit.

| Section | Light | Dark |
|---|---|---|
| Learning | [Wait](light-learning.png) · [two examples](light-multiple.png) · [invalid exception](light-invalid.png) | [Wait](dark-learning.png) · [two examples](dark-multiple.png) · [invalid exception](dark-invalid.png) |
| Keyboard | [Wait focus](light-focused.png) | [Wait focus](dark-focused.png) |
| Names | [Private](light-names.png) · [unknown](light-unknown.png) | [Private](dark-names.png) · [unknown](dark-unknown.png) |
| Tunnels | [Order](light-tunnels.png) | [Order](dark-tunnels.png) |
| General | [Startup](light-general.png) · [search](light-search.png) | [Startup](dark-general.png) · [search](dark-search.png) |
| Privacy & log | [Redaction](light-privacy.png) · [clear](light-clear.png) | [Redaction](dark-privacy.png) · [clear](dark-clear.png) |
| Managed by IT | [Scope](light-managed.png) | [Scope](dark-managed.png) |
| Diagnostics | [Actions](light-diagnostics.png) · [sample](light-report.png) | [Actions](dark-diagnostics.png) · [sample](dark-report.png) |
| About | [Route](light-about.png) | [Route](dark-about.png) |

## Evidence and reproduction

Base: `0453a90` (G1). The reference blob is
`e61c5e16d030ab9654d2f9f369f6885ffa547feb`. Each archive containing a
`revision` includes the exact reference, capture helpers and the native
frames. `implementation.patch` is relative to that base, independently
for each archive. The original needs no implementation patch.

* `original.zip`: previous Settings, eight sections and original HTML runs.
* `first.zip`: first pass, reduced motion. The previous presentation of
  Tunnels, Privacy and About is still visible.
* `second.zip`: both modes. The landscape export duplicated an SVG stroke
  attribute. Both buildings were missing. The DNS pictures were oversized,
  and only one example could be open.
* `third.zip`: buildings restored and multiple examples possible. The
  capture retained the internal scenario going into dark mode. It also
  shows the old spring timing, oversized example buttons and the earlier
  Managed and Diagnostics layouts.
* `review.zip`: before keyboard refinement. `review-html.zip` contains the
  matched reference series and DOM measurements. `review-reduce.zip` and
  `review-no-preference.zip` hold the pairs and control measurements.
* `final.zip`: current build, with search focus on the matching control.
  `final-pairs.zip` contains 136 comparisons and 660 control observations.
  Its 68 real window captures include the search target and focus after
  three Tabs. The earlier helper moved the mouse after Tab, hiding the
  ring. Every common reduced-motion image except `focused` matched the
  review run in RGB. `stale-window.zip` preserves a discarded capture
  attempt against the final implementation: the Mac returned the same
  initial window throughout, so only one copy per theme was retained
  alongside the offscreen renders and that attempt's `capture.rs`.

Unpack one native archive in a disposable checkout of its base, preserving
paths. Build the small window lookup helper on macOS and run from the root:

```sh
git apply implementation.patch  # omit for original
git apply dev/h/capture.patch
swiftc dev/h/window.swift -o dev/h/window
CRAKE_DEMO=log CRAKE_SHOW=settings H_MAC=1 CRAKE_MOTION=off H_OUT=dev/h/repeat/reduce nice -n 19 cargo run -p crake --bin crake --features gpui-kit/test-support >dev/h/repeat.log 2>&1
CRAKE_DEMO=log CRAKE_SHOW=settings H_OUT=dev/h/repeat/no-preference nice -n 19 target/debug/crake >dev/h/repeat-moving.log 2>&1
git apply -R dev/h/capture.patch
```

Use a 2× Mac display with screen recording permission, system motion
enabled, Chrome installed and Crake's usual build dependencies. For the
review series run `node dev/h/board.mjs` then
`uv run --with pillow python dev/h/pairs.py repeat`. `dev/h/verify.py`
checks the archives in `design/regressions/h` against a temporary Git index.
The helper injects the synthetic model before engine startup, disconnects
the request channel and simulates responses. Saving and failure are
fixture states. No report is sent. The capture uses production window
options. `mac-` files are window-only captures. Other native images are
GPUI renders. Timed frames use independent clocks; their names identify
the requested action, not an identical animation timestamp.

## What matches

The eight sections use the approved order. The examples distinguish a
direct reply, a pending test, a tunnel reply, two replies, DNS recipients
and redaction. The route and landscape outlines come from the approved
SVGs; `art.mjs` extracts them, leaving text and the moving dot to GPUI.
The DNS locks, labels, provider router, office, two building interiors,
machine, server, page and redaction bars were checked visually. This is
not a claim of identical rasterisation.

In the review series, 404 settled observations of the four wait choices,
the two selectors and the scenario buttons matched x, y, width and height
to within one logical pixel. Count each observation once per state,
theme and motion setting. The 660 measurements also include the sidebar
search and frames labelled slide, reverse, fold or unfold. Search is
192 × 34 at x 17; y is 101 instead of 65 because of Mac window controls.
The Learning selectors start at x 840 and 917. The second row's selector
travels between y 378 and 179. In light mode the captured fold and
reversal were at 229 and 320; reduced motion landed at 179 and 378.
The final run repeated the 404 measurements within one pixel. Its timed
light frames were at 231 and 317.5.

## Differences for review

* **Window and platform.** Crake keeps its 1040 × 820 scrolling Mac
  window, traffic lights, menu bar terminology and actual appearance
  selection. HTML grows to fit its contents, including 882 px with
  two examples. The native window scrolls in that case. The package
  determines whether Crake checks for a newer version.
* **Production actions.** Tunnels retains host counts, ownership,
  Edit, Remove, connection switches and navigation to real detail and
  setup windows. The board expands synthetic profiles inline. The
  narrower space changes badge, grip, arrow and switch positions. Native
  landscape choice uses management status. The grip moves an entry
  up one place or moves the first entry down. Dragging can move it farther.
* **Examples.** The policy menu affects the real setting in Learning
  and Tunnels. The comparison uses a fixed synthetic ACME then Nordbank
  example. The board also changes the example order and participants
  when its profiles move or disconnect. Native examples do not follow
  live profile availability or order. The sample report uses synthetic
  history, even after clearing the real log.
* **Information kept in the app.** Additional help, the log path, the
  managed badge, the real report action, save status, privacy reminder
  and terminal command remain. About includes version, release notes,
  safety answers and support. This changes spacing, line breaks and the
  amount of content. The native picker and removal cross use Crake's
  existing icons and button borders. Some DNS labels are muted and the
  managed file has an extra divider.
* **Rendering and input.** GPUI and Chrome differ in text shaping,
  wrapping, antialiasing and shadows. The Mac capture also carries the
  display colour profile. The dot travels on entry, the selected sheet
  uses 220 ms and the example folds use 240 ms with G1 easing. The
  switches use Crake's spring. Native section changes, the example fade
  and repeated dot motion do not reproduce every HTML transition.
  The hover and held wait states share the same teal text.

## Limits

These are synthetic local captures and request tests. They do not prove
live VPN behaviour, OS login integration, real report collection, screen
reader announcements, every pointer boundary, every animation frame,
or physical Linux and Windows rendering. Native-only `menu`, `saving`
and `failed` are in the native archive. UI comparisons cover the
recorded states, not every possible profile, text length or interaction.
