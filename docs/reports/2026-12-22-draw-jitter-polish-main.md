# Draw/drag jitter follow-up: erase churn and cache collision guard

Branch `fix/jitter-polish`, one tree, no worktree. Brief `docs/briefs/2026-12-22-draw-jitter-polish-main.md`,
sources `docs/reports/2026-12-22-draw-drag-jitter-audit.md` (`## Fix review`) and
`docs/reports/2026-12-22-draw-drag-jitter-fix.md`.

## Corrections to the earlier reports (verified against the current tree)

- The fix report records `src/editor/canvas.rs` at 483 lines and `src/sim/spawn.rs` at 395. Before this
  lane the tree had canvas at 492 and spawn at 430, so those counts are stale by 9 and 35 lines, from the
  later animation slices and the Rune upgrade. After this lane canvas is 507.
- The audit's `#3 cache key` entry ("fixed, content hash") is correct, and its caveat is real: a 64-bit
  hash could collide and serve stale geometry with no guard. That gap is now closed.
- The audit's `#2 erase history clone still open` was accurate: `sweep::erase_drawing` rebuilt and cloned
  the whole stroke list on every pointer move, and `history.replace` compared only after that rebuild.
- The audit's `#4 in-progress stroke restamped each frame` is still true and is deliberately left open,
  see the skip note below.

## Production summary

### 1. Erase drag churn (`src/editor/erase.rs`, `src/editor/sweep.rs`, `src/editor/history.rs`, `src/types.rs`)

- `erase::hits(stroke, x, y, reach)` is a conservative circle-to-polyline test: point distance for a dot,
  segment distance for a line. `cut` resamples at most a quarter of `reach` apart, so a segment farther
  than `reach` from the circle centre cannot hold a sample inside it.
- `sweep::erase_drawing` computes the circles first (still returned for unit erasing), then returns early
  when no circle reaches any stroke. That drag neither resamples the ink nor records an undo step.
- When some circle does reach ink, only reached strokes are cut. Unreached strokes are carried over with
  their exact points, so the field keeps its bytes.
- `Stroke` now derives `PartialEq`, and `History::replace` uses `before == d.strokes` for its no-op check
  (same semantics as the old field-by-field comparison, one expression). Undo/redo behaviour is
  unchanged: a recorded replace still holds the exact prior list for undo and the cut list for redo.
- Circle stepping and the `last_erase` anchor are untouched.

### 2. Canvas cache collision guard (`src/editor/canvas.rs`, `src/editor/canvas_cache_tests.rs`)

- `Cached` now stores the strokes its shape was built from, and `Cached::serves(key, strokes)` requires
  both the key match and slice equality. A hash collision therefore rebuilds instead of serving stale
  geometry.
- Reuse when content is identical and invalidation on palette or viewport change are unchanged.
- The guard and its tests live in the small `canvas_cache_tests.rs` module, following the existing
  `terrain_stamp_radius_tests.rs` pattern, so `canvas.rs` only grew by the struct field, the helper, the
  hit check and the store.

### 3. In-progress stroke restamp: skipped, with reason

The app is event-driven (audit `#7`), and the in-progress stroke changes on nearly every event. A memo
keyed on content, index, viewport and palette would clone the cached shape each frame (about the cost it
saves) and would serve a stale preview if any key field were missed. Not clearly beneficial, so it is
reported rather than guessed at, per the brief.

## Tests (foreground, targeted, raw output)

- `cargo test --lib editor::sweep`: 11 passed.
- `cargo test --lib editor::history`: 9 passed.
- `cargo test --lib editor::canvas`: 13 passed, 1 ignored (`canvas_bench`).
- `cargo test --lib editor::erase`: 7 passed.
- `cargo test --lib determinism_tests`: 1 passed, golden unchanged (no spawn seed edit).
- `cargo test --lib prefix_tests`: 6 passed.
- `cargo fmt --check`: clean.

## Fail-on-old evidence (sequential, byte-identical restore)

### Erase no-op skip

Reverted the block in `sweep.rs` to the old wholesale rebuild, keeping a copy of the production file.

- sha256 before: `50f38a25dbba43cc5c66d106530311383ca0ac044dff7e5c3dc268f6e9d7bad0`
- `cargo test --lib editor::sweep`: 2 failed, 9 passed.
  - `a_sweep_that_misses_the_ink_records_nothing_and_keeps_the_bytes`: history steps left 2, right 1.
  - `only_the_strokes_a_circle_reaches_are_rewritten`: the far stroke came back resampled (68 points) instead
    of its 2 original points.
- Restored from the saved copy, sha256 after:
  `50f38a25dbba43cc5c66d106530311383ca0ac044dff7e5c3dc268f6e9d7bad0` (byte-identical).

### Canvas collision guard

Changed `cached.serves(key, strokes)` back to `cached.key == key`.

- sha256 before: `78ab74a0957430b0f796e8d18b56ec88bd0a649eeebe3d002e340f52d5ca7f7a`
- `cargo test --lib editor::canvas`: 1 failed, 12 passed, 1 ignored.
  - `a_forced_collision_rebuilds_the_canvas`: the stale stroke `[0,0]..[100,0]` was still served for the real
    content `[0,0]..[200,0]`.
- Restored, sha256 after: `78ab74a0957430b0f796e8d18b56ec88bd0a649eeebe3d002e340f52d5ca7f7a` (byte-identical).

## Determinism

`src/sim/spawn.rs` is untouched and the golden trajectory test passes unchanged, so determinism is
unchanged as expected.

## Exact wc -l

- src/types.rs: 145
- src/editor/history.rs: 139
- src/editor/erase.rs: 199
- src/editor/sweep.rs: 93
- src/editor/sweep_tests.rs: 179
- src/editor/canvas.rs: 507 (already over the 200 cap, minimal additions only)
- src/editor/canvas_cache_tests.rs: 54 (new)

## Changed files

- src/types.rs
- src/editor/history.rs
- src/editor/erase.rs
- src/editor/sweep.rs
- src/editor/sweep_tests.rs
- src/editor/canvas.rs
- src/editor/canvas_cache_tests.rs (new)
- docs/reports/2026-12-22-draw-jitter-polish-main.md (this report, new)

No PARITY update: the erase skip leaves the field identical when a circle cannot reach ink, and the
canvas guard is cache-internal, so no reference-visible behaviour changed.

## Tree notes

At the start of this lane `docs/reports/2026-12-14-hud-pass.md` was already modified and `crops/` already
untracked; neither was touched. During the lane `docs/briefs/2026-12-22-clippy-warnings-cleanup.md` appeared
untracked, from another session, and was not touched.

## Full gate

Left to the coordinator. No commits or pushes were made.
