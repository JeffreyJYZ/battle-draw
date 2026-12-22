# Draw/drag jitter fix

Base `273a562`, branch `fix/perfection-pass`. Static audit in `docs/reports/2026-12-22-draw-drag-jitter-audit.md`.

## Production summary

- `src/sim/spawn.rs`: the stamp walk now takes one RNG stream per segment, seeded by `segment_seed` = `stroke_seed` (width, spacing, brush, first point) mixed with both segment endpoints. `stroke_seed` mixes only the first point, so appending a tail point leaves every earlier segment's seed and draws unchanged (prefix-stable). Because the seed names the endpoints, two strokes that share a start but part ways stop sharing a stream at the first segment where they differ. Battle spawn positions change (golden re-recorded, see below).
- `src/editor/canvas.rs`: committed-canvas cache key changed from `(strokes.as_ptr(), len, w, h)` to `(strokes_content_hash, w, h, canvas_colour_hash)`, so identical content reuses the cache across allocation changes (erase/push) and a palette switch invalidates it.
- `src/sim/spawn_prefix_tests.rs`: prefix stability for straight, curved, and width/brush/spacing variants, plus a same-start divergence case.

## Remaining divergence (correlated streams)

The bundle draws from one live sim RNG consumed in order across every stroke (`c3:8803-8858`, `l.rng.next()` at `:8824`), which a saved drawing cannot replay. The port replaces that with per-segment deterministic streams. Prefix stability and stroke distinction are in tension without a stroke id (`Stroke` has only points/width/brush), so stamps over a shared prefix are intentionally identical, and streams only decorrelate after the first differing segment. This is an approximation, not the bundle's exact sequence.

## Bundle lines

`docs/research/assets/c3e6031.pretty.js:8803-8858` `J.paint`: stateful `started`, `carry`, `strokeFacing`; stamps only the new segment's share (`2 * d * len`), carry floored per call; RNG consumed per stamp in order. Verified with `read` line ranges.

## Tests

- `cargo test --lib prefix_tests`: 4 passed (straight append, curved append, width/brush/spacing append, same-start divergence).
- `cargo test --lib sickly_overlay`: 2 passed.
- `cargo test --lib editor::canvas`: 11 passed, 1 ignored.
- `cargo test --lib determinism_tests`: 1 passed (golden re-recorded to `0x6a281a12bed92825`).
- `cargo fmt --check`: clean (whole tree).

## Fail-on-old evidence

Temporarily restored old seed (all points mixed) in `stroke_seed`; sha256 before restore was `f29bb8e402b75693b4ea6984b44ed4ae905ffc0f7f2579342f4f1d8325b072be`. Test `sim::spawn::prefix_tests::appending_a_tail_point_keeps_earlier_preview_stamps` failed at stamp 0 x moved. Restored production bytes; sha256 after `f29bb8e402b75693b4ea6984b44ed4ae905ffc0f7f2579342f4f1d8325b072be` (byte-identical).

## Determinism

Golden is now `0x6a281a12bed92825` (previous recorded `0x1f0ee02892c57583`, which already carried the formation lane). One digest cannot be attributed to a single feature: it combines the Roman formation relayout/force and this per-segment stream split, so `determinism_tests.rs`'s comment says that and the per-feature tests are the focused guard. Re-recorded; no assertion relaxed. 40 units, 1200 ticks, done=false, winner=None.

## Exact wc -l

- src/sim/spawn.rs: 395
- src/editor/canvas.rs: 483
- src/sim/spawn_prefix_tests.rs: 113
- src/sim/determinism_tests.rs: 176

## Changed files

- src/sim/spawn.rs
- src/editor/canvas.rs
- src/sim/spawn_prefix_tests.rs (new)
- src/sim/determinism_tests.rs
- docs/reports/2026-12-22-draw-drag-jitter-fix.md (new)

## Full gate

Left to coordinator. No commits/pushes performed.