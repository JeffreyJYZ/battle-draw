# 2026-12-18: thirty-second residual slice feasibility (read-only)

Static/source audit only. Base HEAD `aafbe4b` (PR #190, golden digest `0xe01b76faf95b9ee6`). No production file, test, data, PARITY, asset, brief or existing report edited; no gate, test, build, capture, GUI launch, commit, push, sleep or background shell.

## 0. Factual checks

1. Brief lines 1-4 hold. `git log -1` = `aafbe4b`; `git log -1 origin/main` = `c29ae1b`; `git status --short` shows only the pre-existing HUD report edit and `crops/`, untouched.
2. PRs #186 (peel slip), #187 (ice bridge), #188 (ice voice names), #189 (ricochet Spark) and #190 (deflect) are all landed and merged on `aafbe4b`; their production files and tests are present (`src/sim/ice_events.rs`, `src/battle/effects/kinds.rs` Spark, `src/sim/projectile_deflect.rs`, `src/sim/projectile_deflect_tests.rs`).
3. PARITY counts hold: 124 rows, 81 match / 36 differs / 1 missing / 6 invented; of the 37 differs-or-missing rows, 23 accepted divergence / 10 accepted by rule / 4 deliberate additions, Open none (`PARITY.md:9-18`).
4. No new factual error found in the brief or prior reports beyond the already-recorded ones (feasibility-30 line-count drift, feasibility-31 wording). All cited production paths still resolve at `aafbe4b`.

## 1. New concrete mismatches / bad behaviors found

None beyond the already-accepted divergences and queued work. Source scan of `src/` (non-test) for panic-prone indexing, non-finite arithmetic, division by zero, out-of-bounds and stale state found only the already-guarded sites (e.g. `giant_throw.rs:130` `target.unwrap()` behind `Some` check, `ice_events.rs:27` guarded by `!broken.is_empty()`, `combat.rs:39-45` clamped grid bounds). No new code-reachable bad behavior was found that is not already an accepted divergence or queued slice.

## 2. Ranked next candidates

### 1. Flying hats pool (queued, dispatch-ready)

Already briefed at `docs/briefs/2026-12-18-flying-hats.md` and recipe `docs/briefs/2026-12-18-flying-hats-recipe.md`. Bundle `c3:11284-11312` (spawn) + `:2556-2609` (pool) + `:27135-27197` (draw). Production: new `sim/hat_pool.rs`, `sim/world.rs`, `sim/explosion.rs` hat arm, `sim/snapshot_rebuild.rs`, `battle/effects/draw.rs` + writer, headgear reuse. ~200-300 lines over 6-8 files plus render channel and capture. Single writer, no worktree. Golden digest may move; re-record with attribution.

### 2. Full alight (projectile `alight` + unit `kindled`) (queued)

Brief `docs/briefs/2026-12-18-full-alight-recipe.md`. Bundle `c3:1986` (projectile alight), `:22397` (arrow kindled), consumers `:3644-3661`, `:3863`, `:3913`, `:28130`, `:11069`, `:21957`. Production: `sim/projectile.rs` add `alight: bool`, `sim/unit.rs` add `kindled` distinct from `burning`, renderer stuck-arrow flame. ~120-200 lines. Cross-cutting but no owner gate.

### 3. flinchAt / duck (queued)

Recipe `docs/briefs/2026-12-18-flinch-duck-recipe.md`. Bundle `c3:11234` sets `flinchAt = time` on morale suppression (`tt`); consumer `c3:24201-24203` (0.61 s window) plus duck animation. Production: `sim/unit.rs` add `flinchAt: f32`, morale/damage set it, `step_move.rs` duck goal, render. ~80-140 lines. No owner gate.

## 3. Recommended next action

Dispatch flying hats pool alone as the next implementation lane: one job, one writer, disjoint files (`sim/hat_pool.rs`, `sim/world.rs`, `sim/explosion.rs`, `sim/snapshot_rebuild.rs`, `battle/effects/draw.rs`, headgear). Targeted tests plus fail-on-old only; full gate, digest check and CI watch belong to the coordinator. Proof: hat spawn pool record (position/velocity/spin/RNG draw order), ring capacity/clear, analytic gravity/bounce/fade/two-pass draw, snapshot roundtrip. No GUI launch.

## 4. Facts / blockers for coordinator

- No bounded single-field slice remains after ice voice names (PR #188); every remaining item is infrastructure or an accepted divergence. Expect no one-line slice.
- WaterShock layer count (`c3:7467-7482`) stays owner-blocked; do not dispatch without explicit word.
- Full alight, flinchAt/duck need bundle reads before sizing; estimates above are rough.
- Flying hats and Spark share no files, but Spark already landed; flying hats is the next cheapest larger phase.
- PARITY stays 81/36/1/6 with buckets 23/10/4 = 37; all candidates are wording-only there.
- No gate, test suite, build or capture run in this audit; no completion claim is made.

Report path: `docs/reports/2026-12-18-next-slice-feasibility-32.md`.
Summary: no new bounded slice beyond queued work; flying hats pool remains the cheapest dispatch-ready larger phase, followed by full alight and flinchAt/duck. PARITY counts and buckets unchanged.