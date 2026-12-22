# Roman marched-cohort behavior and remaining marching consumers

Implement bounded Roman marched-cohort behavior from the bundle on branch `fix/roman-marching`, cut from current `origin/main` (`afb04da`, all PRs #199-#212 merged). One tree, no worktree. Bundle source `docs/research/assets/c3e6031.pretty.js`; read exact ranges yourself and flag any factual errors in this brief or prior reports.

## Bundle authority to verify first

- Drilled brain / Roman formation branch `:5600-5727`, especially `:5679-5710` (`front`, `marching`, `inContact`, `objX/objY`, walls/mines LOS, `walkSpeed` goals/facing, Advance vs Idle) plus close-contact/charge branches `:5616-5678` so the new branch does not break them.
- `marchHeard` / Roman count `:8415-8629` (`:8421` skip, `:8622` count, audio triggers around `:8629+`).
- Animation stamp timing `:23830-23847` and stride phase override `:23934-23944`.
- Existing production: `src/sim/formation.rs`, `formation_sync.rs`, `formation_wheel.rs`, `world.rs` Cohort fields (`marching`, `front`, `obj_x/y`, `in_contact`), `step.rs`, `step_move.rs`, `ai.rs`, `anim.rs`, `snapshot_motion.rs`, audio/noise systems, and PARITY section 9 divergence note. Verify `marching` is currently written but unconsumed.

## Required work (implement bounded behavior; report anything genuinely not bounded/representable)

1. **Drilled branch (Advance/Idle/front facing/goal)**: when a drilled Roman cohort member reaches the post-close/charge formation branch, set facing to cohort front; if `marching == 0`, state = `inContact ? Advance : Idle`; if `marching != 0`, state = `Advance`, and if walls LOS or mines block the path to `(obj_x, obj_y)` move toward the object at `walkSpeed`, else set goal along `front * walkSpeed`. Preserve stun, Flee, close-contact Engage, charge and non-drilled generic behavior exactly. Use the existing production goal/movement representation rather than inventing an incompatible one; keep new logic in a new <=200 module if files would cross the cap (formation.rs is at 200, world.rs already over).
2. **Heard-march audio/count**: inspect `:8415-8629` and production audio/noise/marchHeard equivalent. If a bounded port exists, implement Roman marching count feeding heard-march/music/audio behavior and add deterministic tests; if production has no compatible heard-march state/audio, state exact evidence and keep the divergence explicit rather than faking it.
3. **Stride phase override**: at `:23934-23944`, when `inStep && drilled && marching`, stride phase uses `walkSpeed/(stride*radius)*U` instead of normal motion delta; port exact formula/conditions into production anim/snapshot path if bounded and test it; report if production lacks `inStep`/stamp state needed.
4. **Stamp timing**: inspect `:23830-23847`; if production has the corresponding stamp state/path implement the marching/stamp rule; if it has no such state, prove it with `rg` and record the remaining divergence precisely in PARITY (remove now-implemented marching divergences from the obsolete list).
5. Update `Cohort::marching` doc and PARITY section 9 so documented divergences match reality exactly; do not claim unported consumers are done.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible; existing over-cap files minimal edits; no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, or unrelated animation/cavalry/snapshot/editor files beyond what the march/stride port requires.
- New deterministic tests in <=200 modules: marching true -> Advance and front-facing with correct goal/LOS-blocked walk toward obj; marching false -> Idle (no contact) vs Advance (inContact); non-drilled control unchanged; close-contact/charge branches unchanged; stride phase override and any heard-march count test implemented. Tests must drive production functions, not reimplement them.
- Execute fail-on-old sequentially for each behavior change: temporarily revert, run targeted test red and capture exact output, restore production byte-identically with sha256 before/after.
- Foreground targeted tests (`formation`, `flock`, `charge`, `step_move`, `battle`, `anim`, `determinism`, audio/noise if touched) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes.
- Golden may move only if sim behavior truly changes; run `cargo test --lib determinism`, re-record only dated/measured need, never relax assertions.
- New report `docs/reports/2026-12-23-roman-marching.md` with bundle lines, production changes, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining divergences, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
