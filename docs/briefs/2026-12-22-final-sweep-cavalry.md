# Final sweep: Cavalry wet Engage melee/walk and trample hold refresh

Fix findings 2 and 4 of `docs/reports/2026-12-22-final-defect-sweep-main.md` on branch `fix/final-sweep-cavalry`, cut from current `origin/main` (`eac5270`, all PRs #199-#206 merged). One tree, no worktree. Verify exact bundle behavior yourself with `read` ranges on `docs/research/assets/c3e6031.pretty.js` (Cavalry brain `15664-15769`, especially wet Engage `15729-15743` and hold/trample `15704-15717` / `15763-15766`, plus `X` melee helper). Flag any factual errors in the sweep report/brief.

## Required fixes

1. **Wet Cavalry Engage must not trample**: `src/sim/cavalry.rs` sends wet Cavalry within 380 to `Engage`; `src/sim/step.rs` then calls generic `attack::attack`, which dispatches `Special::Toss` (Cavalry) to `trample::run` with no wetness check (`src/sim/attack.rs`). Bundle's wet Engage branch walks at `walkSpeed` and inside `radius + radius + 8` performs the ordinary targeted melee `X`, not the radial trample. Route wet Cavalry Engage to the exact melee helper (`cavalry::strike` or equivalent already used for slow/wet Charge) instead of `attack::attack`; ensure dry Charge trample/melee remains unchanged. Also port the bundle's wet Engage walk speed at `walkSpeed` if verified and bounded, including movement arm in `step_move.rs` or the appropriate Cavalry path; report if larger.
2. **Trample hold refresh**: `src/sim/cavalry.rs` arms `subState = 1` and the timer only when `sub_state == 0`; bundle's hold branch re-runs the trample gate every tick and re-arms the timer on every later hit returning > 0 (`:15713-15717`, base `:15763-15766`). Drop the `sub_state == 0` guard so later trample hits refresh the hold (keep exact RNG draws/timing and wet/burn gates per bundle).

## Constraints and proof

- Files: `src/sim/cavalry.rs`, its tests (`cavalry_tests.rs`, `cavalry_strike_tests.rs`), `src/sim/step.rs`, `src/sim/step_move.rs`, `src/sim/attack.rs` only if strictly needed. Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, formation/animation/editor files.
- New deterministic tests in <=200 test module for: wet Cavalry at contact does single-target melee (no radial trample damage/toss/secondary victims) vs dry Charge still tramples; wet Engage moves at bundle walkSpeed; a second trample hit during the hold refreshes the hold timer beyond the first timer while staying in hold until timer expiry. Controls for another Toss unit (e.g. Boar) unchanged.
- Execute fail-on-old sequentially with byte-identical restore sha256 before/after for each behavior change; capture exact red test output.
- Foreground targeted tests (`cavalry`, `trample`, `attack`, `state`, `step_move`, `determinism`) raw output (never pipe a test run through head/tail/rg), `cargo fmt --check`. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes.
- Golden digest may move only if sim behavior truly changes; run `cargo test --lib determinism`, re-record only with dated attribution/measured need and never relax assertions.
- Write new report `docs/reports/2026-12-22-final-sweep-cavalry.md` with bundle lines, production changes, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
