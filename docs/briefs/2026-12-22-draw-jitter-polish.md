# Finish draw/drag jitter fix coverage and erase performance

Follow up on `docs/reports/2026-12-22-draw-drag-jitter-audit.md` `## Fix review` for the uncommitted jitter fix on the current branch/tree (do not revert/touch unrelated files). The main symptom is fixed for unit strokes; finish correctness coverage and the open secondary issues from the review.

## Required work

- Expand `src/sim/spawn_prefix_tests.rs` (keep <=200; split if needed) to cover bent/curved strokes (multi-point directions), different stroke widths, brushes, and spacing values: appending tail points must keep all earlier preview stamp positions/headings bit-identical and never shrink count; completed-stroke layouts deterministic. Add an editor end-to-end drag test (headless Runtime/pointer helpers or `canvas_shape`/`stamp_points` path) proving repeated pointer moves with appended points do not move already-placed preview sprites; use existing test helpers, no GUI.
- Fix open secondary #2 from review: `src/editor/sweep.rs`/`history.rs` erase drag clones whole Vec before equality check/per move; inspect exact API and avoid unnecessary clone/replace work without changing undo/redo behavior; add tests proving equal erase no-ops don't churn/record and undo restores exact prior stroke list. Fix #4 only if bounded and clearly beneficial: avoid full O(n) restamp of in-progress stroke every frame via cached prefix/stamp state, preserving prefix-stability; if large/risky, report why skipped.
- Check the content-hash cache collision risk noted in review: if cheap, store a byte-/stroke-equality guard alongside hash so a collision cannot show stale canvas; add test with two distinct same-length strokes if feasible. Keep cache behavior exact otherwise.
- Verify bundle `J.paint` incremental semantics with `read` line ranges if needed; no sim/golden behavior beyond existing seed fix. Keep changed/new files <=200 lines; avoid unrelated mod reorder; do not touch animation/formation/Cavalry/Runa/Cargo/vendor, existing reports/briefs, HUD report, crops.
- Execute fail-on-old for new tests/behavior where applicable (temporarily restore old behavior, targeted red, restore byte-identically sha256 before/after; report). Run foreground targeted tests (`spawn`, `editor`, `sweep`, `history`, `canvas`, `determinism` if relevant) + `cargo fmt --check`; no full gate/background/commits/pushes.
- Update `docs/reports/2026-12-22-draw-drag-jitter-fix.md` append final section with new work, exact tests, fail-on-old, exact `wc -l`, changed files. PARITY wording only if needed (counts 124 rows, 81/36/1/6, buckets 23/10/4 = 37).

DO NOT WASTE TURNS: batch independent calls, chain dependent steps, never yield between them.
