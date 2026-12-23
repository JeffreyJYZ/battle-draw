# Snake eye lid and dead-snake rendering

Implement the remaining Snake visual gaps on branch `fix/snake-lid-dead`, cut from current main content after the Jt-remaining PR (one tree, no worktree). Bundle `docs/research/assets/c3e6031.pretty.js`; read exact ranges yourself: shader Snake block around `:22213` (lid formula/clip/color/ink), `writeDeadSnakes` `:27480-27508`, `writeSnakeBody` `:27510-27592`, `writeSnake` `:27300-27340`, geometry Snake in `assets/data/unit-geometry.json`, production `src/visuals/snake_eye.rs`, `draw.rs`, `frame.rs`, `battle/field.rs`, `battle/effects/ghost.rs`, snapshot dead handling (`runs`/ghosts/dead list). Flag factual errors in prior reports/brief.

## Items (implement bounded exact; report unbounded with evidence)

1. **Snake eye lid** (missing from extracted geometry): shader has
   `float lid = max(sdEllipse(e - vec2(0.0, -0.22), vec2(0.34, 0.15)), e.y + 0.2 - 0.12 * e.x); inked(hd, max(lid, upper), base * SNAKE_DARK, inkW * 0.5, aq);`
   with `e = pu - SNAKE_EYE_AT`, and head/layer mapping verified by prior report (`layer = e + (-1.28, -0.2)` in body radii for the eye; verify exact `upper` clip/head frame, `SNAKE_DARK`, `inkW`, base skin color). Implement exact lid fill+ink overlay in `snake_eye.rs`/draw path for both calm and dazed Snake (behind/over ring/pupil in correct shader order), using analytic geometry/path clipping to match bundle formula; left-facing/mirror, shear/squash/turn via Frame; tests compare shape bounds/fills/ink and exact formula points, calm/dazed controls, other brushes unchanged. If exact clipping cannot be represented cleanly, implement the exact ellipse/line region and report any clip gap with evidence.
2. **Dead snake rendering**: inspect `writeDeadSnakes` (`:27480-27508`) and production dead-unit rendering/ghost/removal lifecycle. Determine whether adding dead-snake rendering is bounded in existing field/snapshot/effects systems (dead flag, fade/scale, shut-eye line using recorded layer coords, draw order, cleanup). If bounded, implement exact with tests and deterministic behavior; if the port has no dead-body renderer at all and adding one is broad, prove exact evidence, record remaining divergence precisely, and do not invent partial dead state.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated formation/cavalry/editor files.
- Deterministic tests in <=200 modules driving production shape/draw paths; fail-on-old sequentially with byte-identical restore sha256 before/after and exact red output.
- Foreground targeted tests (`visuals::tests::layers`, `snake_daze`, `draw`, `daze`, `battle::field`, `snapshot`, `determinism`) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden unchanged expected; verify determinism, never relax assertions.
- New report `docs/reports/2026-12-23-snake-lid-dead.md` with bundle lines, production changes/skips with exact evidence, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining blockers, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`, never `rg -rn`, no shell `read`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
