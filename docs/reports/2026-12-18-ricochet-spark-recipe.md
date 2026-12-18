# Ricochet Spark exact recipe (read-only)

## Bundle facts (c3 = docs/research/assets/c3e6031.pretty.js)

- Emit site `c3:6410-6420`: wall ricochet branch (z <= 1) emits `Ricochet` sound size 0.6 at impact point `w+N*z, L+I*z`, then `at(...)` with size `0.7`, angle `atan2(-I, -N) + 0.9 * rng.signed()`. Oil ignite roll in `at` (`c3:11244-11253`) is inert here (no oil field); skip it.
- `at` (`c3:11244-11253`): `puffs.add(x, y, angle, size, time, Spark)`; Spark kind = 5 (`c3:11758`).
- Draw pass (`c3:27027-27051`): Spark is NOT star geometry. It is the exit-spray writer (`writeExitSpray`) with radius divisor r = 0.22 (`c3:27041`) and colour `fn` = (255, 214, 90, 255) yellow (`c3:25206`), drawn with the Smoke sprite like Splash/Steam. Life = 0.22 (`age / 0.22`).
- Feasibility-31 error: calls Spark a "star". It is a yellow spray puff; no star helper needed.

## Production edits (no new helper)

1. `src/battle/effects/kinds.rs`: add `Puff::Spark`; `ALL` -> 5; `life()` Spark => 0.22; `rgba()` Spark => (255,214,90,255). Reuse spray writer.
2. `src/battle/effects/draw.rs` `puff_quads`: `Puff::Splash | Puff::Steam | Puff::Spark => puffs::spray(...)` (Spark uses same spray sub-quads; radius 0.22 already in age/ttl via life 0.22).
3. `src/sim/dust.rs`: add `DustKind::Spark`.
4. `src/battle/effects/dust.rs` `from_sim`: map `DustKind::Spark => Puff::Spark`.
5. `src/sim/projectile_step.rs` ricochet branch (around lines 70-80): after sound emit, call `w.dust.add(to.x, to.y, angle, 0.7, DustKind::Spark)` where `angle = (to.y - from.y).atan2(to.x - from.x)`? Use impact direction reversed: `let angle = (from.y - to.y).atan2(from.x - to.x) + 0.9 * w.rng.signed();` then `w.dust.add(to.x, to.y, angle, 0.7, DustKind::Spark);`. Need import DustKind (or fully qualify `crate::sim::dust::DustKind::Spark`).

## Tests (new file <=200 lines, e.g. battle/effects/spark_tests.rs or sim/projectile_step tests)

- Ricochet raises exactly one Spark request at impact x/y with size 0.7 and angle in [-pi+..., pi+...] (or deterministic seed check).
- Non-ricochet controls (wall hit plasma bursts, lobbed bounce) raise no Spark.
- Puff::Spark life() == 0.22, rgba() == yellow; ALL contains Spark.
- Fail-on-old: compiles against d4ad9e4/c77cdab (new DustKind variant + Puff variant), red on new assertions because old code emits no Spark.

## PARITY / counts

- PARITY stays 124 rows, 81/36/1/6, buckets 23/10/4 = 37; wording-only rows, no count change.
- No production code, tests, PARITY, or assets edited by this audit.

## Risks

- Angle uses rng; tests must seed world RNG or assert range, not exact value.
- Dust ring capacity 256; spark is one request, fine.
- No capture needed for recipe; implementation lane coordinator verifies star... spray shape/colour via capture later.