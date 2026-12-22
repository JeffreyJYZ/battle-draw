# Roman formation fix (verification, tests, cleanup)

Branch `fix/perfection-pass`, base `273a562`.

## Bundle lines
- Defs Roman: `c3e6031.pretty.js:5545-5562` (`drilled`, `brushSpacing 18.98`, `flock.formation 3`, `formationByState [1,1,0.6,1,0,0]`).
- Soldier: `:12375-12389` (`formation 1.2`, `[1,1,0.35,1,0,0]`); Cavalry `:15634-15650` (`0.8`, `[1,1,0,1,0,0]`).
- Layout `vt`: `:3966-4049`. Force: `:16943-16963`.
- Release/re-layout/charge-end: `:6892-6893`, `:5915`, `:5912`. Home stamp `:6927-6928`. Cohort centroid/off `:2871-2922` (`:2915-2916`).

## Production summary
- `src/sim/unit.rs`: added `home_x/home_y/slot_x/slot_y` (after `cohort`).
- `src/sim/world.rs`: Cohort added `front/files/laid_out/cx/cy/off_x/off_y`; `sync_cohorts` now re-layouts and updates centroid/off via `formation_sync`.
- `src/sim/formation.rs` (199 lines): `layout_cohort`, `formation_delta`, and the `formation_sync` submodule declaration; the front-facing angle check now uses the bundle's wrapped angle difference.
- `src/sim/formation_sync.rs` (66 lines): `sync_cohort_formations` and `update_cohort_centroids`, moved out of `world.rs` and `battle_setup.rs`.
- `src/sim/flock.rs`: formation delta added in `steer`.
- `src/sim/spawn_unit.rs`, `src/sim/unit_mk.rs`: home stamped at spawn.
- `src/sim/battle_setup.rs`: initial layout for drilled cohorts; centroid/off init via `formation_sync::update_cohort_centroids`.

## Tests
- `cargo test --lib formation::tests`: 5 passed (layout slots, drilled slot force, non-drilled Soldier home/off force, zero delta controls, charge-end clearing).
- `cargo test --lib flock`: 7 passed.
- `cargo test --lib battle`: 389 passed, 7 ignored.
- `cargo test --lib determinism`: 2 passed; golden trajectory digest `0x1f0ee02892c57583`.
- `cargo fmt --check`: clean.

## Fail-on-old
Temporarily forced `let t = 0.0;` in `formation_delta` in `src/sim/formation.rs`; rebuilt; red run showed:
- `sim::formation::tests::drilled_unit_moves_toward_its_slot ... FAILED`
- `sim::formation::tests::non_drilled_soldier_formation_uses_home_and_off ... FAILED`
- panics at `src/sim/formation_tests.rs:68:5: dx` and `src/sim/formation_tests.rs:97:5: dx`
- other 3 formation tests passed.
- red run summary: `test result: FAILED. 3 passed; 2 failed; 0 ignored; 1780 filtered out`.
Restore verified byte-for-byte: sha256 `a2580886cad08f22fc65298afa01b352b01eed2c1b44f40bbc1b2e59a7714a9b` before fmt; final file sha256 `8566916bd79c51ce88258e0c273a4ce3565ac222382bb081708f2fe33b1b16dc` after fmt.

## Golden result
New digest `0x1f0ee02892c57583`.

## File sizes (baseline to after)
- `src/sim/unit.rs`: 225 to 231.
- `src/sim/world.rs`: 259 to 247.
- `src/sim/spawn_unit.rs`: 97 to 101.
- `src/sim/unit_mk.rs`: 91 to 95.
- `src/sim/battle_setup.rs`: 119 to 129.
- `src/sim/flock.rs`: 181 to 185.
- `src/sim/mod.rs`: 200 to 200.
- `src/sim/determinism_tests.rs`: 167 to 171.
- `src/sim/battle_tests_colony_econ.rs`: 108 to 110.
- `PARITY.md`: 293 to 295.
- `src/sim/formation.rs`: new, 199 lines.
- `src/sim/formation_sync.rs`: new, 66 lines.
- `src/sim/formation_tests.rs`: new, 145 lines.

## Changed files
- `src/sim/unit.rs`
- `src/sim/world.rs`
- `src/sim/spawn_unit.rs`
- `src/sim/unit_mk.rs`
- `src/sim/battle_setup.rs`
- `src/sim/flock.rs`
- `src/sim/mod.rs`
- `src/sim/determinism_tests.rs`
- `src/sim/battle_tests_colony_econ.rs`
- `PARITY.md`
- `src/sim/formation.rs` (new)
- `src/sim/formation_sync.rs` (new)
- `src/sim/formation_tests.rs` (new)
