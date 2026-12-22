# Final sweep: nearest_enemy prop filtering differs between grid and no-grid paths

Fix finding 6 of `docs/reports/2026-12-22-final-defect-sweep-main.md` on branch `fix/final-sweep-nearest-enemy`, cut from current main content after other sweep fixes (one tree, no worktree). Verify current source yourself: `src/sim/combat.rs:21` vs `:57`, spatial grid build/query, `Unit::is_prop`, hill setup/team, and bundle targeting rules in `docs/research/assets/c3e6031.pretty.js` (search `queryRadius`, targeting filters, hill/prop handling) to decide the correct rule rather than guessing. Flag factual errors in the sweep report/brief.

## Required fix

`nearest_enemy` excludes `v.is_prop()` in the no-grid path but the grid path checks only `alive` and `team`, so in real battles a unit can acquire an enemy hill/prop as target while unit tests without a grid cannot reproduce it. Decide the correct rule from the bundle (if hills are truly targetable, remove the no-grid prop filter; if not, filter props in the grid path too so both paths agree). Apply the same rule in both paths; ensure grid/no-grid return the same enemy for identical worlds. Keep changes minimal, no module reorder, file <=200 lines, do not touch HUD report, crops, Cargo/vendor, existing reports/briefs or unrelated files.

## Proof

- Tests in <=200 module: world with grid and without grid returns the identical nearest enemy when an enemy hill/prop is nearer than a real unit; targeted enemy hill behavior matches bundle rule; normal nearest-enemy tie/order controls unchanged. Use production `nearest_enemy` both ways, not a copy.
- Execute fail-on-old sequentially with byte-identical restore sha256 before/after; capture exact red test output.
- Foreground targeted tests (`combat`, `ai`, `battle`, `determinism` if sim state affected) raw output (never pipe a test run through any filter), `cargo fmt --check`. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may change only if targeting truly changes; run determinism, re-record only dated/measured need, never relax assertions.
- New report `docs/reports/2026-12-22-final-sweep-nearest-enemy.md` with bundle evidence for chosen rule, production change, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
