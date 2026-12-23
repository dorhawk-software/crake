# A3.1 tray comparison · 23 December 2026

The left side is Chrome rendering the approved A3.1. The right side is
Crake's GPUI panel rendered by Metal on macOS. These are **demo states**:
the capture sets the in-memory model, including lost connection and Undo.
No gateway or system service was involved. Open at actual size (2×).

[Light hover](light-details.png) · [Dark hover](dark-details.png) ·
[Other states and capture files](comparison.zip) · [Ink measurements](type.csv) ·
[GPUI cursor selections](cursors.txt)

## What changed

| Object | Before | Approved and corrected, logical px |
|---|---|---|
| Default panel | 452 × 819, including an extra demo record | 452 × 670 |
| Settings | 36 square | 32 square at 403,13 |
| Last hour | 418 × 96 at 17,89 | 418 × 86 at 17,85 |
| Detail highlight | 368 × 58, stopped before the switch | 434 × 59 at 9,177, behind the switch |
| Switch target | 46 × 26 | 46 × 36 around a 46 × 26 track |
| Decision gutter | 46 | 40 |
| Footer | Three equal columns, y=774 | 1:1:1.2, y=625, height 44 |

Both themes have 14 matched states: rest, details, keyboard focus, switch,
settings, footer, decision, routed tick, left-alone circle, traffic bar,
all off, full tunnel, lost connection and Undo. The last four heights are
659, 659, 777 and 710 respectively. The long-host examples are native-only
stress cases. The regular and reduced-motion captures had identical settled
RGB pixels on this run. This checks endpoints, not every intermediate frame.

- **Edges and lines:** compare the panel corners, the switch outline and
  focus ring, the gap before the switch, the timeline and footer dividers.
  The selected tick ends at the continuous baseline. Chrome's outline
  extends below it. The native plot lays out real minute buckets and
  elapsed times, so bar and decision centres can differ from the illustration.
- **Icons and text:** compare the bird, settings sliders, legend, policy
  shields and people, lock, chevron and decision marks. `type.csv` measures
  the left edge and width of each default English line or label in logical
  pixels from 2× crops, using a luminance difference above 68 from the
  crop background. It also includes the bird and settings. Maximum observed
  differences: 1.5 px in left position and 2 px in width. GPUI and Chrome
  round glyph positions and baselines differently. The demo uses local time.
- **Wording:** “Redo” restores the route immediately. The proposal's
  “Allow learning” would promise a different result. “May be unreachable”
  avoids claiming that a lost gateway proves every host is down.
- **Pointers:** a temporary local GPUI 0.3.12 probe read the rendered
  frame's selected cursor after simulated mouse moves. Headless layout
  coordinates differ from the Metal captures. The legend, plot and axis
  select Crosshair; details, switches, settings, decision row (including
  gutter), timestamp, Undo and footer select PointingHand. The summary and
  gap between controls returned Arrow. The OS draws the cursor separately
  from the frame. The probe is absent from the build. The `a31_` tests
  check hit areas, clicks, keyboard operation and linked inspection.

To recapture the correction in a disposable copy of this tree with
Practices 1.40.0, on a 2× Mac with Chrome, Node, Rust and uv:

```sh
unzip design/regressions/a31/comparison.zip 'dev/a31/*'
git apply dev/a31/after.patch
node dev/a31/board.mjs
CRAKE_DEMO=1 CRAKE_MOTION=off A31_OUT=dev/a31/verified cargo run -p crake --bin crake --features gpui-kit/test-support
uv run --no-project --with pillow python dev/a31/review.py verified
git apply -R dev/a31/after.patch
```

`dev/a31/review` contains the side-by-side crops. The archived captures
precede the final change to extend pointer handling across the chart
and decision gutter. The pointer walk and regression tests cover that change.

## Reproduce the original defect

`before.zip` preserves the implementation reported on 2026-12-23 and its
approved HTML, including the picker stylesheet. `before.patch` is relative
to Crake `0cb02b6e6dc5be0eff64cea02452bbd57f419815`. The separate
`capture.patch` adds only a development entry point. The archive includes
both light and dark 2× renders of the ACME hover from Chrome and GPUI.
The approved highlight extends behind the switch. The defective one ends
12 logical pixels before it. The buttons should still act independently.

From the Crake root on macOS, with Chrome, Node and the Rust toolchain:

```sh
casefile="$PWD/design/regressions/a31/before.zip"
work=$(mktemp -d)
git archive 0cb02b6e6dc5be0eff64cea02452bbd57f419815 | tar -xf - -C "$work"
cd "$work"
unzip "$casefile"
git apply before.patch
# Interactive reproduction, without a daemon:
CRAKE_DEMO=1 CRAKE_SHOW=panel CRAKE_APPEARANCE=dark cargo run -p crake --bin crake
# Quit the demo. Capture the HTML and the same panel using a hidden Metal window:
node dev/a31/board.mjs
git apply capture.patch
CRAKE_DEMO=1 CRAKE_MOTION=off A31_OUT=dev/a31/before cargo run -p crake --bin crake --features gpui-kit/test-support
```

The capture waits for stable frames. Compare `dev/a31/{approved,before}`
at the same display scale. Demo times follow the local clock; the HTML
uses fixed times and illustrative traffic. The archive contains no user
settings or gateways. It excludes the separate Practices update.
