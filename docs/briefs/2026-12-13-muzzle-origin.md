# 2026-12-13 — a shot should leave the muzzle that fired it

## Why

`docs/reports/2026-12-13-field-pass.md` item 10: projectiles appear as **isolated dashes in the gap between
the armies**, mostly unaligned with the rifles that are supposedly firing them. One streak in that pass
lined up exactly with a muzzle and the rest did not, which is the tell: the draw path is right and the
**spawn point** is wrong.

A round that starts at a unit's centre (or its feet) and travels a justified direction will always look like
it came from nowhere, however good the streak shape is.

## What to do

1. Find where a projectile's position is initialised and what frame it is in. If it starts at the unit's
   body centre, offset it to the weapon's muzzle: forward along the aim by the weapon's drawn length, at the
   weapon's height, in the same units the field draws with.
2. Keep the direction the sim already computes — this is an origin fix, not an aiming fix.
3. If the muzzle offset belongs in the sim rather than the draw path, put it there so the physics and the
   picture agree; if it belongs in the draw path, say why the sim cannot know it. Either way, **one source of
   truth** — a round drawn at the muzzle but colliding from the body centre is a worse defect than a
   misaligned streak.
4. Check the same question for the other launchers (arrows, grenades, plasma bolts) and say whether they share
   the path.

## Proof

- A test that a fired projectile's first position lies within a stated distance of the firing unit's muzzle
  point for a known facing — computed from the unit's own draw geometry, not from a hard-coded constant that
  could drift.
- A test that the trajectory's direction is unchanged by the fix (compare angles before and after for a fixed
  seed and tick).
- A capture of `--snap-state=running-battle` after a rebuild with the binary mtime confirmed newer, cropped
  around a firing unit, and your own reading: does the streak start at the barrel?
- Collateral: the determinism golden digest must be unchanged if the change is draw-only, or updated with a
  stated reason if the sim's positions move.

## Rules

- Files you own: the projectile spawn path (`src/sim/projectile*.rs`, `src/sim/attack_fire.rs` or wherever
  `Projectile { pos, .. }` is built), `src/battle/field.rs` if the offset is draw-side, and a test module.
- Do not touch `tools/geom/**`, the terrain modules, `src/ui/**`, `src/demo.rs` or `src/visuals/dragon*`.
- 200-line cap with tests counted. Format before finishing (`cargo fmt`, then `cargo fmt --check`).
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-muzzle-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line. If a gate is already
  logged as running for this tree, wait rather than doubling it.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-13-muzzle-origin.md`: where the position was born, what the muzzle offset is and in
which units, whether the sim or the painter owns it, the tests, the capture, and the determinism verdict.
