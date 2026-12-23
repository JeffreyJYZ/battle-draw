# Sync-order follow-ups: strategy cadence, formation guards, fear decay order, cohort radius

Address the remaining bounded approximations listed in `docs/reports/2026-12-23-sync-order.md` on branch `fix/sync-order-followups`, cut from current main after the sync-order PR (one tree, no worktree). Verify exact bundle lines yourself with `read` ranges on `docs/research/assets/c3e6031.pretty.js`; flag factual errors.

## Items (implement bounded exact; report unbounded with evidence)

1. **Strategy cadence/holding** (`:5821-5870`): production `cohort_intel::pass` currently runs every tick; bundle strategy runs only `tick % 15 == 0` and `!holding` (`:5823`). Verify what `holding` means and production equivalent; port exact cadence/gating and `intel_since` edge behavior, tests for tick offsets and hold skip. Check `unit`/world tick numbering against bundle tick increment order.
2. **Formation early skip** (`:5899-5900`): bundle skips `alive == 0 || drilled == 0 || size == 0`; production runs periodic relayout/march-stamp bookkeeping for non-drilled/empty cohorts (`formation_sync::sync_cohort_formations`). Add exact guards while preserving wheel/layout/marching behavior for drilled non-empty cohorts; tests for empty/non-drilled skip.
3. **Fear decay order** (`:6844`): production `records.fear.decay` runs before perception; bundle `fields.decay` runs after all systems. Verify exact production call and bundle effect, move to exact phase if bounded with tests; if order is semantically inert prove/record.
4. **Cohort variance radius** (`groups.update` `:2912-2914`): inspect formula and bundle consumers of the computed field; production `Cohort` lacks it. If bounded and used by existing/portable systems add field/update/tests; if no reachable consumer, prove with `rg` and document status in PARITY/report.
5. **Morale-before-brain separation** (`:6098-6148`): production combines morale and brain per unit inside `step::step`; inspect whether splitting into a morale pass over all units before brain is bounded and exact; if too broad/risky, record exact evidence and leave existing behavior. Do not break existing state/morale tests.
6. Update PARITY and report; keep prior records truthful.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated visual/cavalry/editor files.
- Deterministic tests in <=200 modules driving production; fail-on-old sequentially per behavior with byte-identical restore sha256 before/after and exact red output.
- Foreground targeted tests (`cohort`, `formation`, `flock`, `charge`, `morale`, `battle`, `determinism`) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may move only if behavior truly changes; run determinism, re-record only dated/measured attribution/need, never relax assertions.
- New report `docs/reports/2026-12-23-sync-order-followups.md` with bundle lines, production changes/skips with exact evidence, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining blockers, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`, never `rg -rn`, no shell `read`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
