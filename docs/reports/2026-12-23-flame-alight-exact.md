# Flamethrower alight flag and non-alight flame hit arms

Date: 2026-12-23
Branch: `fix/flame-alight-exact`, cut from `d3d18d1`
Bundle: `docs/research/assets/c3e6031.pretty.js`

## Subject

The Flamethrower's flame was treated as alight. The bundle's spawn default is
`alight = 0` (`c3:12708`), and the Flamethrower's own launch closure
(`c3:4844-4871`) never assigns it. `c3:1986` belongs to the Dragon's fireball,
spawned by `et` (`c3:1966-1988`), which the Dragon brain calls at `:1640` and
`:1770`. The old claim that every port flame is alight because of `:1986` was
therefore wrong on both counts.

This change corrects the spawn flag and ports the exact non-alight hit arm,
while keeping the alight arm for a synthetic alight projectile, the Dragon's
fireball and a kindled Archer's arrow.

## Verified bundle evidence

Each line was read from the bundle in this session.

- `:12708` spawn default: `(this.alight[v] = 0),`.
- `:1986` Dragon fireball: `(p.alight[p.count - 1] = 1),` inside `et`, after
  spawning `m.a.Flame` with scale 1.8 and a rise offset (`:1972-1985`).
- `:22396-22397` Archer arrow: `p.apex[...] = 0.35 * w` and
  `p.alight[...] = u.kindled[i]`.
- `:4854-4865` Flamethrower spawn: `projectiles.spawn(...)` with `P.a.Flame`,
  followed by the field splat, ammo, sound, pose and cooldown (`:4866-4870`).
  No `alight` assignment appears anywhere in the closure.
- `:3644`: `if ((Object(B.h)(t, n, p.damage[e], N), p.alight[e])) {`.
- `:3645`: `Object(B.j)(t, n, 1.6 * W.a, 2.5);`.
- `:3647-3655`: the push gate `u.hp[n] > 0` and
  `Object(B.p)(t, n, vx/o, vy/o, 0.35 * p.damage[e], 0)`.
- `:3656`: `} else Object(B.j)(t, n, W.a, 1);`.
- `:3661`: `I && (p.damage[e] = p.alight[e] ? 0.5 * p.damage[e] : 0);`.
- `:3604`: `p.damage[e] > 0` gates the whole hit block, so a zeroed flame never
  hits or kindles again.
- `:11057-11060` is `B.j` (`N(t,e,n,o)`): it reads the body's `flammability` and
  kindles only when `r > 0 && t.rng.next() < o * r`. It is not an unconditional
  kindle.
- `:11062-11083` is `I`: the burn timer is `n * t.rng.range(P, 1)` (`:11081`,
  `P = 0.5` at `:11061`), and a definition's own `burnTime` replaces `n`
  (`:11068`).
- `:3863` is the arrow's alight kindle arm, `Object(B.m)(t, l, W.a)`, and
  `:3913` is the arrow's oil ignition, `p.alight[e] && t.oil.ignite(...)`. Both
  remain outside the flame path; the arrow already copies `kindled`.

So the exact arms are:

| Projectile | Kindle | Push | Damage after a hit |
| --- | --- | --- | --- |
| alight | chance `2.5 * flammability`, base `1.6 * W.a = 6.4 s` | `0.35 * damage` if the body survives, stun 0 | `0.5 * damage` |
| non-alight | chance `1 * flammability`, base `W.a = 4 s` | none | `0` |

Every body in the tick is hit from the pre-spend snapshot, so both arms apply
the full pre-spend damage to every body in reach before the single spend.

## Changes

- `src/sim/attack_fire_flame.rs`: the Flamethrower spawn now sets
  `alight: false`, with a comment naming `c3:12708` and correcting `:1986`.
- `src/sim/projectile_flame.rs`: the hit loop branches on `p.alight`. The alight
  arm keeps the `2.5 * flammability` kindle, the `6.4 s` base and the survivor
  push. The non-alight arm draws the same single chance roll and kindles on
  `1 * flammability` for `W.a = 4 s`, with no push. The post-loop spend is
  `p.damage * 0.5` when alight and `0` otherwise.
- `src/sim/projectile.rs`: the `alight` field doc now states the spawn default
  0, the Dragon fireball `:1986`, the Archer copy `:22397`, and that the
  Flamethrower closure never sets it.

No production Dragon fireball spawn exists in this port: the Dragon's attack is
the melee breath in `src/sim/attack.rs:113-120`, which emits the Flame sound but
spawns no projectile. The `alight = 1` at `:1986` is therefore recorded here
rather than added as dead code. The oil arm at `:3913` stays deferred because
this port has no oil field.

## Tests

Fixture updates, all with dated comments and exact assertions, no relaxed
bounds:

- `src/sim/alight_tests.rs`: `flamethrower_spawn_alight_true` became
  `flamethrower_spawn_alight_false`.
- `src/sim/attack_fire_flame_launch_tests.rs`: the launch now asserts
  `!s.alight`.
- `src/sim/flame_wet_tests.rs`: the dry control now asserts `!p.alight`.
- `src/sim/projectile_flame_alight_tests.rs`, `..._kindle_tests.rs`,
  `..._push_tests.rs`, `..._multi_hit_tests.rs`: the fixtures are now explicitly
  `alight: true`, because they prove the alight arms and the bundle only marks a
  Dragon fireball or a kindled arrow alight. Their headers record that.

New `src/sim/projectile_flame_non_alight_tests.rs` (200 lines) drives the
production `step`:

- a non-alight hit takes full damage then zeroes the spend;
- no push on a survivor;
- seed 1 kindles on the 4 s base (`0.6912974 < 0.8`, jitter `0.9005137`);
- seed 8 does not kindle (`0.8830454`, above `0.8` but below the alight `2.0`);
- two bodies in one tick each take the full damage, then one zeroing;
- a spent flame hits nothing on a later tick, with a fresh body placed ahead of
  the sweep;
- a miss keeps the damage;
- life end removes the flame;
- an alight control still halves and pushes.

## Fail-on-old evidence

Both rounds ran sequentially against the working tree, and each restore was
byte-identical by sha256.

Round 1, spawn flag. Before: `attack_fire_flame.rs` sha256
`c18d5fc029737e3c9e8f1b6eb80a24ecb0c92661520c71d15bbfdb8d9811448d`. The file was
backed up, `alight: false` was changed back to `true`, and
`cargo test --lib projectile::alight_tests::flamethrower_spawn_alight_false`
failed with `assertion failed: !w.projectiles.last().unwrap().alight` at
`alight_tests.rs:29`. After restoring from the backup, the file's sha256 was the
same `c18d5fc0...1448d`.

Round 2, hit arms. Before: `projectile_flame.rs` sha256
`0723926c9c88af12260664ba8a57c0c08586f858d3e74d0f5ee6d4c2965425b0`. The file was
backed up, `if p.alight {` was changed to `if true {` and the spend was changed
to `damage *= 0.5` (the old always-alight behaviour), and
`cargo test --lib non_alight` failed 6 of 10: full-damage-then-zero,
no-push, 4 s kindle, the gate miss, two bodies, and the spent-flame tick. The
four controls passed (miss keeps damage, life end, alight control, non-alight
arrow). After restoring, the sha256 was the same `0723926c...5425b0`, and
`cargo test --lib non_alight` passed all 10.

## Verification

- `cargo test --lib flame`: 62 passed, 0 failed.
- `cargo test --lib projectile`: 90 passed.
- `cargo test --lib attack_fire`: 27 passed.
- `cargo test --lib battle`: 402 passed, 7 ignored.
- `cargo test --lib demo`: 31 passed.
- `cargo test --lib app_view`: 3 passed.
- `cargo test --lib determinism`: 2 passed. No golden moved, so no dated
  attribution was needed.
- `cargo fmt --check`: clean.
- `cargo clippy --all-targets`: no warnings.

The full gate and `scripts/gate.sh` were not run, per the brief.

## Factual notes

- The brief's `:12690-12724` range is right for the spawn default at `:12708`.
- The brief's `:1960-1990` range contains the Dragon fireball, but only
  `:1986` assigns `alight`.
- The brief's `:3600-3662` range covers the deep-water roll plus the hit loop;
  the arms themselves are `:3644-3661`.
- `B.j` is not "kindle unconditionally": its fourth argument is a chance
  multiplier on flammability. The non-alight arm passes `1`, so it still rolls.
- The old reports `2026-12-17-flame-alight-half-damage.md`,
  `-push-gate.md`, `-kindle.md`, `-push-exact.md` and `-multi-hit.md` were read as
  historical claims and not edited. Their alight-only reading is superseded by
  this report.
- `projectile_flame_kindle_tests.rs:85`'s pre-existing comment says seed 1's
  second draw is `0.8010273`; the measured `rng.range(0.5, 1)` is `0.9005137`,
  so that figure was stale. The test computes the draw itself and is unaffected.
