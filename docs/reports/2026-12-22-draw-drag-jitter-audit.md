# Draw/drag jitter audit

Base `273a562`, branch `fix/perfection-pass`. Static audit only; no code changed.

## Summary

The "every character moves around" symptom is real and reproducible in source: the editor preview re-derives **all** stamp positions for the in-progress stroke on every pointer move, and the seed feeding the per-stamp jitter is hashed from the **entire** point list. Appending one point changes the seed and the area/budget, so every previously placed preview unit shifts. The bundle (`c3e6031.pretty.js:8803-8858`) does the opposite: `J.paint` is stateful (`started`, `carry`, `strokeFacing`) and places stamps incrementally as the mouse moves, so already-placed units stay where they landed.

Secondary contributors: erase-drag rewrites the whole stroke list (and clones it for undo) on every move; the committed-canvas cache is keyed on `strokes.as_ptr()`, so any allocation change invalidates it; and the in-progress stroke is never cached, so its full stamp walk runs every frame.

## Ranked root causes

### 1. In-progress stroke re-stamps from scratch every move (primary)

- `src/editor/pointer.rs:39-41` — `Phase::Move` pushes `Vec2 { x: d.x, y: d.y }` onto `current_stroke.points`.
- `src/editor/mod.rs:229` — `canvas::canvas_shape(&s.drawing.strokes, s.current_stroke.as_ref(), w, h)`.
- `src/editor/canvas.rs:52-54` — `current` stroke is drawn via `draw_stroke` on top of the committed cache, every frame.
- `src/editor/canvas.rs:255` (unit brushes) / `:169` (terrain) — calls `spawn::stamp_points` / `spacing_stamp_points` on the **whole** stroke.
- `src/sim/spawn.rs:71-73` / `:218` — `stamp_points` → `stamp_walk`, seed from `stroke_seed` (lines 199-213), which mixes **every** point's bits. Area/budget (`stroke_area_clamped`, `stamp_budget`) grow with the new point, so `m` stamps per segment and the carry all change; RNG sequence shifts, moving every unit.

Bundle contrast: `J.paint` (`c3e6031.pretty.js:8803-8858`) keeps `started`, `carry`, `strokeFacing` across calls and only stamps the new segment's share (`2 * d * len`), with RNG consumed per stamp in order. Already-placed units are not recomputed.

Expected: appending a point should add stamps at the new tail and leave earlier stamps' positions unchanged (modulo the bundle's six-try placement, which is per stamp and deterministic given its anchor).

Fail-on-old test plan: in `src/sim/spawn.rs` tests, build stroke A with points `[p0..pn]` and stroke B = A + one tail point; assert `stamp_points(A, spacing, budget_A)` equals the prefix (first `len(A)`) of `stamp_points(B, spacing, budget_B)`. Today it fails because seed/area change. A writer lane fix should make this pass without altering final counts for a completed stroke.

### 2. Erase drag rewrites and clones the whole stroke list every move

- `src/editor/pointer.rs:37-38` — `erase_near` on every `Phase::Move`.
- `src/editor/sweep.rs:56-79` — `erase_drawing` cuts every stroke against every circle, then `history.replace`.
- `src/editor/history.rs:91-107` — `replace` mem-replaces the whole `Vec<Stroke>` and clones `before`/`after` even when equal (the equality check only avoids `record`, not the clones already taken).

Impact: O(strokes × circles × points) per pointer move plus allocation churn; contributes to frame drops during erase. Also repeated cuts can fragment strokes, and `last_erase` anchoring means a fast drag's circles are computed between events (correct), but the list rewrite invalidates the committed canvas cache each move (see #3).

Fix estimate: bounded; cache the cut result or make `replace` borrow/compare before cloning. Tests: `sweep_tests` plus a perf-ish check on stroke count stability.

### 3. Committed canvas cache keyed on pointer identity

- `src/editor/canvas.rs:13-22` — `COMMITTED` thread-local `Option<Cached>`.
- `src/editor/canvas.rs:28-32` — key `(strokes.as_ptr() as usize, strokes.len(), w.to_bits(), h.to_bits())`.

During a draw drag, committed strokes are unchanged, so this is fine for draw. During erase, `history.replace` swaps in a new `Vec`, changing `as_ptr`, forcing a full rebuild of all committed terrain/unit stamps every move. Also any allocation change (e.g. a push that reallocates) invalidates even when content is identical.

Fix: key on a content hash or `(len, first/last point bits, w, h)` instead of raw pointer, or keep the cache across pointer changes. Fail-on-old: test that two distinct allocations with identical strokes hit the cache (currently rebuild).

### 4. In-progress stroke never cached + O(n) per frame

- `src/editor/canvas.rs:51-55` — `committed` cached, then `current` drawn unconditionally.
- `draw_stroke` recomputes stamps from the full stroke each frame (unit path O(points), terrain path O(points)).

For long strokes this is the per-frame cost; movement symptom is #1. Fix: incremental stamping or memoize the current stroke's shape keyed on its point count/ptr. Estimate small-medium.

### 5. No coordinate transform mismatch found

Editor has no zoom/pan; canvas fills window (`w = viewport.0`). Pointer coords used directly. No camera jitter source. `on_move` (`pointer.rs:59-61`) only sets cursor. No issue.

### 6. No time/random-driven idle motion in editor

Visuals use `u_time` only in battle (ghosts, lightning, etc.), not editor canvas. Editor preview is deterministic given stroke. So "characters move" is purely #1 (recompute), not idle animation.

### 7. History depth / event storms

`on_drag` runs on every pointer move via rune's drag; no extra `request_poll` on editor screen (`run.rs:42-44` returns false), so frames are event-driven. No timer storm. History pushes only on `Up`. Erase is the only per-move history work (see #2).

## Reproduction / probe plan for a writer lane

1. Headless: `Runtime<AppState>` editor, `pointer_down(500,360)`, then 10 `pointer_move` steps east, `frame(DT)` each; capture `canvas::stroke_sprites(&rt.state.current_stroke.clone())` and the first stamp position each step. Expect first stamp position to change between steps today; should be stable.
2. Unit-level: `spawn::stamp_points` prefix-stability test above.
3. Erase perf: 200-stroke drawing, drag erase across; measure frame time; should drop after #2/#3.

## Bounded fix estimate

- #1 incremental/stable preview placement: medium (touch `spawn.rs` walk or editor-side incremental stamp cache). Highest user-visible impact.
- #2 erase replace cost: small.
- #3 cache key: small.
- #4 memoize current stroke: small.

Fail-on-old tests should be added against `273a562` before any fix, asserting prefix stability and erase-frame cost.

## Files touched by this audit

None (report only).

## Fix review

Uncommitted fix reviewed: `src/sim/spawn.rs` (seed first-point only), `src/editor/canvas.rs` (content-hash cache key), `src/sim/spawn_prefix_tests.rs`, `src/sim/determinism_tests.rs` (golden re-recorded), `docs/reports/2026-12-22-draw-drag-jitter-fix.md`.

1. Prefix stability: algorithmically sound for curved/bent strokes and varying width/brush/spacing. The walk consumes RNG in segment order; a prefix shares identical segments, carry, deferred headings, and fallback, so earlier stamps keep positions provided the budget cap is not hit mid-prefix (extended budget >= prefix budget, so it is not). `spawn_prefix_tests.rs` only covers straight horizontal, width 20, brush 0, def spacing; does not exercise bends, widths, brushes, or spacings. Recommend expanding.
2. End-to-end during drag: yes for unit brushes. `pointer.rs:39-41` appends; `mod.rs:229` → `canvas_shape` with `current`; `canvas.rs:52-54` → `draw_stroke` → `spawn::stamp_points` (`canvas.rs:255`); seed now first-point-only, so appending no longer shifts earlier stamps. Terrain path (`spacing_stamp_points`, `canvas.rs:169`) was already tail-stable. Remaining cost: in-progress stroke still re-stamped every frame (#4).
3. Seed change acceptability: prefix-stable but weaker than bundle. First-point-only seed makes all strokes sharing first point/width/brush/spacing share an identical jitter stream → repeated patterns across strokes, unlike bundle's global live RNG (`J.paint`). Also golden drift re-recorded. Better alternative: incremental stamp cache on the in-progress stroke (store placed positions as drag extends) or per-segment seeded RNG keyed on segment anchor/index, preserving prefix stability while varying across strokes. If keeping seed approach, mix in a stable per-stroke discriminator not derived from points (e.g. a counter or start coordinate) — but start coordinate is the first point already.
4. Secondary issues: #3 cache key fixed (content hash). #2 erase history clone still open (`sweep.rs:77` → `history.replace` clones whole list each move). #4 in-progress stroke still restamped each frame (`canvas.rs:52-55`), stable now but O(n) cost remains. Both worth fixing for perf.
5. Risks/bugs in diff: `strokes_content_hash` (`canvas.rs:14-31`) can collide for distinct content → stale cache render; low probability but no guard. `spawn_prefix_tests.rs` narrow coverage. Golden re-recorded only determinism test; other golden/hash tests may drift if seed change affected them (not checked here). `peel_pool.rs:80` paren warning still present (unrelated). No code modified by this review.