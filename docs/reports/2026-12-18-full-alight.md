# Full alight slice (2026-12-18)

## Bundle lines verified

- `c3e6031.pretty.js:1986` Flamethrower projectile `alight = 1`.
- `c3e6031.pretty.js:22397` Archer arrow `alight = u.kindled[i]`.
- `c3e6031.pretty.js:11062-11083` unit kindle sets `u.kindled[e] = 1`.
- `c3e6031.pretty.js:3863` arrow hit ignite `l >= 0 && p.alight[e] && B.m(t, l, W.a)` (4 s).
- `c3e6031.pretty.js:870-884` water reset kindled under exact conditions.
- `c3e6031.pretty.js:21956-21957` uproot role from singed/burning; terrain carries no singed flag, so Giant kindled on burning tree stays deferred (accepted divergence).
- `c3e6031.pretty.js:3644-3661` flame hit path already matches.

## Production changes

- `src/sim/projectile.rs`: `Projectile.alight: bool`.
- `src/sim/unit.rs`: `Unit.kindled: bool`.
- `src/sim/unit_mk.rs`, `src/sim/spawn_unit.rs`: `kindled: false`.
- `src/sim/fire.rs`: `kindle` sets `kindled = true`.
- `src/sim/water_life.rs`: water quench clears `kindled` with 0.8 Steam puff unless Giant in deep water.
- `src/sim/attack_fire.rs`: Flamethrower flame `alight = true`; Archer arrow `alight = w.units[i].kindled`; others false.
- `src/sim/projectile_arrow.rs`: alight arrow hit calls `fire::kindle(w, j, fire::IGNITE_SECONDS)`.

## Snapshots

`SnapProjectile` left without `alight`: sim-only, not rendered.

## Tests added

- `src/sim/alight_tests.rs` (registered in `src/sim/projectile.rs`): 7 tests.
  - `flamethrower_spawn_alight_true`
  - `ordinary_spawn_alight_false`
  - `archer_arrow_copies_spawner_kindled`
  - `alight_arrow_hit_kindles_struck_unit`
  - `non_alight_arrow_hit_does_not_kindle`
  - `kindle_sets_kindled_true`
  - `water_quench_clears_kindled`

## Fail-on-old

Temporarily changed arrow ignite guard to `if false && p.alight` in `src/sim/projectile_arrow.rs`; `cargo test --lib alight_arrow_hit_kindles_struck_unit` failed: panic at `src/sim/alight_tests.rs:59` (burning not increased). Restored file; sha256 before/after `746c008f61cf831047cbdc57f7b6f069af9e7362a7fdcabe387b3d1635d0acd2`.

## Determinism

`cargo test --lib determinism`: 2 passed (`determinism_1000`, `golden_trajectory_is_the_same_on_every_platform`). Golden unchanged.

## Foreground tests

- `cargo test --lib alight`: 14 passed.
- `cargo test --lib determinism`: 2 passed.
- `cargo fmt --check`: OK.

## wc -l

- src/sim/projectile.rs 88
- src/sim/unit.rs 225 (pre-existing over cap; was 221)
- src/sim/unit_mk.rs 91
- src/sim/spawn_unit.rs 97
- src/sim/fire.rs 159
- src/sim/water_life.rs 156
- src/sim/attack_fire.rs 176
- src/sim/projectile_arrow.rs 167
- src/sim/alight_tests.rs 106
- PARITY.md 293
- docs/reports/2026-12-18-full-alight.md 64

## Changed files

src/sim/projectile.rs, src/sim/unit.rs, src/sim/unit_mk.rs, src/sim/spawn_unit.rs, src/sim/fire.rs, src/sim/water_life.rs, src/sim/attack_fire.rs, src/sim/projectile_arrow.rs, src/sim/alight_tests.rs, PARITY.md, docs/reports/2026-12-18-full-alight.md.