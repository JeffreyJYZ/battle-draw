# Port exact cohort update ordering (groups.update, formation, brain reportContact)

Fix the recorded `sync_cohorts` one-tick-stale ordering on branch `fix/sync-order`, cut from current main content after the contact reaction wiring PR (one tree, no worktree). Verify exact bundle lines yourself with `read` ranges on `docs/research/assets/c3e6031.pretty.js`: `step()` call order around `:6829-6845`, `groups.update` (`:2871-2922`), strategy `:5821`, formation `:5894` (wheel `:5916-5953`, charging branch `:5901-5913`), morale `:6098`, brain `:6148` and `reportContact` call `:6085-6088`. Also read `docs/reports/2026-12-23-remaining-divergences.md` section 2d and production `src/sim/battle.rs`, `world.rs`, `formation_sync.rs`, `formation_wheel.rs`, `cohort_intel.rs`, `step.rs`, `ai.rs`. Flag factual errors in prior reports/brief.

## Required work

1. Map production's current merged phases: `battle::tick` alert decay/cohort_intel, perception/target acquisition, unit loop `step::step`, lifecycle `w.sync_cohorts(dt)` (`world.rs`), `sync_cohort_formations` centroids/contact/age/wheel/layout, `layout_cohort` mutating slots/positions. Compare each phase/order with bundle:
   - bundle `groups.update` runs before system updates and computes centroids/pressure/inContact (from previous brain markEngaged? verify), expires contactAge, alert decay etc.
   - `formation` runs wheel/marching before brains and before morale? verify exact order among strategy/formation/morale/brain registrations (`:6843` order and module registrations).
   - `reportContact` runs in brain (after target acquisition/perception) with current tick contact; wheel/layout reads previous tick's contact result. Charge emit/markEngaged also brain-side.
2. Refactor production cohort updates into the exact phase order with bounded changes (new helper functions/modules <=200 as needed):
   - prevent layout/centroid/wheel/contact updates from running one tick late relative to units; keep `layout_cohort` semantics/positions exact when it runs;
   - separate `groups.update` (centroids, pressure, aging, inContact/alert decay), formation wheel/layout, and brain-side reportContact/markEngaged/charge emission precisely as bundle;
   - preserve existing public behavior/API where possible and tune tests; do not break event ordering, determinism, or unrelated systems.
3. Add deterministic ordering tests that can prove tick timing (e.g., a target contact/wheel/front/charging/contact_since change is observed in the same tick as bundle order, not one tick later; centroids used by reportContact/wheel are current tick; layout mutation timing matches); compare against bundle sequence evidence.
4. Update PARITY/divergence report records; if any part cannot be separated without risking broad behavior, report exact blocker/evidence and implement bounded ordering fixes.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated visual/cavalry/editor files.
- Deterministic tests in <=200 modules driving production; fail-on-old sequentially per behavior with byte-identical restore sha256 before/after and exact red output.
- Foreground targeted tests (`formation`, `flock`, `charge`, `cohort`, `hold_alert`, `ai`, `state`, `step_move`, `battle`, `determinism`) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may move if behavior truly changes; run determinism, re-record only dated/measured attribution/need, never relax assertions.
- New report `docs/reports/2026-12-23-sync-order.md` with bundle sequence evidence, production changes/skips, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining blockers, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`, never `rg -rn`, no shell `read`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
