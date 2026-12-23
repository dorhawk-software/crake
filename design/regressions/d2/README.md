# New tunnel · D2

[Original approval copy](approved.zip), Git blob `bcdb1df2d5ae92af17c6105b8735aaea58644ab7`.
Only the review stamp changed after approval. On 23 December the 720 px
Chrome review in both themes and motion modes confirmed that reopening
the group menu during dismissal gave focus back to Employees. Choosing
Contractors, then switching between both FortiClient matches kept the
edited name and group on return. Focus returned to Change protocol.
The illustration shows the gateway’s place between computer and office;
the protocol subtitles distinguish SSL VPN from IPsec even without it.
Picking a row updates the guide. The separate Use action confirms it.

[Before the profile fixture fix](before-profile-fixture.zip): at this
commit, use the three archived capture helpers in place of the ones in
`frames.zip`. The last Back action (`close`) shows a stale gateway
warning because the helper forced OpenVPN without clearing detection.
The real chooser clears it. The corrected helper sets detection to idle.
All 30 reduced-motion captures, including both returns, then matched
the pre-simplification PNGs byte for byte.

The [approved D2 proposal](../../proposals/new-tunnel-d.html?layout=d2)
is on the left of each pair. The right side is Crake, rendered in a hidden
GPUI Metal window with Crake’s own window buttons. Both sides are 720
logical pixels wide at 2× and use synthetic gateways. On macOS the regular
window reserves the left side of the title bar for the system buttons.

| State | Light | Dark |
|---|---|---|
| Detected, two sign-in groups | [Compare](light-found.png) | [Compare](dark-found.png) |
| All protocols | [Compare](light-choose.png) | [Compare](dark-choose.png) |
| FortiClient search | [Compare](light-forti.png) | [Compare](dark-forti.png) |

[Full frames and capture helpers](frames.zip) · [Frame sizes](measurements.csv) · [Text and caret measurements](type.csv)

The archive covers 13 states per theme with normal and reduced motion.
The images show the settled frames. The CSV gives heights in physical
pixels and the average absolute difference per RGB channel on the shared
area (0–255). The text measurements use logical pixels. The cursor log
records GPUI’s choice after simulated mouse moves in the gateway and
chooser views. The operating system paints the pointer separately.

Of the 52 pairs, 48 match in width and height. The other four show
the IPsec action described below. Across the 32 text and caret samples,
the largest differences were 0.5 px in horizontal position, 1 px in
vertical position, 1 px in width and 0.5 px in height. Some longer
sentences wrap at a different word. The selected-row arrow is thinner
in the app, and the group menu uses an edge without the browser shadow.

The proposal stops at a note for IPsec and Another machine. Crake offers
their setup actions there, making the filtered IPsec window 27 logical
pixels taller. OpenVPN offers import directly when there are no existing
profiles. With profiles, the next view also lets the person pick one.
The illustration, address, name and group examples carry no credentials.

## Reproduce on a Mac

Extract the helpers from the archive into `dev/d2/`. From the repository
root, run `node dev/d2/board.mjs` and repeat with `MOVING=1`. Apply
`git apply dev/d2/capture.patch`. Run
`CRAKE_SHOW=newtunnel CRAKE_DEMO=1 CRAKE_MOTION=off BC_OUT=dev/d2/matched cargo run -p crake --bin crake --features gpui-kit/test-support`
and repeat without `CRAKE_MOTION=off` with `BC_OUT=dev/d2/moving`.
Reverse the temporary entry points with `git apply -R dev/d2/capture.patch`.
Run `uv run --with pillow python dev/d2/review.py` to rebuild the comparisons.
The before frames and cursor log are historical; the latter used the local
A3.1 GPUI probe. Neither the probe nor the fixture ships with Crake.
