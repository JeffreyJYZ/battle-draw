# 2026-12-18: wall ricochet Spark puff

## Production summary

- `src/battle/effects/kinds.rs`: added `Puff::Spark`; `ALL` is now 5; `life()` Spark = 0.22; `rgba()` Spark = (255, 214, 90, 255).
- `src/battle/effects/draw.rs`: `puff_quads` routes `Puff::Spark` through `puffs::spray` (exit spray, Smoke sprite).
- `src/sim/dust.rs`: added `DustKind::Spark`.
- `src/battle/effects/dust.rs`: `from_sim` maps `DustKind::Spark => Puff::Spark`.
- `src/sim/projectile_step.rs`: ricochet branch now emits one `DustKind::Spark` request at the impact point with size 0.7 and angle `atan2(-I, -N) + 0.9 * rng.signed()` (bundle `c3:6410-6420`).
- `src/battle/effects/tests.rs`: puff kind set and name match updated for Spark.
- `src/sim/mod.rs`: registered the new test module.

Bundle lines: emit site `c3:6410-6420`; `at` `c3:11244-11253` (Spark kind 5 at `c3:11758`); draw pass `c3:27027-27051` (Spark uses `writeExitSpray`, r = 0.22 at `c3:27041`, colour `fn` = (255, 214, 90, 255) at `c3:25206`). Impact point `w + N*z, L + I*z` maps to port `to.x, to.y`; velocity components `I` (vel.y), `N` (vel.x). Feasibility-31's "star" wording was wrong; Spark is a yellow spray puff (recipe report).

## Tests

New module `src/sim/ricochet_spark_tests.rs` (135 lines): 5 tests, all pass:
- `ricochet_queues_one_spark_at_impact_with_size_0_7`
- `plasma_wall_burst_queues_no_spark`
- `lobbed_wall_bounce_queues_no_spark`
- `spark_puff_life_rgba_and_all`
- `body_hit_raises_no_spark`

Foreground run: `cargo test --lib ricochet_spark` -> 5 passed, 0 failed.

## Fail-on-old evidence

Temporarily removed the ricochet branch's `w.dust.add(...)` (restoring old production behaviour), then ran `cargo test --lib ricochet_queues_one_spark`. Exact failing output:

```
assertion `left == right` failed: ricochet queued 0 puffs
  left: 0
 right: 1
test sim::projectile_step::ricochet_spark_tests::ricochet_queues_one_spark_at_impact_with_size_0_7 ... FAILED
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1734 filtered out
```

Production restored byte-identically (sha256 before/after matched on `src/sim/projectile_step.rs`: `eac06aa1963d598651683a1c94532becc0638a43fcec55399893cf293cf2fba5`). Note: subsequent `cargo fmt` reformatted `projectile_step.rs` and `mod.rs`; logic unchanged and tests remain green.

## RNG / golden digest

The bundle genuinely consumes one `rng.signed()` draw at the ricochet site, so the port now matches that draw order. The golden trajectory scenario (`determinism_tests`) contains no wall ricochet, so its digest is unchanged: `0xfc1b6369baa50c3d` still passes. No re-record needed and no assertion was relaxed.

## PARITY

Wording-only note appended to `PARITY.md` for row 4. Counts unchanged: 124 rows, 81 match / 36 differs / 1 missing / 6 invented; buckets 23/10/4 = 37.

## Line caps

- `src/sim/ricochet_spark_tests.rs`: 135 lines (<=200).
- `src/sim/projectile_step.rs`: 200 lines (was 198; +2 net after moving test registration to `src/sim/mod.rs`).
- `src/sim/mod.rs`: 196 lines.
- `src/battle/effects/kinds.rs`: 117; `draw.rs`: 159; `dust.rs`: 141; `battle/effects/dust.rs`: 41. All <=200.

Full gate is left to the coordinator; not run here. All targeted tests green; `cargo fmt --check` clean.

Changed files:
- src/battle/effects/kinds.rs
- src/battle/effects/draw.rs
- src/battle/effects/dust.rs
- src/battle/effects/tests.rs
- src/sim/dust.rs
- src/sim/projectile_step.rs
- src/sim/ricochet_spark_tests.rs
- src/sim/mod.rs
- PARITY.md
- docs/reports/2026-12-18-ricochet-spark.md