# 2026-12-13 — walls, barrels and mines are bands, not objects: report

Painted layer only. Nothing in `src/sim` changed, and no sim cell reading changed: wall
course geometry, barrel and mine silhouettes are rebuilt in `src/battle` from the stamp
radius the snapshot already publishes, following the water lane's pattern of one merged
drawing per run with detail clipped to the shape (here: joints on a global lattice so a
run's bond continues across stamps, and per-stamp objects inked round so neighbours part
at their narrow ends and meet at their widest).

## Wall

Reference: `walls.frag` (`c3e6031.pretty.js:22228`) hangs a `WALL_HEIGHT` face under the
ridge and lays it in two block courses (`:151-156`), the top in flagstones. The port
already drew that; at stamp size the face read as one tick row along its foot under a
large flat top slab.

Drew, in `src/battle/terrain_wall.rs`:

- Three brick courses across the whole face height (decided: the shader's two courses in
  7 px do not read at stamp size), horizontal joints at each boundary, vertical joints
  every `BLOCK` px staggered half a block on alternate courses, on the existing global
  lattice so joints continue across stamps with no seam.
- Face depth deepened from the shader's 7 px to 10 px (decided, recorded in the code) so
  the three courses have room to read.
- The ridge's top edge and the top/face front edge inked as continuous lines, so the top
  slab reads as a top over a standing face.
- Flagstone joints darkened (`FLAG_JOINT` 0.92 to 0.8) so the top's stonework shows at
  stamp size.
- Joint ends inset by the stroke cap radius so ticks stop inside the face.

## Barrel

Reference: the barrel is an upright hooped body (toolbar chip in
`docs/research/screens/04-terrain.png`; the port's mask is two units wide, 2.46 tall).
The generic prop path filled that mask flat, and at stamp spacing (18 px, twice the
9 px radius) the fills touched into one tan plank with a scalloped top.

Drew, in the new `src/battle/terrain_stamps.rs`, dispatched from `terrain_layer.rs`'s
`prop`: a per-stamp silhouette whose width bulges at mid-body (1.04 radii) and narrows
to its rounded ends (0.70 radii), inked round, with two sagging hoops, a rim across the
top cap, and two stave seams. Neighbours meet at the bulge (no white seam) and part at
the ends (each barrel separate near its top and bottom), so a row reads as barrels in a
row rather than a plank. Colour stays the existing `terrain_color(Barrel)` palette;
hoops are that colour darkened.

Note on the brief's proof wording: a real barrel bulges at its middle and narrows at
its ends, so the test measures mid-body wider than the ends, plus the dip between
neighbours at the ends. There is no hourglass "waist" in the reference shape.

## Mine

Reference: `v_shape == 44` in the bundle shader (`:22209` constants, the mine branch):
a squat olive disc seen at a slant (`MINE_SLANT` 0.62), its darker side under its top,
a pressure plate on top, a small red light in the middle, inked, with a soft shadow.
The reference disc has no spikes.

Drew, in `terrain_stamps.rs`: eight triangular spikes under the disc (the brief's
requirement, a decided addition the reference does not have), tips at 1.55 disc radii
so they stand clear of the disc edge and of the neighbouring mine's disc at stamp
spacing (18.9 px), then the reference disc itself: dark side ellipse under the body
colour top ellipse at the reference slant, inked outlines, pressure plate ellipse,
dim red light, soft shadow. All constants from the shader block quoted in the code,
scaled by the stamp radius over `MINE_R`.

## Tests

All drive the real painter through `battle::field::shape` and measure the painted
shape, in `src/battle/terrain_stamps_tests.rs` (new) and `terrain_wall_tests.rs`:

- `a_barrel_is_wider_at_its_bulge_than_at_its_ends`: one stamp's covered width at
  mid-body exceeds its width near the top and bottom ends by more than 8 percent, and
  at least two hoop strokes in the darkened wood are drawn.
- `barrels_in_a_run_part_at_their_ends_and_meet_at_the_bulge`: three stamps at stamp
  spacing give three separate covered spans near the top and one merged span at
  mid-body, and every sample on the centreline between neighbouring centres is covered
  (no white seam).
- `a_mine_disc_stands_clear_of_its_spike_tips`: one stamp's furthest ink along +x is a
  spike tip, more than 1.5 px clear past the disc edge at `CX + r`, with plate and
  light colours present.
- `mines_in_a_run_stay_distinct_and_leave_no_white_seam`: three stamps draw exactly
  three plates, and the centreline between neighbours is inked throughout.
- `course_offsets_differ_between_rows` (wall): vertical joint x-offsets modulo `BLOCK`
  differ by half a block between adjacent courses.
- `a_wall_run_leaves_no_white_seam_between_stamps` (wall): three stamps at spacing,
  every sample along the top and face centrelines is inside some fill.
- Existing wall tests updated for the course count (`COURSES - 1` boundary lines).

## Capture

Rebuilt first and checked the binary is newer than the changed sources
(`target/debug/battle-draw` 16:13:13, sources 16:06 to 16:11), then:

- Full field: `docs/research/captures/2026-12-13/terrain-field-stamps.png`
  (`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=terrain-field`)
- Crops of the same logical regions as the look pass:
  `docs/research/captures/2026-12-13/crops/terrain-stamps-wall.png` and
  `docs/research/captures/2026-12-13/crops/terrain-stamps-lower.png`

My reading of the crops: mines now read as a row of distinct slanted discs with red
lights and visible spike points at their rims. Barrels read as a segmented row, each
segment with its rim arc, two hoops and stave seams, parting at the ends and meeting at
the bulge; at this size the row still touches body-to-body, which is the point of the
no-seam proof, and the segmentation carries the object reading. The wall shows three
brick courses in its face with staggered joints and an inked front edge under the
flagstone top; it remains the thinnest of the three because a wall stamp is a shallow
ridge by construction, and its courses are small at field scale.

## Gate

One gate run, unpiped to a file:
`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-stamps-gate.log 2>&1`

- `GATE_EXIT:0`
- `test result: ok. 1271 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 204.86s`
- `test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 126.59s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

## Caveats

- Line counts, after a follow-up split by subject with every assertion and comment kept:
  `terrain_wall.rs` 141, `terrain_wall_tests.rs` 161, `terrain_wall_courses.rs` 107,
  `terrain_wall_courses_tests.rs` 89, `terrain_wall_edges.rs` 23, `terrain_stamps.rs`
  196, `terrain_stamps_tests.rs` 193. All inside the 200-line cap. (`terrain_layer.rs`
  at 274 predates this lane and was not split here.)
- From a still I cannot judge: a barrel row drawn diagonally or vertically (the
  silhouette is axis-aligned per stamp, so a vertical stroke stacks barrels rim-to-rim
  rather than side-by-side), mine spike readability at battle zoom rather than field
  zoom, and the wall at larger brush sizes where the deepened face may look heavy
  against the reference.
- `src/battle/hud.rs` and `src/battle/view.rs` show as modified in the shared tree;
  another lane owns those and I did not touch them.
