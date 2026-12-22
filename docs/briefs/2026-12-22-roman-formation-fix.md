# Implement Roman formation layout and steering

Implement exact bundle formation from `docs/reports/2026-12-22-roman-formation-recipe.md` on branch `fix/perfection-pass` (base `273a562` plus uncommitted draw-jitter and visual-overlay fixes; do not touch those files). User symptom: Romans do not line up in formation like the official game.

## Required behavior (verify bundle yourself)

- Read bundle `docs/research/assets/c3e6031.pretty.js` with `read` line ranges: `vt` (:3966-4049), formation force (:16943-16963), release/re-layout/charge-end calls (:6892-6893, :5912, :5915), home stamp (:6927-6928), cohort centroid/off (:2871-2922 or cited :2915-2916), defs Roman (:5545-5562), Soldier (:12375-12389), Cavalry (:15634-15650). Verify every constant/formula/order and current production `flock.rs`, `flock_def.rs`, `world.rs` Cohort + sync_cohorts, `spawn_unit.rs`, `battle_setup.rs`, `step_move.rs`, `ai.rs`, `charge.rs`, snapshot/tests. Flag factual errors in the recipe report.
- Add Unit fields `home_x/home_y/slot_x/slot_y` (set home at spawn, slots 0) and Cohort fields `front/files/laid_out/cx/cy/off_x/off_y` (defaults 0). Prefer new `src/sim/formation.rs` <=200 lines for layout/update helpers; keep existing files <=200 (if over-cap, extract helpers into new module and report exact baseline/after growth; do not reorder unrelated lines/module lists).
- Port `vt` layout exactly: members alive in cohort, grid step `1.06*brushSpacing`, centroid, initial PCA/front/files branch, else mean heading + ceil sqrt, row/column sorting and centered `slot_x/slot_y`, store front/files/laid_out/cx/cy. Re-layout trigger when `size < laid_out` and `tick % 12 == cohort_index % 12`; initial layout at battle setup/release for drilled cohorts (Roman only `drilled`); charge-end relayout. Initialize cohort centroid/off for all cohorts.
- Port formation force in `flock.rs::steer` after existing separation/alignment/cohesion and before `motion::apply`: if cohort >= 0 and not charging, `t = def.formation * formation_weight(state)` from existing `flock_def` helper; if `t <= 0` skip; drilled target uses `cohort.cx/cy + rotate(front, slot_x/slot_y)`, non-drilled uses `home + cohort.off`; multiply diff by `t`, clamp vector length to walkSpeed as bundle does, add to goal. Preserve existing flock behavior exactly for zero-formation defs; do not disturb charging.
- Ensure Soldier/Cavalry formation (if nonzero) works; only Roman drilled. Check spawn `home` initialization in all construction paths (unit_mk? tests/existing Unit literals in test files may need fields; update tests mechanically). Serde/snapshot: no new snapshot fields unless required; check compile.
- Golden digest changes due to new forces: measure foreground `cargo test --lib determinism`; re-record only with dated attribution/measured need; never relax assertions. Existing battle tests may change outcomes; fix real breakages honestly, report if any test needs updated expectation.

## Proof

- Deterministic tests in new <=200 module: layout slots centered/sorted/front/files/hash; headless Roman line/formation at tick N produces aligned rows/columns vs old scatter; Soldier/Cavalry formation effect; charging/zero-formation controls unchanged; fail-on-old: temporarily disable formation term/layout, targeted test red capture exact output, restore production byte-identically with sha256 before/after. Report exact evidence.
- Run foreground targeted tests (formation/flock/ai/battle/determinism as needed) + `cargo fmt --check`; no full gate/background shell/commits/pushes.
- Update PARITY wording only (row 11/others wording; counts 124 rows, 81/36/1/6, buckets 23/10/4 = 37). New report `docs/reports/2026-12-22-roman-formation-fix.md` with bundle lines, production summary, tests, fail-on-old, golden result, exact `wc -l`, changed files, full gate left coordinator. If blocker, stop and report exactly.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
