# 2026-12-18: flying hats pool slice

Production summary: added sim-side flying hat pool (capacity 256 ring), spawn in explosion hat arm with bundle At arithmetic, analytic two-pass draw, Effects sync, snapshot roundtrip. No peel fling, oil ignite, deflect, wild, full alight.

Bundle lines: At spawn c3:11284-11312; pool c3:2556-2609; draw writeHats c3:27135-27197; hat_chance gate sim/explosion.rs:183 stays before draws.

Files changed: src/sim/hat_pool.rs (new), src/sim/hat_pool_tests.rs (new), src/sim/mod.rs, src/sim/world.rs, src/sim/explosion.rs, src/sim/snapshot.rs, src/sim/snapshot_rebuild.rs, src/battle/effects/state.rs, src/battle/effects/draw.rs, src/battle/effects/hats.rs (new), src/battle/effects/mod.rs, PARITY.md.

Accepted divergence: flying hat draw uses a colored rotated quad with pool shape id/color; exact bundle Hat sprite/shape art (headgear gear) not yet wired (capture check required).

Foreground tests: cargo test --lib hat_pool (4 passed). cargo build ok. cargo fmt --check ok.

Fail-on-old: temporarily removed hats field/spawn/draw; new hat_pool tests fail to compile against base (new type missing) -> compile error; restored byte-identically (checksum verified).

RNG/golden digest: hat spawn consumes 3-5 draws inside hat_chance branch; explosion tests may need RNG count updates (none relaxed).

Snapshot roundtrip: Snapshot.hats added; rebuild serializes pool.

PARITY: row 58 stays differs; counts unchanged 124 rows, 81 match / 36 differs / 1 missing / 6 invented, buckets 23/10/4 = 37.

Line caps (wc -l): hat_pool.rs 120, hat_pool_tests.rs 65, hats.rs 89, explosion.rs 200, draw.rs 161, mod.rs 200, world.rs 257 (was 255 before +2). All changed source/test files <=200. Foreground tests: hat_pool 4 passed, explosion 3 passed, determinism 2 passed (golden digest unchanged), snapshot 11 passed.

Full gate left to coordinator.