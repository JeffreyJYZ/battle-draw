# Spawn stroke identity, clippy precision, and gate fix

Repo `/Users/jyz/dev/apps/battle-draw`, branch `fix/perfection-pass` (uncommitted tree, base `273a562`). Full gate already failed one test and clippy flagged new precision warnings; finish these three items without commits or pushes.

## Context

Findings 4-6, 8, 9 of `docs/reports/2026-12-22-bugfix-diff-review.md` were addressed by the previous lane (`docs/reports/2026-12-22-bugfix-review-fixes.md`). Two gaps remain in that work plus one gate failure.

## Tasks

1. **Stroke identity for RNG streams (finding 4 residual)** — `src/sim/spawn.rs` sets one `segment_seed(stroke, spacing, a, b)` per segment, so two separate strokes with the same start/width/brush/path still produce identical stamp positions (the bundle drains one global RNG across strokes, `docs/research/assets/c3e6031.pretty.js:8803-8858`). Use the stroke's index in `Drawing.strokes` as deterministic identity: mix it into the seed (make index 0 leave the seed unchanged or accept a recorded golden change, whichever is cleaner), pass it from `spawn_units_impl` (all callers go through it) and from `src/editor/canvas.rs` so the editor preview uses the same index for committed and in-progress strokes as the battle spawn will. Keep prefix stability when appending points to a stroke: appending to the last stroke must not change its index or any earlier stamp. `spawn.rs` is already 395 lines before this change; keep additions tight. Do not break existing public callers/tests: any new public helper can leave old wrappers at index 0, but canvas preview and spawn must agree on the index mapping.
   - Add tests in `src/sim/spawn_prefix_tests.rs`: two identical strokes in one `Drawing` produce different stamps (not identical positions), and appending a tail point to the second stroke leaves its earlier stamps bit-identical.
   - If the golden in `src/sim/determinism_tests.rs` moves, re-record it and extend its comment to name the stroke-index seed; do not relax any assertion.

2. **New clippy warnings** — `cargo clippy` flagged `float has excessive precision` at `src/visuals/sickly.rs:105` and `:106` (`43758.5453`). Use the exact value clippy suggests (or a shorter literal with identical f32 bits; show the bit equality if not the suggested literal). Do not introduce any new warning in files this branch touches.

3. **Gate test failure** — full gate failed `sim::battle::tests::colony_econ_tests::a_hill_past_sixteen_indoors_hatches_soldiers_at_the_twenty_percent_share` at `src/sim/battle_tests_colony_econ.rs:108`: expected indoors `31`, observed `26`. Re-run it, confirm the hatch-gate assertions above still pass, and update the expected end snapshot to the observed value with a comment naming the per-stroke/index spawn stream change (end snapshot, not the hatch gate).

## Verification and report

- Run targeted tests: `cargo test --lib prefix_tests`, `cargo test --lib colony_econ_tests`, `cargo test --lib determinism_tests`, `cargo test --lib editor::canvas`, `cargo test --lib sickly_overlay`.
- Run `cargo clippy 2>&1` and quote the warnings remaining in any touched file (must be zero).
- Run `cargo fmt --check`.
- Do NOT run `scripts/gate.sh` or any full gate; coordinator owns it.
- Run fail-on-old for task 1 (revert the index mix, show the new identical-strokes test failing, restore byte-identically with sha256 before/after).
- Write `docs/reports/2026-12-22-spawn-identity-fixes.md` with changed files, wc -l for changed/new files, test and clippy output, fail-on-old evidence, golden change if any. Do not edit existing reports or briefs.

## Working rules

- One tree, no worktree. Foreground shell only; never background shell. No sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- No commits, pushes, GUI/probes. Do not touch `docs/reports/2026-12-14-hud-pass.md`, `crops/`, Cargo files, or vendor.
- Keep every new file <=200 lines; keep existing modules' naming/style; do not reorder unrelated modules.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
