# 2026-12-13 — a shot should leave the muzzle that fired it

## Where the position was born

`src/sim/attack_fire.rs` `fire()`, the one spawn site for every
projectile-block brush. A shot was born at the shooter's feet point plus
1.6 body radii along the aim:

```text
pos = from + dir * r * 1.6
```

The painter draws a unit with its feet at that same point, body rising
above it, so the spawn sat at ankle height. The forward distance happened
to match the drawn rifle tip (Soldier tip 1.61 radii), which is why the
aligned streak in the field pass lined up and the rest did not: the shot
started 0.8 radii below the rifle it supposedly left, and every streak
flew on a line parallel to, and below, its gun.

## The fix, and who owns it

The sim owns the offset. The same `pos` is what collides (`projectile_step`
reads it every tick) and what the snapshot publishes for the painter, so
there is one position with one meaning. The painter cannot own it: a
`SnapProjectile` carries no owner, so the field could not know whose muzzle
a streak came from, and a draw-only offset would be exactly the
drawn-at-the-muzzle, colliding-from-the-feet split the brief forbids.

Spawn is now the drawn muzzle, in the painter's units (body radii from the
feet, multiplied by the unit's own radius, which is the field's px-per-radius):

```text
pos = from + dir * forward * r + (0, height * r)
```

Direction is untouched: `dir` is computed exactly as before, only the
origin moved. Forward is the foremost point of the brush's weapon layer in
`assets/data/unit-geometry.json`; height is the hand height every held
weapon pivots on in the shader frame (−0.80 radii, `HAND.y`), except where
the drawn weapon itself sits elsewhere:

| brush | forward (radii) | height (radii) | drawn source |
|---|---|---|---|
| Soldier | 1.61 | −0.80 | rifle tip cluster |
| Sniper | 1.89 | −0.75 | rifle tip cluster |
| Sniper prone | 2.39 | −0.44 | prone rifle tip cluster |
| Archer | 1.95 | −0.80 | bow front, at grip height |
| Grenadier | 1.18 | −0.81 | bomb foremost point |
| Mage | 1.35 | −0.80 | staff orb foremost point, hand height |
| Flamethrower, default | 1.60 | −0.80 | extracted length, hand height |

Two judgment calls, stated plainly:

- **Mage**: the orb centre sits 2.69 radii above the feet. Spawning there
  would put a plasma bolt's whole path 2.69 radii from the feet-centred hit
  circles (one radius across, plus 4 px plasma reach), so no bolt could ever
  hit anything directly. The bolt leaves at the orb's forward distance and
  the hand's height: beside the staff shaft, where the hand holds it.
- **Archer**: the bow's foremost points sit at −1.05 radii, just outside hit
  reach, so an arrow fired flat would pass over every feet-centred circle.
  The arrow leaves the bow front at grip height instead.

The hit-reach constraint is not cosmetic. A test below holds every ranged
brush's spawn height inside one radius of the feet line, which is what keeps
a flat shot's path crossing the target circles it crosses today.

## Other launchers

All projectile-block brushes (Soldier, Flamethrower, Sniper, Grenadier,
Archer, Mage) share the one `fire()` path, so one fix covers arrows,
grenades and plasma bolts. The only other sim spawn site is the Grenadier
death drop in `src/sim/specials_blast.rs`: a grenade thrown at a random yaw
from a dying body, with no muzzle and no aim to align to. Left as is. The
Dragon's breath is melee and spawns no projectile; the Giant's toss likewise.

## Tests (`src/sim/attack_fire_muzzle_tests.rs`, 5 tests)

- A Sniper's first projectile position is within 0.15 radii of the drawn
  rifle tip, read from the painter's own `rifle` layer loops (foremost
  point, feet plus tip × radius) — not from a sim-side constant.
- A prone Sniper (stance ramp at 1.0) lands within 0.15 radii of the prone
  pose's rifle tip, read the same way from `Pose::Prone`.
- A Soldier lands within 0.4 radii of its rifle tip (0.4 because its
  0.16 rad spread swings the spawn along the aim by up to ~0.26 radii).
- Direction unchanged: a Grenadier (no spread) fired at a target below-right
  keeps a velocity direction equal to the feet-to-feet aim within 1e-6,
  while the spawn sits forward of and above the feet.
- Every ranged brush spawns forward of the feet and above them, inside one
  radius of height (the hit-reach invariant above).

## Capture

Rebuilt first: `target/debug/battle-draw` mtime 22:11:39 SGT, newer than
`src/sim/attack_fire.rs` (22:06:19) and the new test file (22:07:25).
Captured with `RUNE_OPEN_INACTIVE=1` and `--snap-state=running-battle` to
`docs/research/captures/2026-12-13/muzzle-running-battle.png`; the crop
around the one visible streak is
`docs/research/captures/2026-12-13/crops/muzzle/streak-centre.png`.

My reading, with its limit stated: the single orange streak sits at rifle
height in the crop — level with the left soldiers' rifle lines, above their
shadows and feet where the old spawn line ran — and its slight downward
slope extrapolates back to those rifles. It is one mid-flight streak, not a
birth frame: by settle time a shot has travelled hundreds of px, so the
capture shows the line is right, not the exit moment. The birth moment is
what the unit tests assert directly against the drawn geometry.

## Determinism verdict

Moved, on purpose, and re-recorded. The golden scene fields Soldiers and
Archers, so parallel paths at weapon height change positions and health
over 1200 ticks. New digest `0x2c82e200ba4dd62a` (was
`0x5dbae6dfc1d7_9a90`), recorded with the reason in the comment on
`GOLDEN` in `src/sim/determinism_tests.rs`, per that file's own instruction.

## Gate

`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-muzzle-gate.log 2>&1`
exited 0: 1330 lib tests passed, 39 in the second suite passed, 0 doc-tests,
0 failures. `cargo fmt` run, then `cargo fmt --check` clean. Files touched:
`src/sim/attack_fire.rs`, `src/sim/attack_fire_muzzle_tests.rs` (new),
`src/sim/determinism_tests.rs` (digest only). No painter change was needed,
so `src/battle/field.rs` is untouched.
