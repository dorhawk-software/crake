# Traffic · B host inspection and C layout

Chrome on the left, macOS GPUI on the right, both at 2×. Open at full size.

| State | Light | Dark |
| --- | --- | --- |
| Overview | [Pair](light-rest.png) | [Pair](dark-rest.png) |
| ACME selected | [Pair](light-route.png) | [Pair](dark-route.png) |
| Host picker | [Pair](light-picker.png) | [Pair](dark-picker.png) |

[Ink bounds](type.csv) · [Full frames, cursor readings and capture helpers](comparison.zip)

[Timing comparisons](timings.png) show 38 ms, 61 ms and 1.5 s replies
in both themes. The answer line grows with elapsed time, capped to keep
the dot inside the lane. The number gives the measured time. The archive
also includes the paused and resumed graph. Its header explains how to
read the current mode: dot speed while moving, line thickness while still.

The archive pairs ten states in each theme with motion on and reduced:
overview, filtered, Show all, picker, Escape, wire hover, chart inspection,
destination hover, route hover and a direct host. The fixture uses the
board's ten destinations and rates. Native measurements come from a hidden
Metal window. The board uses `design/proposals/tray-redesign.html` at 920 px.

With reduced motion both frames measure 920 × 905 logical pixels. The
328 px graph starts at y=58, the 128 px chart at 386, the host field at
562 and the rows at 572. Across 17 ink samples in each theme the largest
differences were 1 px horizontally, 2 px vertically and 2 px in width.
The caret and timing occupy the same positions. Show all and Escape
returned to the original reduced-motion frame in both themes.

## Differences to review

- The native title leaves room for macOS window buttons. Live totals and
  Details stay available. Details opens the connection and rule tables.
  The native header stays level when Pause motion appears. The board adds
  6 px in that state, making its frame 911 px tall.
- Native packets follow measured rates. The board runs one packet per
  line. The native chart scales to the busiest sample, advances with the
  clock and shows rates under the crosshair. The board draws fixed heights.
  These are settled interaction frames; packet phases vary.
- The picker holds the live list's order from the moment it opens.
  Choosing a destination scrolls its row into view. The board uses a fixed order.
  A direct connection alone cannot prove that the site replied. The app
  states which way it goes. Timing lanes need a recorded race. Undo needs
  a matching single-address decision and a connected tunnel.
- The cursor log uses the A3.1 diagnostic print in a local GPUI copy.
  On entering a wire the cursor changes from Arrow to PointingHand on
  redraw. The chart selects Crosshair. The OS draws the physical cursor.
  The probe and the capture entry point are absent from the normal build.

## Reproduce locally

Extract the archive into `dev/bc/`. From the project root, run
`node dev/bc/board.mjs` and `MOVING=1 node dev/bc/board.mjs`.
Apply `git apply dev/bc/capture.patch` in a clean checkout. Run
`CRAKE_DEMO=1 CRAKE_MOTION=off BC_OUT=dev/bc/matched cargo run -p crake --bin crake --features gpui-kit/test-support`
and repeat without `CRAKE_MOTION=off` using `BC_OUT=dev/bc/moving`.
Reverse the capture patch with `git apply -R dev/bc/capture.patch`.
Run `uv run --no-project --with pillow python dev/bc/review.py` for
the pairs and measurements. Ordinary GPUI omits cursor logging.
