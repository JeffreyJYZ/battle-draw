# Brief: the flee direction the bundle actually uses

## Why

`flee_goal` (`src/sim/step_move.rs:144`) is called with one enemy position and flees the vector away from it. The bundle does not do that. `It` (`c3:11500-11511`) starts from the unit's **threat vector**, `-threatX[i], -threatY[i]`, which is the weighted sum of every enemy inside 110 px, and falls back to away-from-the-target only when that vector is near zero (`h*h + d*d < 1e-6`).

The sums are built in `zt` (`c3:4340-4386`), the same function `odds` was ported from, and the port took only the ratio `E / _` and dropped `A`, `S`, `M` (`threatX`, `threatY`, `threat`). So a unit routing from a crowd flees the one enemy it was told about rather than the mass, which is both a visible behaviour difference and the reason a surround does not push a unit the way the reference's field does.

The same function also has a `burn > 0` branch (`c3:11511-11525`) the port does not have: a burning unit's flee direction is mixed `0.35 * direction + 0.65 * (cos, sin)(wander)`, with `wander` advancing by `9 * rng.signed() * dt` each step, and when water exists and the unit is not Mindless the mix becomes `0.8 * toward-nearest-wet + 0.2 * wander` within 220 px. Burning units should stagger and head for water, not march in a straight line.

## Goal

1. Compute the per-unit threat sums where `odds` already walks the 110 px ring, and keep them on the unit (`threat_x`, `threat_y`, `threat`), so one pass serves both. Mind the `zt` details that are easy to get wrong: self skipped, 12100 compared with `>=`, own strength seeding `_`, allies in the denominator, and the `T > 20` boost on the directional sums (`R = j * (1 + min(T, 150)/150)`).
2. `flee_goal` takes the threat vector instead of one position, falls back to the target and then to the heading exactly as `It` does, and gains the burn branch with its wander accumulator and its water seek.
3. Record both in PARITY row 10: the row currently says the AI differs but does not name either delta.

## Proof

- Threat sums agree with `zt` on a hand-computed ring: a unit with two enemies at known distances and one ally beside it, asserting the three sums and `odds` together.
- A routing unit between two enemies flees the sum, not the nearer one: place them so the two answers point in visibly different directions, and assert the resulting goal direction.
- A burning unit wanders: fixed seed, assert the heading changes between steps where the non-burning control does not, and that water within 220 px pulls it.
- `battles_terminate` seeds 0-2 unchanged or explained, and `bash scripts/gate.sh` exit code with both suite counts.

## Files

`src/sim/ai.rs`, `src/sim/step_move.rs`, `src/sim/unit.rs`, spawn/`mk_unit` initialisers, your own test files, and the PARITY row. Nothing in `src/ui/`, `src/editor/`, `src/audio/`, `src/main.rs`.

## Rules

`rg` never `grep`/`find`. One tree, one `target/`, no worktree. No GUI. Never sleep or poll for a build. Keep the shared tree compiling, because `cargo test` builds everything.