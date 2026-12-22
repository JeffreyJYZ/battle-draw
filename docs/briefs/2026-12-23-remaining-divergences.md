# Remaining recorded divergences: verify, implement bounded ones, record the rest accurately

Audit and resolve bounded remaining divergences on branch `fix/remaining-divergences`, cut from current main content after the visual-gaps PR (one tree, no worktree). Read `PARITY.md` section 9, `docs/reports/2026-12-23-roman-marching.md`, `docs/reports/2026-12-22-sweep-fix-review.md`, and the bundle `docs/research/assets/c3e6031.pretty.js` with `read` line ranges. Verify every claim yourself; do not trust stale reports. If a bounded correct port exists, implement it with tests; if not, prove exact evidence and record the divergence accurately.

## Items

1. **`contactSince` and group-contact reactions**: bundle `reportContact` sets `contactSince` when `contactAge > 2` (`:2851`), read by the movement helper at `:11858` and the holds-ground Alert reaction at `:12926`. Production `formation_wheel.rs` currently corrects its doc to say not ported; production has per-unit `react_time`/`tick_reaction`. Inspect whether the corresponding reaction/alert/movement consumer is bounded and meaningful (check current step/ai/step_move/state paths and bundle call sites). If bounded, add `contact_since`/`contact_x/y` reaction semantics exact with tests; if production lacks the underlying consumer entirely and porting it would change broad AI behavior, record exact evidence and keep the divergence clear in PARITY.
2. **Roman marched-cohort remaining items** from `2026-12-23-roman-marching.md`:
   - Heard-march audio (`amb-march`/`amb-march-crowd`, footstep skip count): verify production audio has no such voices/synth; if bounded synthesize/port exact behavior? likely unbounded: prove with source lines and record.
   - `stampAt` 0.22 s size bob (`:23830-23847`, `:24172-24175`): assess whether production animation/snapshot can carry a cohort march-stop stamp time cleanly; if bounded implement and test; otherwise report exact blocker.
   - `nav.direction` route around blocked objects: verify production has no nav grid/routing; record exact evidence if unbounded.
   - `sync_cohorts` one-tick stale vs bundle `groups.update` before brains: inspect `battle::tick`/world order; if moving/updating formation bookkeeping before the unit loop is bounded, matches bundle and gates/tests hold, implement with regression tests; otherwise report exact risk/evidence.
   - `inStep` gait approximated by `drilled`: verify bundle `:5587-5593` and all defs: if only Roman has both `inStep` and `drilled`, document it is exact for reachable brushes rather than an approximation (or implement gait table if trivial).
3. **Other recorded approximations**: sweep PARITY and recent reports (`aim` steady-state vs look spring, `naked` false, hold-offset `at`, `slip`/`stagger`, plague structural mask, any `wet Engage`/`X` remaining notes) and confirm each record is accurate and current after recent fixes; correct stale PARITY text only with evidence. Do not invent missing channels.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, crops, Cargo/vendor, existing reports/briefs, or unrelated formation/cavalry/visual code beyond needed fixes.
- For each behavior change: deterministic tests in <=200 module driving production, fail-on-old sequentially with byte-identical restore sha256 before/after and exact red output. For pure documentation/verification items: quote exact file:line and command evidence.
- Foreground targeted tests (`formation`, `flock`, `charge`, `step_move`, `battle`, `ai`, `anim`, `determinism`, audio/noise if touched) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may move only if sim behavior truly changes; run determinism, re-record only dated/measured need, never relax assertions.
- New report `docs/reports/2026-12-23-remaining-divergences.md` with per-item status evidence, changes/tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
