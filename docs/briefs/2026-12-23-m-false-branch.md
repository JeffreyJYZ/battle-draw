# Port m false-branch Idle + per-brush wander helpers

Implement the recorded false branch of group-memory helper `m` on branch `fix/m-false-branch`, cut from current main content after the Roman-y PR (one tree, no worktree). Bundle `docs/research/assets/c3e6031.pretty.js`; read exact bundle lines and each per-brush brain's no-target branch yourself. Read `docs/reports/2026-12-23-contact-reaction-wiring.md` for the call-site map and `src/sim/contact_reaction.rs`. Flag factual errors.

## Required work

1. For every brush in `m`'s call-site table (Dragon, Flamethrower, Grenadier, shared ranged/Soldier, Rat, Ant, Zombie, Cavalry, Knight absent, Ape, Mage, Snake, Giant, Archer, Ninja; verify current reachable list), read the false branch after `m(...) == false`:
   - state becomes `Idle` (verify exceptions like Ant colony-invalid path / Snake true branch `Advance+O` handled already),
   - what `Idle` does / whether it brakes or moves,
   - the exact per-brush wander helper call (`A.a(..., 0.5*walkSpeed, 120)`, Rat `7`, Ape `38`, Snake `40`, Giant params, Zombie heading wander, etc): read each helper definition/formula, RNG draws, wall/water/mine rules, timers, priorities.
2. Implement exact bounded per-brush false-branch behavior in production (`contact_reaction.rs`/new <=200 modules/`step_move.rs`), replacing the kept centroid fallback only for the brushes whose bundle brain reaches this branch; preserve non-calling units and true branch exactness. If a helper is shared, port once with exact parameters. Consume RNG only where bundle does and in exact order; update golden/tests with dated/measured attribution if it moves; never relax assertions. If a specific brain/helper is genuinely too complex to port bounded, prove exact evidence and implement all bounded helpers.
3. Add deterministic tests per brush family/false branch: Idle state and velocity/brake/wander direction/RNG sequence/deadband/params, non-calling Boar/Necromancer controls, true branch unchanged, golden/replay. Update PARITY/report.

## Constraints and rules

- Keep changed/new files <=200 lines where possible (existing over-cap files minimal edits); no unrelated module reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated visual files.
- Fail-on-old sequentially per behavior with byte-identical restore sha256 before/after and exact red output. Foreground targeted tests (`contact_reaction`, `cohort`, `ai`, `state`, `step_move`, `battle`, `determinism`) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden may move only if behavior truly changes; run determinism, re-record only dated/measured attribution/need, never relax assertions.
- New report `docs/reports/2026-12-23-m-false-branch.md` with bundle lines/helper formulas, production changes/skips, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining blockers, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`, never `rg -rn`, no shell `read`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
