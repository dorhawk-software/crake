# Crex crex · 24 December 2026

These enlargements compare native Crake before (left) and after (right).
The reference is the legend in `a5101ad`, preserved as `reference.rs`.
The HTML remains unchanged. The separate HTML/native review for Notifications
is in `../i/` and predates this correction.

`defective.zip` and `final.zip` each contain 18 macOS window images and
24 GPUI renders (numbered suffixes), at 2×, with both appearances. `before.zip`
and `restored.zip` preserve the earlier passes. All four passed ZIP integrity
checks. The capture helper uses the application's window options, demo data
and test input. The system clock moves between runs: timestamps, chart
positions (especially tunnel detail), and animation phase can differ.
The plots use fixed crop coordinates. The boards use nearest-neighbour
enlargement, with no adjustments to the strokes.

`measurements.csv` uses physical pixels, green minus red ≥ 32. In all six
settled samples the widths went from 6/4 to 6/6, heights from 20/18 to
22/16, and bottom offset from 5 to 0. Gap: 4 throughout. Scaled SVGs can
have partial edge pixels. Plotted events retain their tall heights. The
two beats start separately; the ratio applies at rest. The first light
sample's visible bottom is one physical pixel higher during the fade.

The icon boards cover the tray decision, log filter, decision and story,
Traffic graph and legend, tunnel legend and host, Settings connection,
Learning and About. The Traffic table shares the graph asset. The old
line-routed asset is checked in source. The tray bird's diagonal call,
notification sound, checkmarks, pins and gateway drawings are separate
symbols. No desktop notification delivery, other operating systems,
assistive technology or exhaustive interaction and reversal pass was
verified here. The log shows a selected event.

## Reproduce

In a disposable checkout of `4c4b63a75582e9a9d8121b05e1fe743f5fd9ba7a`,
extract the `dev/crex/` members of the chosen ZIP at the repository root.
Apply `git apply dev/crex/defective/source.patch` for the defective build
or `git apply dev/crex/final/source.patch` for the corrected build.
`crex.patch` also takes the former to the latter, verified with a temporary
Git index. Apply `guide.patch` after the correction for the final guide
table. It only changes documentation.

On macOS with a 2× display and window capture permission, run
`python3 dev/crex/run.py repeat` with a fresh output name. The script
temporarily instruments the demo entry point, builds, reverses the patch
and captures the application's own windows. The ZIP also contains old
working helpers; do not run `icons.py` to reproduce a snapshot.

For the archived comparisons, keep this evidence directory, extract
`dev/crex/defective/*` and `dev/crex/final/*` from their respective ZIPs
in the corrected checkout with the guide patch, then run from the root:

```
uv run --with pillow python design/regressions/crex/compare.py
uv run --with pillow python design/regressions/crex/growth.py
```

The first checks the source, recreates the boards and measures the legend.
The second reads the final ZIP directly and checks growth, spacing,
widths and baseline in samples 0, 2, 5 and 15. Sample numbers are loop
indices; rendering adds time to each 28 ms wait.
