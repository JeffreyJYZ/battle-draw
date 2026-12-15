# 2026-12-15: pin the pond shock's cell-count magnitude

## What changed

`src/audio/tests/shock_emit.rs:97` adds
`a_bursting_bolt_emits_the_cell_count_magnitude_at_every_bound`. It builds a
rectangular water footprint over an exact number of the 8 px grid's cells,
rebuilds the real `World`, pushes a Mage-shaped plasma bolt with `life = 0.001`,
and drives the real `projectile_step::projectile_hits`. It asserts the burst
wrote exactly one event named `WaterShock`, then reads the magnitude from the
production ring slot with `w.sounds.size(before)` (`:133`). The expected number
is a literal per case; no local copy of the production formula is consulted.
The fixture also asserts `w.water.cells()` equals the product of its columns and
rows, so a grid or footprint change cannot silently move a case to another
bucket.

`src/sim/explosion.rs` was not changed. No extraction was needed because the
test observes the real emission, and no behaviour moved.

## Cases and expected numbers

| Footprint | Cells | Cells / 24 | Emitted magnitude | Bound pinned |
|---|---:|---:|---:|---|
| 12 x 6 | 72 | 3 | 6 | the floor, where the raw quotient is below 6 |
| 24 x 12 | 288 | 12 | 12 | a middle value, exactly on a multiple of 24 |
| 25 x 12 | 300 | 12.5 | 13 | the rounding boundary, away from zero |
| 36 x 28 | 1008 | 42 | 40 | the cap, where the raw quotient is above 40 |

## What would have failed before

The old `a_plasma_bolt_bursting_in_water_starts_lightning_water_at_its_row`
reads the size back from the ring at `:61` and checks the gain against that
same size, so every magnitude passes it. No test named the cell-count formula.

Three temporary mutations of `src/sim/explosion.rs:74` were run against the new
test, one at a time, then reverted. `git diff -- src/sim/explosion.rs` is empty.

| Mutation | Test failure | Bound proved |
|---|---|---|
| `.clamp(5.0, 40.0)` | `72 cells emitted 5, not 6` | floor |
| `.clamp(6.0, 41.0)` | `1008 cells emitted 41, not 40` | cap |
| `.round()` to `.floor()` | `300 cells emitted 12, not 13` | rounding |

Unmutated, the test passes.

## Corrected PARITY rows

Feature table row 86 (`PARITY.md:112`), with the audit's proposed text and its
last clause updated because the magnitude test now exists:

> the bundle's only WaterShock producer is the Mage's chain spell (`c3:19311-19376`), which shocks one pond per chain, emits at that pond's own 8 px cell count via `min(40, max(6, round(cells/24)))` (`c3:19506-19511`, constants `:19557-19561`), adds that many bolts and stuns wet bodies in the pond. This port has no chain spell, so a Mage plasma bolt bursting where water depth is at least 0.05 emits the same round/clamp magnitude over `WaterField::cells()`, the union of all water footprints rather than one pond; two or more ponds inflate it toward the 40 cap. The sound fires with no `who` at the `lightning-water` row, its magnitude riding the gain, but its 3..8 layer count comes from the ring's seeded draw, not the magnitude as in the bundle (`:7467-7482`), and no bolts or chain damage are added. The Frog prop stays absent. `audio/tests/shock_emit.rs` drives the real projectile step, proves every layer starts at the `lightning-water` row and pins the emitted magnitude at the 6 floor, a middle value, a rounding boundary and the 40 cap.

Bucket table row 86, the companion note at `PARITY.md:159`:

> the Frog prop is absent; the electric shock now sounds when a plasma bolt bursts over water, at the bundle's round/clamp magnitude over `WaterField::cells()`, the union of all water footprints rather than one pond; two or more ponds inflate the count toward the 40 cap, and `audio/tests/shock_emit.rs` pins the emitted magnitude at the floor, a middle value, a rounding boundary and the cap

Section 6 note 6 (`PARITY.md:217`) now adds that the substitute fires:

> The port's substitute does fire: a plasma bolt bursting over water emits a WaterShock at the bundle's round/clamp magnitude over the union water field, pinned by `audio/tests/shock_emit.rs`.

Status counts were not touched: row 86 stays `differs` and stays in the
accepted-divergence bucket.

## Verification

`cargo fmt` then `cargo fmt --check` passed with no output. One gate through
`scripts/gate.sh`, unpiped, logged to `/tmp/bd-shock-mag-gate.log`:

```text
GATE_EXIT=0
test result: ok. 1393 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 125.83s
test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 84.25s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The new test is line 319 of that log, `ok`. No commits, no pushes.
