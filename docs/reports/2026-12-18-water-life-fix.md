# Water-life quench and AntHill drown fix

## Bundle verification

`docs/research/assets/c3e6031.pretty.js:856-884` (module 1079 `H`):

- `c3:856-868` quench branch: `u.burn[i] > 0 && !n.burningAt(A,S)` sets `u.burn[i]=0`, emits one Steam puff `1 + radius/12` at `S - radius`, plus steam sound. Only the burn puff.
- `c3:873-881` kindled-clear branch: `u.kindled[i] !== 1 || giant-deep || burningAt` skips; else sets `kindled=0` and emits one 0.8 Steam puff at `S - 1.5*radius`. The 0.8 puff lives only here.
- `c3:882-884` AntHill drown: `M === AntHill ? (apply(P * min(1,E) * dt, -1), (tick+i)%20==0 && splash 0.7)` runs every wet tick, independent of burning/kindled.

## Production change

`src/sim/water_life.rs`: removed the spurious 0.8 kindled puff that was emitted inside the `burning && !giant-deep` branch, and moved AntHill drown damage + `HILL_SPLASH_SIZE` splash out of that burning gate so any wet AntHill (burning=0/kindled=false included) loses `HILL_DROWN_PER_SEC * min(1, depth) * dt` and splashes on cadence. Burn puff, kindled-clear puff, giant-deep exception, and wake behavior unchanged.

## Tests

New module `src/sim/water_life_regress_tests.rs` (121 lines): `wet_hill_nonburning_loses_hp`, `dry_hill_no_damage`, `burning_kindled_quench_one_burn_puff`, `kindled_only_one_08_puff`. All pass.

## Fail-on-old proof

Temporarily restored old gating (kindled puff inside burning branch + AntHill drown nested in burning gate). SHA256 before revert: `0bec2ae0762bd4563854204c6f48556528f499d9abc8bbf1fcdea023ae04ec09`.

Red output (exact):
```
test sim::water_life::regress_tests::burning_kindled_quench_one_burn_puff ... FAILED
  left: 2  right: 1
test sim::water_life::regress_tests::wet_hill_nonburning_loses_hp ... FAILED
  assertion failed: (hp0 - b.world.units[i].hp - exp).abs() < 1e-3
test result: FAILED. 2 passed; 2 failed
```

Restored production byte-identically to the saved copy (SHA256 `0bec2ae0762bd4563854204c6f48556528f499d9abc8bbf1fcdea023ae04ec09`); `cargo fmt` then reformatted, final SHA256 `6911542d8adf1ac25495eba431456999d4749fb4517932a65e8b8d7e0a8c5f0e`. Match pre-revert tree modulo formatting.

## Verification

- `cargo test --lib water_life`: 10 passed.
- `cargo test --lib determinism`: 2 passed (golden unchanged).
- `cargo fmt --check`: clean.

## Counts

- `wc -l`: water_life.rs 148, water_life_regress_tests.rs 121, water_life_tests.rs 166.
- PARITY row counts unchanged (124 rows, 81/36/1/6, buckets 23/10/4=37).

## Changed files

- src/sim/water_life.rs
- src/sim/water_life_regress_tests.rs
- docs/reports/2026-12-18-water-life-fix.md

Full gate left to coordinator.