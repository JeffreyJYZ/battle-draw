# 2026-12-13 — water and barrels at field scale

## What the ladder was

Not the rim and not the wave lines: both were already drawn once per connected run
(`draw_union` loops over outline bodies, and `waves` steps every 2 px along its body's
bbox). The bars were the depth fills at each bridge joint.

`bridge` in `src/battle/terrain_water_union.rs` flooded every dry cell inside the capsule
between two dabs with `wet = 1.0` and the mean of the two centres' deep/level, wherever the
cell sat in the capsule. A flooded cell at the capsule's edge therefore painted in the top
wet band (alpha 0.92) while the dab's own edge cells, carrying the shelved field's softened
wet channel, painted at alpha 0.23–0.46. At the 40 px dab spacing that put one solid cyan
column at every joint, taller than the discs it joined, standing past the shore rim: the
ladder's rungs. A fill dump over a nine-dab run confirmed it: every depth fill was the
shallow colour in four wet-alpha bands, with the joint columns in the top band.

## Changes

Painted layer only throughout; no sim cell changed.

1. **Water** (`terrain_water_union.rs`, `bridge`): bridged cells now take a floor scaled by
   shore distance inside the capsule, in cells. Wet softens in over the first cell or two
   (`0.25 + 0.375·shore`, clamped), deep only past a cell and a half, level likewise. Edge
   cells are shore cells again and centreline cells stay interior, which is the shelved
   field's own shape. The floor also lifts published cells inside the capsule (the pinch
   where two discs touch), instead of skipping wet cells outright.
2. **Barrels** (`terrain_stamps.rs`, `barrel`): the bulge factor dropped from
   `0.70 + 0.34(1−t²)` (max 1.04 radii, deliberately overlapping neighbours at stamp
   spacing) to `0.60 + 0.28(1−t²)` (max 0.88), the two flat caps became rounded cap arcs,
   and the rim stroke now follows the top cap. The silhouette also sizes to the kind's own
   radius (9) instead of the brush width: stamps sit at the kind's fixed 18 px spacing
   while a drawn stroke's width sets the sim footprint, and sizing to that width (12 in the
   field scene) overlapped neighbours even at the smaller bulge.
3. **Mines** (`terrain_stamps.rs`, `mine`): the disc is now 0.82 of the stamp radius
   (was 1.0, exactly touching at spacing), sized to the kind's own 9.45 like the barrel;
   spike reach dropped from 1.55 to 1.15 disc radii so tips stop short of the midpoint
   between centres; the shadow shrank to the disc's own width instead of bridging to the
   next mine. Disc, plate and red light are unchanged in kind, smaller in proportion.

Two existing stamps tests encoded the old merging (`barrels_in_a_run_part_at_their_ends_and_meet_at_the_bulge`
asserted the bulges meet with no seam; `mines_in_a_run_stay_distinct_and_leave_no_white_seam`
asserted ink all the way between centres). Both were rewritten to the brief's separation
requirement, at eight stamps and at the scene's brush-width radius, so they now prove the
opposite of what they proved before. Every other pre-existing test in the touched files is
unchanged and still passes.

## Tests

New, in `src/battle/terrain_water_union_long_tests.rs` (nine dabs at 40 px spacing, filed
and shelved by the sim's own `WaterField`, the field-scale shape):

- `a_long_run_bridge_falls_off_toward_the_capsule_edge` — at every joint column the topmost
  wet cell is below wet 0.65, the centreline cell stays above 0.9, and the edge cell is no
  deeper than the centreline cell.
- `a_long_run_paints_no_bar_past_its_rim_and_waves_span_the_run` — no fill at alpha ≥ 0.6
  stands more than 4 px (half a cell) past the shore rim's bbox, and wave-stroke points step
  along the run with no gap over 20 px.

Changed, in `src/battle/terrain_stamps_tests.rs`:

- `barrels_in_a_long_run_read_as_separate_objects` (was `..._meet_at_the_bulge`): eight
  spans at bulge and at ends, background column at every neighbour midpoint.
- `mines_in_a_run_read_as_separate_discs_with_gaps` (was `..._leave_no_white_seam`): eight
  plates, no ink at neighbour midpoints at disc-centre height.

No gate was run, per the brief (two other lanes are in the tree). Targeted runs only:
the nine tests above plus `a_barrel_is_wider_at_its_bulge_than_at_its_ends`,
`a_mine_disc_stands_clear_of_its_spike_tips`, `overlapping_windows_merge_into_one_field`,
`two_disjoint_ponds_keep_two_outlines`, `an_overlap_does_not_double_paint`,
`a_water_stroke_is_one_surface_without_seams` and `a_single_water_cell_still_has_an_edge`
all pass (11 passed; a broader terrain/water/stamps filter passed 35).

## Captures

`cargo build`, then `--snap-state=terrain-field` with `RUNE_OPEN_INACTIVE=1`; binary mtime
19:57:46 SGT against `terrain_stamps.rs` 19:57:05 and `terrain_water_union.rs` 19:55:40.

- Full field: `docs/research/captures/2026-12-13/water-barrels/terrain-field-after.png`
  (before: `terrain-field-before.png` in the same directory).
- Crops of the look-pass regions from the after capture: `after-water-ice.png` (water is
  one surface inside one rim, waves unbroken, nothing past the outline),
  `after-barrels.png` (separate upright barrels, rounded caps, gaps between neighbours),
  `after-mines.png` (small separated discs with gaps; the red centres remain, by design).

## Diff

- `src/battle/terrain_water_union.rs` — bridge falloff; new long-run test module declared.
- `src/battle/terrain_water_union_long_tests.rs` — new, the two long-run tests above.
- `src/battle/terrain_stamps.rs` — barrel bulge/caps/kind sizing; mine disc/spike/shadow sizing.
- `src/battle/terrain_stamps_tests.rs` — the two rewritten run tests.
