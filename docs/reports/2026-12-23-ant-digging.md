# Ant digging: colony trigger, digger brain, dug excavation and hill floor

Date: 2026-12-23
Branch: `fix/ant-digging`, cut from `557bc15` (main content after the Piranha brain).
Brief: `docs/briefs/2026-12-23-ant-digging.md`.

## Scope

Port the missing Ant `Digging` sub-state and its `col.dug` source:

- the colony trigger and the `he` aim helper (`c3e6031.pretty.js:4678-4686`, `:4743-4753`),
- the `Digging` brain arm (`module527.txt:303-330`),
- the `col.dug` accumulator and the exact hill size floor
  `size = max(size, min(h, sqrt(dug/16)))` (`c3e6031.pretty.js:4566-4578`).

No unsafe code. One tree, no worktree.

## Bundle facts read directly

- `module527.txt:65-71`: the six sub-states, `Digging: 1`.
- `module527.txt:64`: `E = 3`, exported as `f` (`c3:14639-14641`), the dig work timer.
- `module527.txt:75`: `T = 3`, exported as `e`, the hatch interval (already `HATCH_INTERVAL`).
- `module527.txt:399-404`: `Yt.n(size) = (7 + 5 * size) * l.o`, the hill radius.
- `c3:4566-4570`: `c = indoors`, `l = c + Qt`, `h = min(3, l/8)`,
  `d = sqrt(dug/16)`, `size = max(size, min(h, d))`.
- `c3:4678-4686`: `k = h > size + 0.01`, `A = min(15, 2 + floor(c/3))`,
  `k && Zt < 3 && Qt < A` pours `Digging` at `rng.int(aimY[hill])`, runs `he`,
  then re-arms `nextOut` by `0.6 * rng.range(0.6, 1.4)`.
- `c3:4743-4753`: `he` draws the angle first, then the radius
  (`n + 4 + 6 * rng.next()`), then the timer `time + 3 * rng.range(0.6, 1.4)`.
- `module527.txt:303-330`: Advance above `4` px (`10` while Engage), else Engage,
  goal `min(walkSpeed, 3*dist)`, face the hill, `dug += (1/60)*2`, then the
  `0.45 * rng.range(0.8, 1.25)` cooldown with a `0.3` dust roll.
- `c3:6744-6749`: `Qt` counts every live ant of the colony, `Zt` the ones in
  `Digging`; `c3:22043`, `:22092`: `dug` starts at 0 and is never reset.

## Changes

- `src/sim/colony_dig.rs` (new, 200 lines): the trigger `pour`, the brain `step`,
  the `diggers`/`growth` helpers and every extracted constant. Two test modules
  are registered here.
- `src/sim/colony_dig_tests.rs` (new): trigger, caps, draw order, corpse
  priority, worker and hill gates, forage control.
- `src/sim/colony_dig_brain_tests.rs` (new): Advance, Engage hysteresis, dug
  rate, cooldown and dust draws, timer expiry, foraging control.
- `src/sim/colony.rs`: `Colony::dug`, and the pour call now passes the
  pre-hatch `indoors` snapshot (the bundle's `c` at `:4566`).
- `src/sim/colony_reserve.rs`: `dug: 0.0` at construction.
- `src/sim/colony_consts.rs`: `DIGGER_CAP`, `DIG_TIMER`, `DIG_REARM`,
  `DUG_PER_TICK`, `DUG_PER_SIZE`.
- `src/sim/colony_pour.rs`: the extracted pour order, `nextOut`/worker gate,
  corpse claim, Digging, then the forage gate.
- `src/sim/colony_forage.rs`: the Digging arm in `step_ants` (feeding
  `colony.dug`) and `base_walk_speed`.
- `src/sim/hill.rs`: `grow` now uses the dug floor.
- `src/sim/hill_tests.rs`: the growth test re-recorded against the exact floor.
- `src/sim/battle_tests_colony_econ.rs`: two goldens re-recorded, see below.
- `PARITY.md`: row 14 citation and a dated note.
- `src/sim/mod.rs`: registers `colony_dig`.

## Exactness notes

- The pour takes the `rng.int(aimY)` draw before spawning even though this port
  spawns at the hill centre. The draw keeps the stream aligned; the entrance
  position itself is an accepted divergence shared with every existing pour.
- `he` draws angle, then radius, then timer. The brief lists radius before
  angle; the bundle is angle first and the port follows the bundle.
- The dug rate is the fixed `(1/60)*2` per tick, not scaled by `dt`, as written.
- The strike cooldown is drained by the same tick's `integrate`, so the value
  read after a step is `cooldown - dt`, exactly as the bundle's later update does.
- On timer expiry the ant drops to `Home` and walks home in the same tick, the
  bundle's fallthrough at `:331-354`.

## Accepted divergences

- The entrance-hole spawn position is not modelled (hill centre instead).
- The existing `le` port faces a fresh ant at the enemy centroid rather than
  the entrance angle.
- The hill body's `radius`/`maxHp` are not refreshed on growth, as before.

## Tests

New: 11 tests in `colony_dig` (6 trigger/economy, 5 brain).

Targeted suites, raw runs, all green after the changes:

```
cargo test --lib colony    -> 57 passed
cargo test --lib hill      -> 62 passed
cargo test --lib ant       -> 92 passed, 1 ignored
cargo test --lib battle    -> 402 passed, 7 ignored
cargo test --lib demo      -> 31 passed
cargo test --lib app_view  -> 3 passed
cargo test --lib determinism -> 2 passed
cargo test --lib colony_dig -> 11 passed
```

`cargo fmt --check` passes. `cargo clippy --all-targets` finishes with no
warning.

## Golden moves

Both are exact re-records, not widened bounds.

- `a_drawn_hill_lays_an_egg_and_hatches_it`: the loop now runs 4200 frames and
  pins `first_food == Some(15.383333)` and `first_egg == Some(64.416664)`. The
  hill grows only from `dug`, so the colony digs before it forages and the first
  egg lands past the old 60 s bound.
- `a_hill_past_sixteen_indoors_hatches_soldiers_at_the_twenty_percent_share`:
  the 600 s end snapshot is 28 indoors (was 26), because diggers now cycle
  through the reserve. The hatch gate assertions are unchanged.

## Fail-on-old, sequential, with restore hashes

Each revert was run alone, then the file was restored from a saved copy.

1. `src/sim/hill.rs` restored to the ants-only growth (`size = max(size, h)`).
   `the_hill_grows_only_from_dug_and_never_shrinks` failed:
   `grew with no excavation, left: 3.0, right: 0.0`.
   sha256 before and after: `d103fda31157501c423f147a8747002417b882731f92d27550c169902f63cc96`.
2. `src/sim/colony_dig.rs` with the `diggers < DIGGER_CAP` clause removed.
   `the_trigger_needs_growth_room_and_a_digger_slot` failed: `a fourth digger poured`.
   sha256 before and after: `6599fe24521d329a94bb8492b7e264d371b7800ba32b743b417a6bba423207c8`.
3. `src/sim/colony_dig.rs` with `*dug += DUG_PER_TICK` removed.
   `engaging_feeds_dug_every_tick_with_hysteresis` failed: `left: 0.0, right: 0.033333335`.
   Restored to the same sha256 `6599fe24521d329a94bb8492b7e264d371b7800ba32b743b417a6bba423207c8`.
4. `src/sim/colony_dig.rs` with `DIG_ENGAGE_RANGE` reverted 10 to 4.
   `engaging_feeds_dug_every_tick_with_hysteresis` failed at the 9 px hold:
   `left: 1, right: 2`.
   Restored to the same sha256 `6599fe24521d329a94bb8492b7e264d371b7800ba32b743b417a6bba423207c8`.

## Brief and prior-record corrections

- The brief names the Digging trigger `c3:4670-4686`; `:4670-4677` is the corpse
  claim and the trigger is `:4678-4686`.
- The brief lists `module527 ant enum/butter :60-75`; the exported value there is
  the ant definition `R` (with `O` at `:65-71`), and "butter" appears to be a typo.
- The brief's `he` description puts the radius before the angle; the bundle draws
  the angle first (`:4747-4748`).
- `docs/reports/2026-12-23-brush-brain-audit.md` records the Digging branch as
  missing and `ANT_DIGGING` as a constant only. That was true at its date and is
  now superseded by this port; the report itself is left untouched.

## Files

Source: `src/sim/colony_dig.rs`, `colony.rs`, `colony_reserve.rs`,
`colony_consts.rs`, `colony_pour.rs`, `colony_forage.rs`, `hill.rs`, `mod.rs`.
Tests: `src/sim/colony_dig_tests.rs`, `src/sim/colony_dig_brain_tests.rs`,
`src/sim/hill_tests.rs`, `src/sim/battle_tests_colony_econ.rs`.
Docs: this report, `PARITY.md`.
