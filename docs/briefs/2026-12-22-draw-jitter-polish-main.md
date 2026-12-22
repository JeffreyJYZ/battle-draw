# Draw/drag jitter follow-up: erase churn and cache collision guard

Finish the open secondary items from `docs/reports/2026-12-22-draw-drag-jitter-audit.md` `## Fix review` on branch `fix/jitter-polish`, cut from current main content after the animation slices. One tree, no worktree. The primary user symptom (in-progress stroke re-stamping) is already fixed in an earlier PR: spawn streams are prefix-stable per segment and per stroke index, canvas cache is content-hash keyed, prefix tests cover straight/curved strokes, widths, brushes, spacings and identical strokes. Do not revert or touch those behaviors, formation/Cavalry/animation/Rune code, HUD report, `crops/`, Cargo/vendor, existing reports/briefs.

## Remaining work (verify current files first; the review may be stale)

1. **Erase drag churn** (`src/editor/sweep.rs`, `src/editor/history.rs`): every pointer move rebuilds the whole stroke list and clones every stroke even when no circle touches any ink. Inspect exact current code and make the no-op path cheap without changing undo/redo behavior or cut results: for example skip rebuilding when no circle affects a stroke, or avoid cloning untouched strokes. Verify `history.replace` equality/no-op behavior, undo/redo restoration and circle stepping remaining exact. Add tests proving no-op erase drag records no history and does not churn content, and a real cut still restores exact prior strokes on undo/redo.
2. **Canvas cache collision guard** (`src/editor/canvas.rs`): content hash key is fixed but distinct content could collide; if cheap, store a content equality guard alongside the hash (or verify equal strokes before serving a cached shape) so a collision cannot show stale geometry. Add a deterministic test that forces the guard path or tests the equality helper directly; keep cache reuse when content is identical and palette/viewport changes invalidated. Stay <=200 lines: `canvas.rs` is already over the cap (492), keep additions minimal or split helpers/tests into a new module if needed without unrelated reorder.
3. **In-progress stroke restamp** (`src/editor/canvas.rs`): optional only if bounded and clearly beneficial; current stroke re-walks points every frame though output is stable. If a simple per-stroke cached prefix/memo is risky, report why skipped instead of guessing.
4. Keep every changed/new source/test file <=200 lines where possible (existing over-cap files only minimal edits); no unrelated module reorder. Do not touch `src/sim/spawn.rs` seed behavior or golden digest (report if determinism is unchanged as expected).

## Proof and report

- Execute fail-on-old for each behavior fix: temporarily restore old path, run targeted test red and capture exact output, restore production byte-identically with sha256 before/after.
- Foreground targeted tests (`sweep`, `history`, `editor::canvas`, `spawn`, `determinism` if relevant) + `cargo fmt --check`; no full gate, no background shells.
- New report `docs/reports/2026-12-22-draw-jitter-polish-main.md` with current audit corrections, production summary, tests, fail-on-old, exact `wc -l`, changed files, full gate left coordinator. Do not edit existing reports/briefs. Update PARITY only if needed.

## Working rules

- Foreground shell only; never background shell; no sleeps/polls/loops.
- Use `rg` not `grep`, `fd` not `find`, `read` or `sd` not `sed`, no `python3`.
- Never pipe a test run through head/tail/rg/any filter; print test output raw or redirect to a file and read it.
- Do not prefix shell commands with cd into the session repository root; the shell already starts there.
- No commits, pushes, GUI/probes. Do not edit existing reports or briefs.
- DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them. Finish in one turn after tests and report; no extra verification loops.
