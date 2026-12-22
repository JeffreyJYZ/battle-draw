# Port daze unit-rotation wobble and bounded Jt rotation terms

Implement the daze unit-rotation wobble from the bundle on branch `fix/daze-wobble`, cut from current `origin/main` (`77e9ed3`, all PRs #199-#221 merged). One tree, no worktree. Bundle `docs/research/assets/c3e6031.pretty.js`; verify exact lines yourself with `read` ranges; flag factual errors.

## Bundle behavior to verify and port

- Animation pose writer `Jt` (`:26154-26204`) written to unit draw angle `Y[he+2]` (`:26249`); vertex shader applies it (`:22207` and `:22213`). Verify the exact rotation pivot, units, order relative to facing mirror / squash / shear / feet, and what `V` is (global time/frame?).
- Specifically port the reachable **daze wobble**: `if (Qt > 0) Jt += 0.18 * Math.sin(9 * V + i) * Qt` (`:26170`) where `Qt = clamp((stun - 0.15)/0.35,0,1)` (already published as `daze`) and `i` is the unit's index (verify how production can publish the exact index/phase, e.g. via unit_world or SnapMotion field; do not substitute an approximate seed without proving equivalence).
- Port the other `Jt` terms that are bounded from existing/publishable production state, verifying exact formulas/order:
  - stun velocity tilt `if (B[i] > 0) Jt += clamp(vx[i]*wt/300, -0.45, 0.45)*wt` (`:26171-26172`; `B` is stun).
  - `spin * (V - thrownAt)` (`:26174`) if production carries unit spin/thrownAt or a bounded equivalent; `z.slipTilt*wt` (`:26175`) and `Bt` (`:26176`) if sources exist; cough tilt `:26201-26204` using `cough_at`/`stun`? verify `ut` condition (`coughAt` and time) and `Ie` helper `:237??`; base gait lean `:26154-26158` if `Kt/Wt/Xt/Ut` are representable exactly from existing published channels; hit jolt `this.jolt[i]` (`:26178-26199`) if production has or can cleanly add the exact bounded spring/jolt state; AntHill zeroes `Jt` (`:26200`).
  - If any term needs state that is genuinely absent and unbounded, prove with exact source/bundle evidence, port everything else exact, and record remainder precisely; do not block the daze wobble on unrelated large effects.

## Production wiring

- Add a rotation channel to `Frame` (`src/visuals/frame.rs`) and draw/layer path (`src/visuals/draw.rs` / callers) matching the shader's exact pivot and order (including mirror/squash/shear/duck); angle 0 must render byte-identically to current main. Keep draw.rs <=200 lines by splitting helper/module if needed.
- Publish needed fields from `SnapMotion` (`src/sim/snapshot_motion.rs`, `snapshot_rebuild.rs`) and map through `Motion` (`motion.rs`, `motion_from.rs`); update `field_bench.rs` exhaustive fixtures. Neutral controls unchanged.
- Update PARITY/mood/daze docs that list unit-rotation wobble as unported.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated formation/cavalry/editor files.
- Deterministic tests in <=200 modules driving production: Frame rotation math about exact pivot/order vs bundle; daze angle at sample time/index/daze values (including stun thresholds); stun tilt/cough/gait terms if ported; zero angle byte-identical shape; field drawn geometry rotates for a dazed unit vs neutral; controls unchanged. Tests drive production functions, not copies.
- Execute fail-on-old sequentially per behavior with byte-identical restore sha256 before/after and exact red output.
- Foreground targeted tests (`visuals::tests::layers`, `battle::field`, `draw`, `daze`, `motion`, `snapshot`, `determinism`) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden should stay unchanged for render-only changes; verify determinism, never relax assertions.
- New report `docs/reports/2026-12-23-daze-wobble.md` with bundle lines, production changes/skips with exact evidence, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining blockers, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`, never `rg -rn`, no shell `read`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
