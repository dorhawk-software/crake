# Tunnel detail · E1

Approved HTML Git blob `684b0cae1c2b13052f57203ae324f834d7c971c8`.
[Earlier native renders and reconstructed shield patch](before-shield.zip)
preserve the empty shields seen in the original cursor run. Apply
`before.patch` to this commit to reproduce the icon defect. The earlier
window was also 2 px shorter and used app buttons; the patch isolates
the shield change. The archive predates the final Mac captures below.

[Before the timeout fix](before-timeout.zip) contains the failing
`path.rs`, the two Mac frames and their capture helpers. Replace
`crates/crake/src/tunnel_detail/path.rs` at this commit with that file
and run `cargo test -p crake --bin crake only_a_reported_timeout`.
The old fixture supplied the desired sentence directly. The new one
supplies a synthetic openconnect exit reason in craked’s format. Only
an explicit connection timeout on the final line produces this marker.
Other errors keep their own wording. A live gateway was not tested.

[E1 in Chrome](../../proposals/tunnel-detail-e.html?layout=path) is on
the left. The right side is the running Crake demo captured by macOS,
including the system buttons on the left. Both are 900 logical pixels
wide at 2×. The Mac title bar is 7 logical pixels shorter. The zoom
button is disabled because this window fits itself to its contents.

Mac window only: [Light](light-live-macos.png) · [Dark](dark-live-macos.png)

| State | Light | Dark |
|---|---|---|
| Connected | [Compare](light-live.png) | [Compare](dark-live.png) |
| Details | [Compare](light-details.png) | [Compare](dark-details.png) |
| Selected event | [Compare](light-selected.png) | [Compare](dark-selected.png) |
| Failed | [Compare](light-failed.png) | [Compare](dark-failed.png) |

[Frames and capture helpers](frames.zip) · [Dimensions](measurements.csv) · [Ink bounds](type.csv) · [Cursor readings](cursors.txt)

## Measurements with the same header height

Alongside the eight Mac window captures, the archive contains a separate
set of 40 comparisons with Crake’s own window buttons. This keeps the
title bar height aligned with the proposal for the CSV measurements.
The set includes connecting, switched off, pinned, gateway, short
names and adding a host. Each state was captured in both themes with
motion enabled and reduced. The images sample the moving dots at
independent times. They don’t measure the duration of a transition.
The measurements report logical pixels and mean absolute RGB channel
differences over the common area of the two images.

36 of these 40 pairs match in width and height, including the 900 × 850
connected window. In the four Add a host pairs Crake uses 27 extra
pixels to explain the accepted patterns. Across 24 samples of text and
illustrations in the connected view, the largest difference in position
was 1 logical pixel and the largest difference in size was 0.5 px.
The comparison script also checks for ink inside both shields, away
from their outlines, in the connected view with either title bar.

The temporary A3.1 GPUI probe recorded Arrow on the computer drawing,
Crosshair over the bars and PointingHand on a decision, the header
controls, a tab, a host name, Pin, Forget and Add a host. The OS draws
the cursor separately. These readings were taken before the final
2 px adjustment to the policy section.

## What the app knows

- The daemon reports how long the tunnel has been connected. It has no
  gateway reply time or last connection time for a switched-off tunnel.
  The failure note uses the daemon’s explanation. Only an explicit
  report of no gateway answer puts a cross on the first leg.
- The fixture aligns the span, traffic and decision positions with
  E1’s 09:00–14:07 sample. The clock labels and learned times on the
  native side use the local clock. The app groups nearby decisions and
  offers Show in log for the latest entry in a group.
- Crake keeps Forget all and counts a learned host that was pinned once,
  under Pinned. Its row is still visible under Learned. Add a host
  retains the live explanation of wildcard patterns.
- Undo can recreate a user’s saved entry or short name. After forgetting
  a learned address, Pin address is a new choice. The daemon can’t
  reconstruct the original learning event from a forgotten address.
  The notice replaces the retention explanation so the rows below a
  forgotten host can fold up without jumping.
- E1 uses the shield and title to return to Tunnels. Crake also has a
  close button where the system doesn’t provide one. The native gateway
  rows keep their source label, and the Pinned tab preserves the order
  in which the daemon lists saved entries.

## Reproduce on macOS

Extract the helpers to `dev/e1/`. From the repository root run
`node dev/e1/board.mjs` and repeat with `MOVING=1`. Apply
`git apply dev/e1/capture.patch` and run
`CRAKE_SHOW=detail:acme CRAKE_DEMO=1 CRAKE_MOTION=off E1_OUT=dev/e1/matched cargo run -p crake --bin crake --features gpui-kit/test-support`.
Repeat without `CRAKE_MOTION=off` and set `E1_OUT=dev/e1/moving`.
For the Mac pairs, compile `swiftc dev/e1/window.swift -o dev/e1/window`
and repeat the first capture with `E1_MAC=1 E1_OUT=dev/e1/mac`. This
opens the demo and captures only its window by ID.
Reverse the instrumentation with `git apply -R dev/e1/capture.patch`.
Run `uv run --with pillow python dev/e1/review.py` for the comparisons.
