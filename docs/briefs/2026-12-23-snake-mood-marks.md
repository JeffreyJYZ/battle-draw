# Port Snake moodMarks position and forced mood 0

Implement the remaining Snake moodMarks gap on branch `fix/snake-mood-marks`, cut from current main content after the snake-daze-eye PR (one tree, no worktree). Verify exact bundle lines yourself with `read` ranges on `docs/research/assets/c3e6031.pretty.js`: shader `:22213` snake branch `moodMarks` call (`top + vec2(0.0, 2.45)` reported, mood argument `0.0`), moodMarks definition, snake head/top coordinates/agape; production `src/visuals/mood_marks.rs` (`head_offset`, draw), `mood_marks_draw.rs`, `tests/mood_gaps.rs`, `snake_eye.rs`, geometry Snake. Flag factual errors in prior report/brief.

## Required work

1. Verify exact Snake `moodMarks` call: position `at` formula in drawn layer coordinates (relative to snake body/head/top and any pose/facing), and mood argument. Prior report says mood is passed `0.0` so Snake never draws sweat/anger, only daze stars when daze>0.2; verify.
2. If bounded, add exact Snake `head_offset` (and any pose-dependent offset inputs; publish exact fields if missing) and force mood=0 for Snake in the overlay path, keeping all other brushes/bean unchanged. Tests: dazed Snake stars at exact Snake offset vs bean control; frightened/angry Snake draws no sweat/anger but dazed Snake draws stars; calm unchanged byte-identical; existing other-brush mood offsets still pass.
3. If an input is genuinely unavailable, prove with source/bundle evidence and implement the bounded part; update PARITY/report accurately.

## Constraints and proof

- Keep every changed/new file <=200 lines where possible (existing over-cap files minimal edits); no unrelated mod reorder; do not touch HUD report, `crops/`, Cargo/vendor, existing reports/briefs, unrelated formation/cavalry/editor files.
- Execute fail-on-old sequentially with byte-identical restore sha256 before/after and exact red output.
- Foreground targeted tests (`visuals::tests::layers`, `mood`, `daze`, `snake_daze`, `draw`, `battle::field`, `determinism`) raw output (never pipe a test run through any filter), `cargo fmt --check`, `cargo clippy --all-targets` zero warnings. Do NOT run full gate/scripts/gate.sh; no background shells/commits/pushes. Golden unchanged expected; verify determinism, never relax assertions.
- New report `docs/reports/2026-12-23-snake-mood-marks.md` with bundle lines, production changes/skips, tests, fail-on-old sha256/red output, golden result, exact `wc -l`, changed files, remaining blockers, full gate left coordinator. Do not edit existing reports/briefs.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`, never `rg -rn`, no shell `read`.
- Never pipe a test run through any filter; print raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
