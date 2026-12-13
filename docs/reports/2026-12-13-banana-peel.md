# 2026-12-13 banana peel redraw: report

## What changed

Only the banana peel painter in `src/ui/chip/terrain_props.rs` and its test in
`src/ui/chip/terrain_tests.rs`. The other six terrain chips and every unit chip are untouched,
and the peel keeps the terrain conventions: same art box (`art_box`/`art_side`, the 30 px square
inside the 42x38 tile), no team tint, selected tile drawn by the shared path before the painter.

The old peel was four thin yellow strokes with ink underlines, meeting near one point, which is
why it read as yellow claws. The new peel is one filled silhouette traced from the reference
peel's own outline, then ink-stroked closed like the barrel and tree:

- a knobbed stem at the top, with a brown centreline and a dark cap on the tip,
- a thick upright body, cream rind along its left edge, olive shade down its right side,
- a small flap sticking left midway, with its own centreline,
- two fallen flaps at the base: one running down-left with a pale centreline, one running flat
  right with a dark olive underside, and a white notch between them under the body.

Colours are sampled from the reference peel itself: fill `(241,218,58)`, olive shade
`(147,134,68)`, cream rind `(220,212,169)`, all converted to the painter's 0..1 sRGB triples.

## Measured ratio

Reference, measured from `ref-04-terrain.png` (2400x450): the image was decoded to raw pixels
and the peel cell (x 1480-1720, y 250-410) was segmented as peel ink, meaning saturation above
25 or a channel maximum below 180, which keeps the dark stem, ink outline and olive flap
undersides while excluding the pale ground shadow. That gives an ink bbox of x 1505-1654
(150 px wide) by y 270-394 (125 px tall), height/width 0.833. A strict-yellow threshold alone
measures only 75x95 because it misses the olive right flap and the stem, so the whole-object
ink bbox is the right measure for a shape test.

Painted, from the rasterised chip grid the tests already use: 26x21 px, height/width 0.808,
within 0.025 of the reference ratio (pixel quantisation at 30 px art size). The silhouette is
mapped into the art box at 0.86 of the width by 0.70 of the height to land there. The test
`banana_is_one_yellow_body_at_the_reference_ratio` asserts the painted ratio stays within 0.12
of the recorded `125/150` reference constant.

## Connectivity test

The same test counts edge-connected (4-neighbour) components over the painted cells of the
rasterised chip, field op skipped, and asserts exactly one. 4-connectivity rather than
8-connectivity because a corner-only touch is not a visible join at chip size: one body has to
connect edge to edge, which a single filled silhouette does by construction and four separate
strokes with round caps meeting at a point would not reliably do. The test also keeps the
yellow-pixel count check (more than 60 yellow cells).

## Capture

Rebuilt first (`cargo build`), with the binary mtime (Dec 13 18:50:22 2026) newer than both
changed sources (`terrain_props.rs` 18:49:31, `terrain_tests.rs` 18:49:58), then captured
with `RUNE_OPEN_INACTIVE=1 ./target/debug/battle-draw --snap
docs/research/captures/2026-12-13/palette-terrain-peel.png --snap-state=palette-terrain
--settle`. The frontmost app was `WalnutCoding` before and after, unchanged.

## Read of the seven chips

Against `ref-04-terrain.png` and in the capture crop: the peel now has the reference's
arrangement (stem up, upright body, small left flap, two fallen base flaps) as one filled
object with an ink outline, the same filled-silhouette language as the droplet, cube, mine,
barrel and tree beside it. No two chips are confusable, nothing else on the row is yellow, and
the peel no longer reads as separated claws. The seven read as one set.

## Gate

One gate run, unpiped, to a file:
`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-peel-gate.log 2>&1`

`GATE_EXIT:0`. Every `test result:` line from that log:

```
test result: ok. 1299 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 136.38s
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 83.80s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Line counts including tests: `terrain_props.rs` 137, `terrain_tests.rs` 142, both under the
200-line cap. No commits, no pushes.
