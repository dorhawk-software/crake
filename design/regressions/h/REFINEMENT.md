# Settings H · final review

Approved [interactive HTML](../../proposals/settings-h.html?layout=story) on
the left, native Crake on the right, both at 2×. Grey space pads the shorter
image. [Previous review](README.md) and its gallery are preserved as captured.

| Interaction | Light | Dark |
|---|---|---|
| Tunnels | [Before](light-tunnels.png) · [After](polished/light-tunnels.png) | [Before](dark-tunnels.png) · [After](polished/dark-tunnels.png) |
| Change order | [Moving](polished/light-order-mid.png) · [Swapped](polished/light-swapped.png) | [Moving](polished/dark-order-mid.png) · [Swapped](polished/dark-swapped.png) |
| Switches | [ACME only](polished/light-one.png) · [Neither](polished/light-none.png) · [Nordbank only](polished/light-bank.png) | [ACME only](polished/dark-one.png) · [Neither](polished/dark-none.png) · [Nordbank only](polished/dark-bank.png) |
| Policy | [Faster](polished/light-fast-swap.png) · [First](polished/light-first-rule.png) · [Reverse order](polished/light-bank-first.png) | [Faster](polished/dark-fast-swap.png) · [First](polished/dark-first-rule.png) · [Reverse order](polished/dark-bank-first.png) |
| First tunnel elsewhere | [Learning](polished/light-bank-site.png) · [Names](polished/light-bank-dns.png) | [Learning](polished/dark-bank-site.png) · [Names](polished/dark-bank-dns.png) |
| Input | [Hover](polished/light-hover.png) · [Held](polished/light-pressed.png) · [Keyboard](polished/light-focused.png) | [Hover](polished/dark-hover.png) · [Held](polished/dark-pressed.png) · [Keyboard](polished/dark-focused.png) |
| Fade | [Section](polished/light-page-mid.png) · [Policy](polished/light-fast-mid.png) · [Example](polished/light-example-mid.png) | [Section](polished/dark-page-mid.png) · [Policy](polished/dark-fast-mid.png) · [Example](polished/dark-example-mid.png) |
| Same route twice | [5 s moving](polished/light-again-mid.png) · [Settled](polished/light-again.png) · [3 s moving](polished/light-return-mid.png) · [Settled](polished/light-return.png) | [5 s moving](polished/dark-again-mid.png) · [Settled](polished/dark-again.png) · [3 s moving](polished/dark-return-mid.png) · [Settled](polished/dark-return.png) |
| Interruptions | [Slide](polished/light-slide.png) · [Reverse](polished/light-reverse.png) · [Fold](polished/light-fold.png) · [Reopen](polished/light-unfold.png) | [Slide](polished/dark-slide.png) · [Reverse](polished/dark-reverse.png) · [Fold](polished/dark-fold.png) · [Reopen](polished/dark-unfold.png) |

## What changed

The Tunnels illustration follows the configured try order and connected
state. The grip, switches and picker issue real UI requests. A local
receiver in the capture build applies those requests to the synthetic model.
With both on, Ask starts on the first lane. Faster picks the 31 ms reply
even after a swap. First follows the list. With one on, the other route
is dashed. With both off, the drawing gives way to a sentence.

The two labels and reply times are fictional. For two profiles the
internal identifiers determine which gets each alias, independently of
try order. No identifier, customer name, gateway or real timings enter
the illustration. With more than two eligible profiles the example takes
the first two connected ones, filling spare places in order. Aliases can
change when that pair changes. Full tunnels stay separate. Learning's
two-answer explanation assumes both are on, as in H; the private-name
exercise has its own on/off control. The operational Names list keeps
actual DNS assignments in try order, followed by full tunnels.

The grip uses the six-dot drawing, with a number and a 40 px target.
The landscape, 16/22 semibold name, lock, gateway and protocol form the
detail link. Status bars, host count and the 42 × 24 switch sit at the
right. DNS owners use 14/20 text and rows are 32 px apart. The exception
cross is darker and larger. Editing an invalid exception clears the old
warning immediately.

The page and changed examples fade from 40% over 200 ms. Each new
decision replays the dot over 100 px in 270 ms, including 3 → 5 → 3
on the same path. Reordering takes 230 ms, selection 220 ms and disclosure
240 ms. These use the G1 curve. Reduced motion goes to the destination.
Hover changes the wait label to teal. Holding adds a pale teal fill,
an intentional distinction requested after the board was approved.

## Evidence

`final.zip` and `final-pairs.zip` are the previous review. `pass1.zip`
preserves the first refinement, including the unsorted DNS list.
`refined.zip` preserves the intermediate build with a stale exception
warning and taller tunnel rows. `polished.zip` is the current native
source patch, helpers, request traces, bounds and captures. The reference
is in `refined-html.zip`; `polished-reduce.zip` and
`polished-no-preference.zip` contain the full comparisons and control
measurements. Follow the [original reproduction steps](README.md#evidence-and-reproduction)
with `polished.zip` and the scripts inside it. `collect.py repeat`
packages the pairs under the new name. The input archives are independent
patches against `0453a90`. The approved board blob remains
`e61c5e16d030ab9654d2f9f369f6885ffa547feb`.

For the committed source, after applying `polished.zip`'s implementation
patch, run `gzip -dc design/regressions/h/after-contracts.patch.gz | git apply`.
The contract check removed an unreachable match arm after truncating the
example to two lanes. The first two positions are unchanged for every input.

## Measured results and limits

56 paired states × two themes × two motion settings = 224 pairs. The
native archive has 240 GPUI renders (also search focus, menu, saving and
failure) and 100 actual Mac window captures. The latter cover settled
reduced-motion states. Both Mac themes had 47 distinct images across 50
captures; returning to the same setting can repeat a frame. Hover and
held differ inside the 50 × 32 logical px wait button in both themes.

Of 1,392 recorded control rectangles, 340 are from timed transitions.
Of the settled rectangles, 780 match x, y, width and height within one
logical pixel (88 grips, 88 switches, 288 wait choices, 188 selectors and
128 example buttons). All 88 switches match exactly. The 184 search
observations have the accepted Mac offset of 36 px. The 88 detail links
match origin and height within 0.22 px; production actions and the separate
chevron shorten their widths by up to 262.24 px. The two grip tops settle
at 183 and 281, the switches at 191 and 289, the policy at 388.5.

Chrome can advance between measuring the DOM and capturing pixels.
For a closer look, `paused.zip` adds a second reference series and
`node dev/h/paused.mjs` to hold browser animations at 55 ms. Native
frames use two 25 ms waits plus rendering, with independent clocks:
[page](polished/light-paused-page-mid.png),
[swap](polished/light-paused-order-mid.png),
[policy](polished/light-paused-fast-mid.png),
[5 s](polished/light-paused-again-mid.png),
[3 s](polished/light-paused-return-mid.png),
[example](polished/light-paused-example-mid.png).
The light grip tops in flight are 207.38 and 256.62 in HTML, 209.5
and 254.5 in Crake. The dot centre on the two repeated direct replies
is x 453.98 in paused HTML and about 452.75 in the native light frames,
settling at about 485. Reduced motion is already there in both samples.
During fold and reversal the native policy moves through y 228.5 and 319.5.

**For review.** As the two rows cross, the opaque native row covers part
of its neighbour. The board lets text overlap. The board's scripted focus
also outlines the last action; native pointer clicks use pointer feedback
and keyboard navigation shows the ring. The one-tunnel sentence can wrap
one word earlier. Existing Mac controls, scrolling, additional information
and production actions are accepted. Different text shaping, antialiasing
and Mac colour conversion remain visible.

The measurements cover the listed controls. They do not prove every
pixel, every transition timestamp, assistive technology output, physical
dragging, or Windows and Linux rendering. The harness uses synthetic
responses, never a VPN or customer data. Live journeys were not run.
