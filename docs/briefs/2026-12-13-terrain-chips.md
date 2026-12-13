# 2026-12-13 — the seven terrain chips should be the seven terrain objects

## Why

`docs/reports/2026-12-13-palette-glyphs.md` item 1, and the reference crop
`docs/research/captures/2026-12-13/crops/palette-glyphs/ref-04-terrain.png`, which shows exactly what
each chip should be:

| chip | reference | ours today |
|---|---|---|
| wall | dark grey slab | solid red rectangle |
| water | blue droplet | flat blue smear |
| ice | pale blue cube | flat blue rectangle |
| mines | dark olive disc with a red centre | red mound |
| banana peel | yellow peel | yellow claws |
| barrel | red barrel with a hazard diamond | red block, looks like the wall |
| tree | green tree | green tree (reads) |

Our brush names and physics are already right (`data.rs`: Mines, Banana Peel, Barrel), so this is
purely the chip art: the terrain brushes are being drawn through the unit-silhouette path, which is
why five of seven come out red and two look like each other. A player picking terrain cannot tell
the barrel from the wall, or the peel from a splash.

## What to do

Give `src/ui/chip.rs` a **terrain chip painter** used for brushes whose category is terrain:

- one small vector drawing per kind, in the reference's colours and shapes, drawn inside the same
  art box the unit chips use so every chip sits at the same weight and optical size;
- both the chip and the palette tooltip keep the same tint rules as the rest of the palette, and a
  terrain chip must not be tinted by team colour;
- the selected-chip treatment the previous lane just landed (pale tile + border) must still apply;
- keep the unit path untouched for the 22 non-terrain brushes.

Use the field painters as a reference for shapes where they exist (`terrain_wall`, `terrain_stamps`,
`terrain_water`, `terrain_ice`) but draw at chip scale — a chip is an icon, not a miniature cell, so
do not simply scale a cell down if the silhouette stops reading.

## Proof

- A test per terrain brush that renders the chip and asserts the painted ink is recognisably its
  colour family — a wall is grey (channel spread small), a droplet's ink is blue and its shape is
  taller than wide at the top, a barrel's ink is red with a pale hazard mark — measured from the
  painted shape, not from a flag.
- A test that two different terrain chips are not identical: no two of the seven produce the same
  painted ink bounds and mean colour.
- A test that a unit chip is unchanged (compare a known brush's painted bounds before and after).
- Rebuild, re-capture `--snap-state=palette-terrain`, confirm the binary's mtime is newer than your
  files, and read the seven chips against the reference crop.

## Rules

- Files you own: `src/ui/chip.rs` and anything under `src/ui/chip/`. Do **not** touch `src/demo.rs`,
  `src/main.rs`, the battle terrain modules, or the palette layout.
- 200-line cap with tests counted.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-terrainchips-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line. Never pipe
  a test or gate run, never sleep-wait.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-terrain-chips.md`: each chip's drawing in one line, the tests, the capture,
and your own read of the seven against the reference crop.
