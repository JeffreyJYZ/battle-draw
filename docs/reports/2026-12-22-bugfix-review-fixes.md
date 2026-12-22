# Bug-fix review fixes

Branch `fix/perfection-pass`, base `273a562`, applied on the uncommitted tree. Addresses findings 4-6 and 8 (coverage) of `docs/reports/2026-12-22-bugfix-diff-review.md`, plus finding 9 where still true. No commits or pushes; full gate left to the coordinator.

## Bundle lines

- Stroke painting `J.paint`: `docs/research/assets/c3e6031.pretty.js:8803-8858`. One live sim RNG, `l.rng.next()` at `:8824`, consumed in stamp order across strokes.
- Plague mask, DRAW_UNITS bean branch: `:22213` (the long shader line; read via `read` line range and quoted in `2026-12-22-visual-overlays-fix.md`). `skin = 1 - smoothstep(0.14, 0.24, length(c - v_color.rgb))`, `acc.rgb = mix(acc.rgb, mix(v_color.rgb * 0.35, vec3(0.3, 0.12, 0.28), 0.55) * acc.a, a)`.

## Fixes

### 4. Correlated stroke RNG streams (`src/sim/spawn.rs`)

The walk now creates one stream per segment: `segment_seed` is `stroke_seed` (width, spacing, brush, first point) mixed with both endpoints of the segment. `stroke_seed` still mixes only the first point, so appending a tail point cannot move an earlier segment's seed or draws (prefix-stable). Because the endpoints are in the seed, two strokes that share a start stop sharing a stream at the first segment where their paths differ; a duplicated point does not perturb the following segment.

Remaining divergence, stated honestly: the bundle uses one global RNG across strokes, which a saved drawing cannot replay. Without a stroke id (`Stroke` is only points/width/brush), stamps over an identical prefix are intentionally identical, and streams only decorrelate after the first differing segment. That tension is inherent, not a bug left unfixed.

### 5. Plague overlay mask/compositing (`src/visuals/sickly.rs`, new `src/visuals/sickly_mask.rs`)

The buboes are no longer opaque circles appended over the whole unit. Each spot is clipped to the body fill's own outline (largest fill op; even-odd containment plus a distance-to-contour shrink so the disc cannot cross the rim), and the buboe fills are spliced into `shape.ops` directly after the body fill, so eyes, pupils, kit and ink rims painted later still cover them. This mirrors the shader's ordering and its skin mask structurally.

Approximation, recorded: a vector shape has no per-pixel colour, so the mask's colour test is replaced by geometry plus paint order. The analytic edge ramp is left to fill antialiasing, and a buboe on body texels shaded away from `v_color` still draws where the shader would fade it. Interior spots stay opaque, matching `a = 1` where the shader has `skin = 1` and a solid spot.

### 6. Canvas cache key (`src/editor/canvas.rs`)

The key is now `(strokes_content_hash, w, h, canvas_colour_hash)`, and the stale "slice identity and length" doc comment is corrected to content, viewport and the palette's canvas colour. `theme::palette()` still always returns `LIGHT`, so this is latent today but the contract is complete.

## Tests

- `cargo test --lib prefix_tests`: 4 passed. Straight append, curved append, width/brush/spacing append, same-start divergence.
- `cargo test --lib sickly_overlay`: 3 passed. Adds proof of pure insertion right after the body, every buboe point inside the body outline, a later eye/kit fill after the buboes, and that a larger earlier fill elsewhere does not become the mask body.
- `cargo test --lib editor::canvas`: 11 passed, 1 ignored. Adds palette invalidation and identical-content reuse.
- `cargo test --lib determinism_tests`: 1 passed with the re-recorded golden.
- `cargo fmt --check`: clean (whole tree).

## Fail-on-old evidence

- Seed: restored the all-points seed in `stroke_seed`. `appending_a_tail_point_keeps_earlier_preview_stamps`, `a_curved_stroke_keeps_its_prefix`, `width_brush_and_spacing_keep_prefix_stability` all failed `assertion left == right failed: stamp 0 x moved`. `two_strokes_sharing_a_start_diverge` passed, consistent with the divergence note above. `src/sim/spawn.rs` sha256 before and after the restore: `84d91df7abedeeba16c2931d04fadb0f4db684975b205055409c20710422ebf8` (byte-identical).
- Mask: restored the pre-fix overlay. `plague_buboes_are_masked_to_the_body_and_painted_under_later_layers` failed `plague inserted nothing among the original ops`. `src/visuals/sickly.rs` sha256 before and after: `3018cd955f38e1e45b6241469541a840f9faa61182f02f146a0991c81e5ce3c3` (byte-identical).
- Cache key: made `canvas_key` ignore the palette. `palette_change_invalidates_the_canvas_cache` failed `assertion left != right failed: a palette switch must not reuse the old shape`, both sides `(9680452523866571882, 1137180672, 1133903872, 0)`. `src/editor/canvas.rs` sha256 before and after: `db2bd325b0541892b4bd0a30ff1b6ae3b87b361513ddd70e96a41d791fe4e15f` (byte-identical).

## Golden result

`0x6a281a12bed92825`, 40 units, 1200 ticks, `done=false`, `winner=None`. It moved from `0x1f0ee02892c57583` and is attributed in `determinism_tests.rs` to the combined uncommitted features (formation relayout/force plus the per-segment spawn seed), with the per-feature tests as the focused guard.

## Finding 9 / docs

- `2026-12-22-draw-drag-jitter-fix.md`: correlated-stream divergence disclosed, tests and line counts corrected, golden updated.
- `2026-12-22-visual-overlays-fix.md`: mask/compositing approximation recorded, implementation split, tests and counts updated.
- `2026-12-22-roman-formation-fix.md`: already has no stray `EOF` token and already states `formation.rs` 199 lines, matching the current file. Its `unit.rs`/`world.rs` counts cannot be pinned while another lane is editing those files, so it was left untouched rather than re-staled.
- `PARITY.md`: already carries 124 rows, 81 match / 36 differs / 1 missing / 6 invented and buckets 23/10/4 = 37, and `formation.rs (199 lines)`; no edit needed.

## Exact wc -l

- src/sim/spawn.rs: 395
- src/sim/spawn_prefix_tests.rs: 113
- src/visuals/sickly.rs: 118
- src/visuals/sickly_mask.rs: 112 (new)
- src/visuals/tests/sickly_overlay.rs: 173
- src/editor/canvas.rs: 483
- src/sim/determinism_tests.rs: 176
- docs/reports/2026-12-22-draw-drag-jitter-fix.md: 51
- docs/reports/2026-12-22-visual-overlays-fix.md: 51
- docs/reports/2026-12-22-bugfix-review-fixes.md: 79 (this file)

`spawn.rs` (395) and `canvas.rs` (483) were already past 200 before this change and are named deliverables of the brief; the new `sickly.rs` was split into `sickly_mask.rs` to stay under the cap.

## Changed files

- src/sim/spawn.rs
- src/sim/spawn_prefix_tests.rs
- src/visuals/sickly.rs
- src/visuals/sickly_mask.rs (new)
- src/visuals/tests/sickly_overlay.rs
- src/editor/canvas.rs
- src/sim/determinism_tests.rs
- docs/reports/2026-12-22-draw-drag-jitter-fix.md
- docs/reports/2026-12-22-visual-overlays-fix.md
- docs/reports/2026-12-22-bugfix-review-fixes.md (new)
