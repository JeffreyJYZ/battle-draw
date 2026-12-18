# Next-slice feasibility audit 36

Base `73d3c92` (PR #197 water fix). Static source + bundle only; no gate/test/build run.

## Findings

No new concrete user-visible defect found in the audited app-wide areas (UI/controls, snapshot/rebuild/restore/undo-redo, records/kills/stats, audio lifecycle, input/hit-test, resize, persistence, hot loops, panic/NaN paths). The remaining parity surface is still 124 rows: 81 match / 36 differs / 1 missing / 6 invented, with 23 accepted divergence + 10 accepted-by-rule + 4 deliberate additions and Open 0.

### Hygiene (non-blocking)
- `src/sim/unit.rs` is 225 lines, 25 over the repo's 200-line cap (already recorded in audit 35). Pre-existing; split only when a future edit lands. No functional impact.

## PR #197 water fix verification

Cross-checked `src/sim/water_life.rs` against `docs/research/assets/c3e6031.pretty.js:856-884`:

- Quench branch `c3:856-868`: code sets `burning=0`, emits one `1 + radius/12` Steam puff at `p.y - radius`, plus the Steam sound. No second 0.8 puff. Match.
- Kindled-clear branch `c3:870-881`: code clears `kindled` and emits the 0.8 puff at `p.y - 1.5*radius` unless `giant && depth < DEEP_LEVEL`. Match, including the giant-deep exception.
- AntHill drown `c3:882-884`: code applies `HILL_DROWN_PER_SEC * depth.min(1.0) * dt` and the `(tick + i) % 20` splash every wet tick, independent of burning/kindled. Match.
- `burningAt` has no port counterpart (no oil field) and is treated false, as recorded.
- `water_life_regress_tests.rs` (4 tests) proves the two regressions and both puff counts; fail-on-old evidence in `docs/reports/2026-12-18-water-life-fix.md` is sound (2 red, restored byte-identically modulo `cargo fmt`).

## Verified clean

- Audio routing/name-row/gain folds recorded through 2026-12-18 remain internally consistent with `audio/route.rs` and `audio/names.rs`; no new route arm found missing.
- `result_highlight_falls.rs` unwrap sites are guarded by preceding non-empty filters (`own`, `cause_word`), so no reachable panic.
- `specials_blast.rs:58` `w.projectiles.last().unwrap()` runs immediately after a push, so safe.
- `giant_throw.rs:130` `target.unwrap()` is reached only after `valid` includes `target.is_some()`, so safe.
- `spawn.rs:265` `stroke.points.last().unwrap()` is on the stroke-construction path where points are non-empty by construction.

## Report factual errors

None new found in this pass. `docs/reports/2026-12-18-water-life-fix.md` matches the landed diff and bundle lines. The uncommitted `docs/reports/2026-12-14-hud-pass.md` rewrite and `crops/` directory are pre-existing working-tree state and were not touched.

## Recommended next action

No open parity rows remain (Open 0). The next slice should be owner-gated only: a file-size split of `src/sim/unit.rs` (225 lines) and any further accepted-divergence rows the owner wants to close. Full gate left to coordinator.