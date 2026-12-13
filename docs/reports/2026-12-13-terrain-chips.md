# 2026-12-13 terrain chips: report

## What changed

`src/ui/chip.rs` now routes brushes whose category is Terrain to a new terrain painter
(`src/ui/chip/terrain.rs`, with `terrain_geo.rs`, `terrain_shapes.rs`, `terrain_props.rs`)
in both `chip_shape_for` and `sprite_shape`, so chips, count rows and result sprites agree.
The selected-chip pale field and border are unchanged and still drawn first. The painter
takes no team or body tint: colours are fixed per kind from the reference crop, so the grey
wall and olive mine are no longer forced through the unit tint (which turned a grey hue
red). The 22 unit brushes keep the existing layered unit path untouched.

## Each chip

- Wall: a wide dark grey rounded slab with an ink outline and one lighter top line.
- Water: a blue droplet, pointed at the top and round at the bottom, ink outline, white shine.
- Ice: a pale three-face cube (light top, mid left face, bluer right face) with a crack line.
- Mines: an olive slanted disc over a darker side, a lighter pressure plate, a red centre.
- Banana Peel: yellow peel strokes with ink underlines: two fallen peels lying flat left and
  right, one narrower upright peel curling at the tip, a small middle flap, brown stem tip.
- Barrel: a red hooped barrel with a rimmed lid and a pale yellow hazard diamond at centre.
- Tree: a green bumpy canopy with ink outline and shade/highlight arcs over a brown trunk.

All seven are drawn inside the same art box the unit chips use (`art_box`/`art_side` in
chips, the full square in `sprite_shape`), so they sit at the same weight and optical size.

## Tests

New tests in `src/ui/chip/terrain_tests.rs`, `terrain_tests_more.rs` and the shared raster
helpers in `terrain_raster.rs` rasterise the real chip shapes and measure painted pixels
and fill geometry:

- one per terrain brush: wall fill is grey (channel spread under 0.08) and the slab is
  wider than twice its height; droplet fill is blue and its top row is narrower than its
  lower rows; ice has at least three pale face fills; the mine body is olive with a red
  fill whose centroid sits at the chip centre; the peel sprawls wide with yellow pixels;
  the barrel is red with pale hazard pixels at the centre; the tree has green canopy
  pixels and brown trunk pixels in the lower third.
- no two of the seven terrain chips share both painted ink bounds and mean colour.
- terrain colours are the reference ones, not the unit tint: the wall sprite stays grey and
  the barrel sprite differs from `tint(barrel.color)`; the selected pale field still applies
  to a terrain chip.
- a unit chip is unchanged: the Soldier chip's painted ink bounds stay at 24x24 under this
  raster (the earlier preview raster, whose stroke reach adds 0.5px, measured 26x24 before
  this change; the unit path itself is untouched).

Gate: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-terrainchips-gate.log 2>&1`
finished with `GATE_EXIT:0`. Test result lines from that log:

```
test result: ok. 1285 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 83.88s
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 61.71s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Every file is under the 200-line cap including tests (`chip.rs` 198, `terrain.rs` 52,
`terrain_geo.rs` 90, `terrain_shapes.rs` 97, `terrain_props.rs` 93, `terrain_raster.rs` 192,
`terrain_tests.rs` 97, `terrain_tests_more.rs` 156).

## Capture

Rebuilt first (`cargo build`), then captured with
`RUNE_OPEN_INACTIVE=1 ./target/debug/battle-draw --snap docs/research/captures/2026-12-13/palette-terrain-fixed.png --snap-state=palette-terrain --settle`.
Frontmost app was `ghostty` before and after. The binary's mtime (Dec 13 17:09:07 2026)
is newer than every source file it was built from (newest: `terrain_geo.rs` at 17:08:50),
and no source changed after the capture.

## Read against the reference crop

Against `ref-04-terrain.png`: the wall is now the dark slab (selected chip, pale field
showing), no longer a red block; the droplet, pale cube, olive disc with red centre, red
barrel with yellow hazard diamond and green tree each read as their reference object at
chip size and are trivially told apart from each other. The banana peel is the weakest of
the seven: it reads as a yellow three-prong peel, but its upright prong is straighter and
the fallen peels sit higher than the reference's flat sprawl. It is still unmistakably the
peel next to the droplet and cube, and nothing else on the row is yellow.
