# Read-only review of current uncommitted bug-fix diff

Review the uncommitted bug fixes on branch `fix/perfection-pass` in `/Users/jyz/dev/apps/battle-draw` (base `273a562`) for concrete correctness defects, regressions, test weaknesses, or false claims. This is a read-only review; do not edit any file; write only `docs/reports/2026-12-22-bugfix-diff-review.md`.

## Scope

- Review `git diff` against `273a562` (excluding unrelated `docs/reports/2026-12-14-hud-pass.md`) plus untracked new source/tests/docs in the current tree: draw/drag jitter fix (`sim/spawn.rs`, `editor/canvas.rs`, `spawn_prefix_tests.rs`, determinism golden), visual plague buboes (`visuals/sickly.rs`, `battle/field.rs`, tests), warning fix (`peel_pool.rs`), Roman formation implementation (`formation.rs`, `formation_sync.rs`, `formation_tests.rs`, `world.rs`, `unit.rs`, `battle_setup.rs`, `flock.rs`, `battle_tests_colony_econ.rs`, determinism golden). Roman verification lane may still be editing its files; inspect latest tree and note if transient.
- Check exactness against bundle `docs/research/assets/c3e6031.pretty.js` via `read` line ranges where relevant; check compile/type/syntax hazards statically; check tests are real (not tautological) and fail-on-old claims plausible; check line caps and unrelated edits; check field init/default/serde/snapshot impacts; check `cargo fmt`/formatting hazards; check golden re-records honest and assertions not weakened; check changing `stroke_seed` to first-point-only may introduce repetitive jitter patterns or wrong final layout; check `battles_terminate`/other tests not weakened by berry/soldier formation changes.
- Report ranked concrete issues with file:line, evidence, bounded fix suggestion; pad with clean areas only after findings. Flag factual errors in reports/briefs. No code/build/gate/GUI; use `rg`/`fd`/`read` only, never `sed`/`grep`/`find`, no commits/pushes. Finish with report path and concise summary.

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
