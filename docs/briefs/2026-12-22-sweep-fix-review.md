# Read-only review of final sweep fixes

Review the four sweep-fix commits/PRs on the current tree (`fix/final-sweep-nearest-enemy` at `01edc72`, which includes the merged main content plus PRs #207/#208/#209/#210 changes) strictly read-only. Write only `docs/reports/2026-12-22-sweep-fix-review.md`; no code, builds, tests, gate, commits, pushes, GUI, or branch switches.

## Scope

- Inspect the actual diffs and current source for:
  - Cavalry wet Engage single melee/walkSpeed and hold parity test (`src/sim/cavalry.rs`, `step.rs`, `step_move.rs`, cavalry tests, `docs/reports/2026-12-22-final-sweep-cavalry.md`).
  - Formation wheel `src/sim/formation_wheel.rs`, `formation_sync.rs`, `formation.rs`, `world.rs` and tests/reports including bundle-faithful `reportContact` addendum.
  - Snapshot `unit_world` map and field flash/squash lookup (`src/sim/snapshot.rs`, `snapshot_rebuild.rs`, `src/battle/field.rs`, tests/report).
  - `nearest_enemy` no-grid prop filter removal and tests/report (`src/sim/combat.rs`).
- Check bundle evidence in `docs/research/assets/c3e6031.pretty.js` for each behavior claim (read provided ranges). Look for correctness bugs, missed integration paths (e.g. other snapshot consumers, other callers of `nearest_enemy`, propagation of `contact_x/y`/`marching`/`wheel`, stale `charging`/layout behavior, wet Engage steering/cooldown gaps, props in other effects arrays), weakened or duplicated tests, determinism/golden risks, warnings introduced, line-cap regressions, and stale/false report claims.
- Distinguish concrete user-visible defects from accepted/recorded approximations; rank findings by impact with file:line and evidence; if a fix is actually correct, state that plainly with what you verified. Do not invent style nits.
- Working rules: `rg`, `fd`, `read`/`sd`, never `sed`/`grep`/`find`, no `python3`, no `echo` separators, no `|| true`/bare `true`, no dashes em? (normal prose only), no sleeps. Foreground shell only; never background. Batch independent calls; finish in one turn with report path and ranked summary. DO NOT WASTE TURNS.
