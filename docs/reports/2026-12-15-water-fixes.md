# Water fixes, 2026-12-15

Brief: `docs/briefs/2026-12-15-water-fixes.md`. Audit: `docs/reports/2026-12-15-water-shading-audit.md`. Scope: the two fixable items in PARITY row 56. No commits, no pushes. Paths are repo-relative.

## What was removed

The invented 6 px/s shore drift and its helper are gone from `src/battle/terrain_water.rs`:

- Deleted `const WOBBLE_DRIFT: f32 = 6.0` and `wobble_at(x, y, time)`, which slid x by `time * 6.0` before evaluating the wobble. Nothing else read either, so no dead constant was left behind.
- `shore` now insets each resampled point by `1.0 + wobble(src[0], src[1])`, the bundle's static three-sine term at `c3:22220`. `shore` no longer takes `time`; `waves` and the taint swirl still do, so the surface keeps its time motion.
- The wobble's colours, inset law and 1 px stroke are unchanged. No `src/ui`, `src/editor`, `src/app_view.rs` or ice file was touched.

## Where the rim moved in the order

The whole water paint order lives in `src/battle/terrain_water.rs::draw_union`. Nothing in `terrain_water_taint.rs`, `field.rs` or `frame.rs` decides rim-versus-ripple stacking, so those files were not edited.

- Before: depth ramp, taint, then per rim loop `shore` followed by `waves`, then ripple bands, then the half-depth drop line.
- After: depth ramp, taint, then `waves` per loop, then ripple bands, then `shore` per loop, then the drop line.

The rim is painted after the ripple pass, so a ripple is clipped beneath it. The drop line stays last, as in the bundle. The rim's `RIM` colour `(0.16, 0.42, 0.55)` at alpha 0.8, its 1 px width, the wave lines and the drop line are byte-for-byte the same draws, only reordered. `terrain_water_surface_tests.rs` grew from 120 to 184 lines and `terrain_water.rs` is 217 lines; both stay under the 200-line cap (the production file was already 217 before this change and was not grown).

## Tests

Both new tests are in the one owned test module, `src/battle/terrain_water_surface_tests.rs`, and both drive production drawing.

- `the_shore_shape_is_time_invariant`: renders the radial pond through `crate::battle::field::shape` at `time` 0.0 and 2.5, extracts the `RIM` stroke and asserts its points are exactly equal. The old `time * 6.0` slide changed those points and failed this; the static wobble passes.
- `the_rim_is_painted_after_the_ripple_bands`: builds a `WaterUnion` whose cells carry a live `RippleView` (linear height ramp over the fixture's lattice), calls `draw_union` directly, then finds the last ripple crest fill and the first rim stroke in `sh.ops` and asserts the ripple index precedes the rim index. The old order put the rim first and failed this; the new order passes.

All five tests in the module pass: `the_rim_is_painted_after_the_ripple_bands`, `the_shore_rim_wobbles`, `the_half_depth_line_sits_where_the_depth_channel_is_half`, `the_shore_shape_is_time_invariant` and `the_surface_moves_between_two_times`. The last one still passes because the wave bands remain time-driven; only the shore is now static.

## Capture verdict

- Before: `docs/research/captures/2026-12-15/sweep/1x/terrain-field.png`, the native 1280x720 frame the audit read (`2026-12-15-scene-sweep.md:5-15`).
- After: `docs/research/captures/2026-12-15/water-fixes/terrain-field-after-native.png` (2560x1440) from `RUNE_OPEN_INACTIVE=1 cargo run --quiet -- --snap <path> --settle --snap-state=terrain-field`, downscaled with `sips -z 720 1280` into `docs/research/captures/2026-12-15/water-fixes/1x/terrain-field-after.png` and verified at exactly 1280x720 before judging. The binary mtime (12:51:41) is newer than both edited sources (12:49:38 and 12:50:04). Frontmost app was Xcode before and after the run, so the capture did not take focus.
- At 1x the two frames look the same: the water strip sits at y about 187 to 213 with the same 1 px rim at its top and bottom, the interior is the same flat fill, and the PAUSED badge is present. No visual regression from the reorder.
- Neither fix is visible in this still. The drift is motion, and a paused frame cannot show a shore moving sideways over time. The terrain-field scene carries no ripple, so there is no crest for the rim to be painted over. The two tests carry both proofs, as the brief allows.

## Updated row

Both PARITY row 56 entries now use the audit's proposed text from `docs/reports/2026-12-15-water-shading-audit.md` section 6, with the wobble clause dropped. The rim-order clause was dropped too, because that fix has landed and leaving it would state the opposite of the current code. The shader-limit list and all its numbers are kept.

- Main table, line 79: `| 56 | Water shading and ripples | differs | ... | fill colours, 8 px wet/deep grid, alpha 0.92, taint law (...), ripple field (...), every emitter and the rim composited after the ripples all match; shader-only 2D fields are banded: ... |`
- Section 3 bucket, line 163: `| 56 | differs | accepted by the rule | per-pixel shader lighting cannot be a Shape fill; ... The fill grid, taint law, ripple field, every emitter and the rim composited after the ripples already match; only the shader-only banding remains |`
- Line 207 no longer lists water wobble drift as a live deliberate improvement; it records that the drift was removed on 2026-12-15 to match `c3:22220`, alongside the Slime pulse entry.

## Gate

`cargo fmt` then `cargo fmt --check`: both clean (`FMT_OK`). One `scripts/gate.sh` run, unpiped, redirected to `/tmp/bd-water-gate.log`: `GATE_EXIT=0`.

Every `test result:` line in that log:

```
test result: ok. 1392 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 74.16s
test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 73.99s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

`cargo clippy` and `cargo build --release` also passed as part of the same gate. No commits, no pushes.
