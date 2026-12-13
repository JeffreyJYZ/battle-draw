# 2026-12-13 — water and ice read as terrain

## What the bundle does

- `water.frag` and `ice.frag` (`c3e6031.pretty.js:22220`, `:22224`) are single global passes
  over a mask texture covering the whole field. There is no per-dab shape and no per-cell
  outline; the only rim lines are at the mask's own edge (`t.r` near 0.5) and at the
  half-depth contour.
- The editor paints water and ice with `paintWater`/`paintIce` capsule segments between
  successive pointer points (`:9619`, `:9625`; `paintCapsule` at `:12050`), so one stroke is
  already one continuous body in the mask before the shader ever runs. A stroke cannot read
  as a chain of stamps in the reference because the capsule joins the stamps.
- Colours are the bundle's own: water band `(0.56, 0.85, 0.88)` to deep
  `(0.34, 0.68, 0.87)` at alpha `m.r * 0.92`; ice land `(0.87, 0.94, 0.98)`, lake
  `(0.66, 0.84, 0.94)`, rim `(0.5, 0.7, 0.84)` at 0.75. The ice land tint is 0.08 of luma
  under white, which is why it survives in the reference only because the sheet is
  continuous and rimmed as one body.

## Why ours read as stencils

The sim stamps a terrain stroke as separate dabs at the kind's fixed spacing
(`stamp_spacing`, 40 px for water and ice) with the dab radius taken from the stroke width
(12 px in the capture scene), so neighbouring discs never touch. The painted layer then drew
each dab faithfully: the water union correctly found one disconnected body per dab and rimmed
and waved each one separately, and ice drew one pale mask per dab with a rim at every dab
edge. The seams were the dab spacing showing through, not cell edges inside a body.

## What changed (painted layer only, no sim reads touched)

- `src/battle/terrain_water_union.rs`: the merge now bridges consecutive close water dabs.
  When two successive water rows sit within `BRIDGE_DIST` (1.75) times the sum of their
  radii, dry union cells whose centres lie within the smaller dab's radius of the segment
  between the centres take wet coverage and the mean of the two centres' depth. This is the
  bundle's capsule painted into the mask; cells already wet keep their published values, and
  the sim's fields are untouched. The outline, rim and waves then run round the whole run
  once.
- `src/battle/terrain_water.rs`: depth fills draw at the top of their coverage band instead
  of the band middle, so a fully wet cell lands on the shader's own alpha (0.92) instead of
  0.805; the whole body no longer washes toward the canvas. A field too thin for an outline
  loop (a body one cell tall, which previously drew no rim at all) now falls back to one rim
  rect per wet row-run, so a single cell still has an edge.
- `src/battle/terrain_ice.rs`: land frost darkened from `(0.87, 0.94, 0.98)` to
  `(0.74, 0.87, 0.94)` at the same hue (luma 0.16 under white, still paler than the lake
  blue), and the rim line thickened to 1.75 at 0.85 alpha. Both are recorded divergences from
  the bundle constants, made because the bundle tint is invisible on this canvas at 720p.
  `draw` takes a `rim` flag and shares its frost ink as `base_color`.
- `src/battle/terrain_layer.rs`: consecutive close ice sheets bridge with a ribbon in the
  sheet ink as wide as the dab mask is tall, and bridged sheets drop their rim lines so no
  seam crosses the run; an isolated sheet keeps its rim. `src/battle/ground.rs` ice tint
  updated to match `ICE_LAND` so editor previews agree.

Files touched: `src/battle/terrain_water_union.rs`, `src/battle/terrain_water.rs`,
`src/battle/terrain_ice.rs`, `src/battle/terrain_layer.rs`, `src/battle/ground.rs`, plus new
tests in `src/battle/terrain_water_ice_tests.rs`. `src/battle/field.rs` and `src/visuals/**`
untouched. Nothing in `src/sim` changed; flammability, wetness and ice-breaking reads are as
they were.

## Tests

New `terrain_water_ice_tests` (4 tests), reproducing the capture geometry (dabs 40 px apart,
radius 12):

- `a_water_stroke_is_one_surface_without_seams`: fill covers both join midpoints, no rim ink
  within 3 px of a join, and exactly one rim for the run.
- `a_single_water_cell_still_has_an_edge`: a one-cell field still draws a rim.
- `ice_ink_differs_from_the_white_field`: land frost is at least 0.14 of luma under the white
  canvas, the drawn fill uses that ink, and a lone sheet keeps its rim.
- `an_ice_stroke_bridges_without_inner_seams`: a ribbon stroke in the frost ink covers the
  join, no rim ink crosses it, and a far isolated sheet still rims.
- `run_ends_tests::ice_runs_of_two_and_three_close_their_ends` and
  `run_ends_tests::water_runs_of_two_and_three_close_their_ends`: along the run's own axis,
  every sample inside the painted extent (first dab's mask edge to last dab's) is painted —
  no background-coloured notch at either end. The ice end dabs get an end cap (a butt-ended
  bar in the sheet ink drawn under the dab fill) so the mask's chip hole shows ink instead
  of canvas.

Gate, unpiped to a file (`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
/tmp/bd-water-gate.log 2>&1`): the run exits 1 at the `cargo fmt --check` step on
`src/battle/field.rs`, which belongs to the unit-facing lane and is not mine to touch (its
only diff is rustfmt line-wrapping of two `Color { ... }` literals). Every file I own is
fmt-clean (`cargo fmt --check` reports no diff outside `field.rs`), and the full test
suite for my modules passes:

- `test result: ok. 1236 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 152.88s`
- `test result: ok. 1275 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 212.74s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

## Captures

- Full frame: `docs/research/captures/2026-12-13/terrain-water-ice-fixed.png`
  (`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle
  --snap-state=terrain-field`).
- Crop at the look pass's logical coordinates (180,180)-(880,360):
  `docs/research/captures/2026-12-13/crops/terrain-wall-water-ice-fixed.png`.

My reading of the crop: the water row is now one continuous strip with a single rim round
the whole run and wave lines running its length; the octagon-per-dab stencils are gone. The
ice row is one continuous pale-blue strip, clearly present against the white where before it
was a chain of faint rectangles. Remaining honest caveats from the still:

- The water is still pale overall because at this dab depth the sim's deep channel keeps most
  cells in the bundle's shallow band colour; that is the reference's colour for shallow
  water, kept deliberately. Vertical stripes inside the strip are the depth-band
  quantisation and ripple bands, no longer dab-shaped.
- The ice strip's ends are now closed by end caps: each end dab carries a butt-ended bar in
  the sheet ink under its fill, so the mask chip shows ink instead of canvas. The run
  terminates at its own edge.
- A still cannot show whether the bridged capsule looks right on a diagonal or turning
  stroke, or how the ice ribbon behaves where crack levels differ between neighbouring
  dabs; the tests cover the straight horizontal case the capture uses.
