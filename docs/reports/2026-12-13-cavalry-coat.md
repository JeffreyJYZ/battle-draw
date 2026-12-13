# 2026-12-13: the Cavalry's coat separates from its rider

## The pairing chosen and where it came from

The reference pairs a yellow rider with a pale horse. The bundle's own palette names that coat:
`HORSE` at `c3e6031.pretty.js:20369`, rgb `[0.88, 0.84, 0.78]`, and `cavalryBean` (`:22213`,
inside the shader string) paints with it directly: `vec3 coat = ... : HORSE`, then
`inked(acc, body, coat, OL_BASE, aa)` over one union of barrel, chest, neck and head, the legs
filled with the same coat in `horseLeg`, and the rider painted afterwards by `beanBody` in the
unit's own base colour. So the pairing is not a guessed tint: the horse is fixed HORSE whatever
the unit colour, the rider is the unit colour.

Applied here:

- `tools/geom/accents.ts` gains `HORSE_COAT` from palette row `:20369`, and the Cavalry table
  paints `coat` at `STAGE.body` and `leg.0`/`leg.1` at `STAGE.feet` in it, with blend 0 (a fixed
  colour, like the steel helmet). The old `foot` entry (ROMAN_BOOTS brown, which painted the
  whole legs brown) is gone.
- The rider stays in the `body` layer, which is blend 1 white: it paints in the unit tint
  (the Cavalry's yellow, `232/255, 184/255, 62/255` in `src/data.rs`), exactly as before.
  Rider geometry, helmet, plume and lance accents untouched.

## Why shapes.ts tags changed

The brief expected the accent table alone to carry this. It cannot, and the first attempt proved
it with numbers. Accenting the barrel alone (the largest single horse part) makes the Cavalry
13 layers and 24 ops: the barrel leaves the body layer, which then marches as three loops
(rider, chest chain, tail), each with its own ink stroke. `MAX_OPS` is 23
(`src/visuals/catalogue.rs:25`, held by `the_rim_never_takes_more_than_the_documented_ops`), so
that fails by one op, and accenting every horse part per tag (chest, barrel, neck, head,
muzzle, tail) reaches 17 to 18 layers against `MAX_LAYERS` 15. Per-tag accents also ink a rim
round each ellipse where the parts overlap, seams the reference does not have, because it inks
the horse body as one union.

The retag in `tools/geom/shapes.ts` is the reference's own shape: the horse ops (chest, barrel,
neck, head, muzzle, tail) now share one `coat` tag, so they march as the single coat union the
shader inks, and the rider ellipse alone forms the body layer under it. `layers.ts` needed no
change and no draw-path special case was introduced. Result: 13 layers, 22 ops, inside both
budgets with the original constants (`catalogue.rs` is byte-identical to HEAD; an earlier
attempt raised `MAX_OPS` to 24 and was reverted when the retag made it unnecessary).

Two reference paints are not carried, both documented here rather than silently dropped:

- The tail is in the coat, pale. The shader inks it in `MANE` `[0.36, 0.26, 0.19]` (`:20375`); a
  separate tail layer costs 2 ops the budget does not have once the coat split is paid for.
- The muzzle loses its `coat * 0.8` darker paint and the hooves their `MANE` paint circles.
  Both are `paint()` calls inside existing parts, with no tag of their own, so the accent table
  cannot express them without new geometry. The coat fill and rim still draw both parts.

## The two-colour test

`src/visuals/tests/cavalry_coat.rs` (109 lines, registered in `src/visuals/tests/layers.rs`):

- `cavalry_rider_reads_against_its_coat` reads the drawn layers back. At `[0.15, -1.95]` (rider
  torso, clear of helmet, eyes and lance) the topmost layer is `body` and shades to the exact
  catalogue tint. At `[-0.55, -1.45]` (the barrel, clear of chest and rider) the topmost layer
  is `coat` and shades to HORSE `[0.88, 0.84, 0.78]`. Luminance: coat 0.845 against tint 0.723,
  a gap of 0.122, asserted at the stated margin `MIN_LUMINANCE_GAP` 0.08. A leg sample at
  `[0.35, -0.6]` also reads the coat, so the legs changed colour with the body, not only the
  barrel.
- `soldier_painted_colour_is_unchanged` holds the neighbour: Soldier's body shade is its exact
  tint and its helmet is still `SOLDIER_HELMET` `[0.18, 0.256, 0.331]`.

## Collateral

Regenerated with `bun tools/geom/gen.ts`. Against HEAD's `unit-geometry.json`, every brush
except Cavalry is deep-equal; for Cavalry the entry loops and area are byte-identical
(`area 4.2019` both), and only the sdf tags (chest/barrel/neck/head/muzzle/tail became `coat`)
and the layer list differ. The walk table is unchanged. The untouched-set test
(`untouched_brushes_paint_byte_identical_silhouettes`, unmodified) passes in the gate below, as
do the layer budget tests at the original constants.

## Capture

Rebuilt first (`target/debug/battle-draw` at 18:33:14, newer than `shapes.ts` 18:31:59,
`accents.ts` 18:32:04 and `unit-geometry.json` 18:32:29), then
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap docs/research/captures/2026-12-13/cavalry-coat.png --settle --snap-state=bestiary`
(exit 0). The centre Cavalry cluster is cropped to
`docs/research/captures/2026-12-13/crops/cavalry-coat-cluster.png`.

Verdict from the crop: the pair now reads as a mounted figure at unit scale. The horse is one
pale silhouette (head, neck, barrel, tail, legs, ink rim against the white field) and the
yellow rider sits on it with the steel helmet and raised lance carrying the read. Against the
briefing capture, where rider and horse merged into one yellow blob with a helmet, the torso
now ends at the pale barrel on every side. The one loss against the reference chip is the pale
tail noted above, which still reads as tail by outline.

## Gate

One gate run, unpiped to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
/tmp/bd-cavalry-gate.log 2>&1`. The first run stopped at `cargo fmt --check` on the new test
file (GATE_EXIT 1, no tests ran); the formatting was fixed by hand and `cargo fmt --check`
confirmed clean. The rerun is the reported gate: GATE_EXIT 0, with `test result:` lines of
1299 passed / 17 ignored (lib), 39 passed (bin) and 0 (doc tests), at lines 1480, 1525 and
1531 of the log.

Files changed: `tools/geom/accents.ts`, `tools/geom/shapes.ts` (Cavalry tags only),
`assets/data/unit-geometry.json` (regenerated), `src/visuals/tests/cavalry_coat.rs` (new) and
its registration in `src/visuals/tests/layers.rs`. No `src/ui/**`, dragon, `src/demo.rs` or
`src/main.rs` changes. No commits, no pushes.
