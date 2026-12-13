# 2026-12-13 — standing units have floating feet

## Why

`docs/research/captures/2026-12-13/crops/sniper-prone/team-left-prone.png` shows the fix for the prone
Sniper, and beside it the same defect in the upright units: every Soldier is a blue oval body with **two
grey boot ovals sitting under it, not joined to it** — no legs, no contact. The prone Snipers in the same
crop now trail to joined dark boots and read correctly, which is the standard the standing ones fail.

The Sniper lane found the mechanism: `tools/geom/poses.ts` had loose `feet` ellipses, and `layers.ts` only
splits a `min()` tagged `feet` into boot layers. It fixed the prone path. The standing path still lets
those ellipses stand alone under the body.

## What to do

For standing units, make the feet part of the figure:

- legs of body colour running from the body into the boots, or the boots joined to the body silhouette, so
  no ink island floats below the torso;
- keep the boot colour where the reference has it — this is about connection, not colour;
- do not change the prone form the last lane just fixed, and do not change any brush's proportions beyond
  what joining the feet requires.

If the reference genuinely draws detached boots (check the bundle's `beanBody` feet before assuming), say
so with the evidence and record it as a divergence instead of changing it.

## Proof

- A test that a standing unit's painted ink is one connected body (4-neighbour), for at least Soldier,
  Sniper standing, Warrior and one mythical brush.
- A test that the boots keep their own colour where the reference has them (sample the boot ink).
- Collateral: every brush this does not touch hashes byte-identical, and the untouched-set test passes
  unmodified.
- A capture of `--snap-state=bestiary` after a rebuild with the binary mtime confirmed newer, crop of the
  Soldier cluster, and your own reading: are the feet attached?

## Rules

- Files you own: `tools/geom/poses.ts`, `tools/geom/layers.ts`, `tools/geom/accents.ts`, the regenerated
  `assets/data/unit-geometry.json` (never hand-edited), and a test module. Do not touch `src/ui/**`,
  `src/demo.rs`, `src/main.rs`, the dragon files or the terrain modules.
- Note that the tree carries other lanes' uncommitted geometry work: regenerate from the current
  `tools/geom` state and say in the report which brushes differed against HEAD besides your own.
- 200-line cap with tests counted.
- **Do not run a gate** — other lanes are in the tree; report the diff and test names.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-standing-feet.md`: what the reference does, what changed, the connectivity test,
the collateral result, and the crop.
