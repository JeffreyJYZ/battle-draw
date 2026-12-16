# 2026-12-16 — Barrel fuse slice performance diagnosis

Companion to `docs/reports/2026-12-16-barrel-fuse-slice.md`, split out to keep that report
under the 200-line cap. It records the gate stall found after the fuse slice landed, its
measurement, and the production fix. No test was weakened, no fixture changed.

## Gate stall and measurements

The first full gate stalled: `sim::robustness_tests::four_thousand_strokes` ran past 60 s and
the gate was stopped at about 11 min. Direct-binary measurements (compile time excluded,
`timeout` cap in parentheses):

| Build | Result | Elapsed |
|---|---|---|
| HEAD control, production bytes from `git show` | `ok`, 1 passed | 54 s |
| Fuse slice before the fix | timeout, no result | >300 s (cap 300) |
| Fuse slice after the fix | `ok`, 1 passed | 37 s |

Earlier `cargo test`-wrapped runs that timed out at 90 s were misread: roughly 50 s of that
was compilation, so the test itself had only ~40 s. The direct-binary numbers above are the
control.

## Localisation

Temporary instrumentation in `apply_barrels` (removed after diagnosis) on the unoptimized
build printed `terrains=19722 barrels=4829 units=55803`; tick 1 took `prune 162us, tick
250us, touch 471ms` and armed 3,947 fuses, tick 2 took `29ms / 35ms / 489ms`. The barrel
table was not the stall: `apply_mines` never returned inside 180 s. With the fixed 3.5 s
fuse, all 55,803 bodies stay alive for the fixture's three ticks, whereas HEAD detonated
the barrels on tick 1 and most bodies died in the blast. Each body therefore called
`mine_state::nearest_unarmed`, which scans all 19,722 terrains and linearly searches the
mine fuse table for every mine candidate: roughly 1e9 to 1e10 operations per tick.

## Production fix

- `src/sim/barrel_state.rs`: `prune` collects live barrel centres once into a `BTreeSet`
  keyed by `(x.to_bits(), y.to_bits())` and retains in O(terrains + fuses), instead of a
  terrain scan per fuse; `tick_fuses` walks the fuse table directly in O(fuses) instead of
  scanning every terrain and searching the table for each one.
- `src/sim/blasts.rs` `apply_mines`: build the unarmed-mine centre list once per pass in
  terrain order, find the nearest with `mine_state::nearest_unarmed`'s exact `<=` tie rule,
  and remove a centre when it is armed so later bodies see the same skip-armed semantics.
  Same body gates, same nearest choice, same one `MineArm` per arm. Only the redundant
  full-terrain rescan is gone; `mine_state.rs` was left byte-identical.
- No fixture, tick count, reach, damage or fuse value was relaxed. The 22 `mine` tests stayed
  green and `four_thousand_strokes` passed in 37 s, below the HEAD control's 54 s. The final
  gate passed with `GATE_EXIT=0`; `1543 passed; 0 failed; 17 ignored` on the library target.
