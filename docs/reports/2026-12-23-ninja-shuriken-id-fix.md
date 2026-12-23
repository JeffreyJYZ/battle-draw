# Shuriken identity: explicit projectile field

Status: done. Branch `fix/ninja-brain`, based on `c83e21a` (Ninja port).

## Root cause

`projectile_owner::shuriken` inferred the shot's identity from `p.penetration == 0.0`. That is mutable flight state, not identity: a freshly built `Projectile` starts at `0`, deflection changes it, and every hit spends it. The apex snapshot fixture builds a grenade with the default zero penetration, so it was tagged as a Shuriken (`kind 2`) instead of a grenade (`kind 0`), and the arrow fixture collided the same way. An owner-name heuristic fails too: a shuriken outlives its thrower, so a dead owner must not untag it.

## Fix

`Projectile` now carries an explicit `shuriken: bool` (default `false`) mirroring the bundle's `P.a` kind. Only the Ninja shuriken spawn sets it to `true`. `projectile_owner::shuriken` reads that field, so identity never depends on penetration or on a live owner.

Spawn paths verified:

| Spawn | Source | `shuriken` |
| --- | --- | --- |
| Shuriken fan | `src/sim/ninja_shuriken.rs` | `true` |
| Grenade (throw) | `src/sim/grenadier.rs` | `false` |
| Shared ranged shot (flame, plasma, arrow via `attack_fire`) | `src/sim/attack_fire.rs` | `false` |
| Archer arrow | `src/sim/archer_shot.rs` | `false` (`..Default`) |
| Grenade drop | `src/sim/specials_blast.rs` | `false` |

Every other `Projectile { .. }` literal (test fixtures) is `false` unless it is a shuriken. All literals that lacked both the field and a `..base` update got an explicit `shuriken: false`, so a default shot can never be mistaken for a Shuriken.

## Consumers

- `projectile_owner::shuriken`: reads `p.shuriken`.
- `projectile_step`: hit-sound branch already calls it, so a zero-penetration plain shot now rings as a bullet, not `ArrowHit`.
- `snapshot_rebuild`: `kind` tag comes from it, so `field_projectiles` draws from `kind` unchanged. No edit was needed in `field_projectiles`: its `is_shuriken` already keys on `kind == 2`.

## Tests added

- `sim::snapshot::rebuild::apex_tests::a_zero_penetration_default_shot_is_not_a_shuriken`: a default shot with zero penetration and a live Ninja owner is tagged `kind 0`, not `2`.
- `sim::ninja::shuriken_tests::a_shuriken_keeps_its_identity_after_its_owner_dies_and_its_penetration_is_spent`: a real Ninja spawn stays `kind 2` after the owner is dead and penetration is changed.
- `sim::projectile::arrow_block_sound_tests::a_zero_penetration_shot_from_a_ninja_keeps_the_bullet_sound`: a zero-penetration plain shot from a Ninja emits `BulletHit`, never `ArrowHit`.

## Verification

- `cargo test --lib`: 2164 passed, 0 failed, 17 ignored.
- `cargo test --lib apex_tests`: 7 passed, including both apex snapshot tests.
- `cargo test --lib shuriken`: 9 passed.
- `cargo test --lib field_projectile`: 0 matched (the module is `projectiles`; the full suite covers it).
- `cargo fmt --check`: clean.
- `cargo clippy --all-targets`: no warnings.

Fail-on-old: the only production behaviour that changed is Shuriken identity (tag, sound and draw follow it). The simulation golden is unchanged, since the full suite is green, so no golden re-record was needed.

## Note on the tree

While this task ran, another writer in the same checkout changed `projectile_owner::shuriken` to an owner-brush check and updated `PARITY.md` and `ninja_shuriken_tests.rs`. The owner-brush version is what this brief rules out (a dead owner loses the tag), so the identity was converged on the explicit field and those caller changes were kept. `PARITY.md` was not edited here.
