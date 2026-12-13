# 2026-12-13 — the stats block now reports the frame it is drawn in

## Which frame the number comes from

`scene_stats` in `src/demo.rs` now opens the stats block before pre-rendering, renders at the
snap capture's backing scale (`SNAP_CAPTURE_SCALE = 2.0`, the 2560x1440 PNG for the 1280x720
canvas) and viewport, and iterates to a fixed point: render a frame, record its instance
count, render again, until a frame prints exactly the instances it drew. Each round is a fresh
runtime, because re-framing one runtime does not re-run its view for a `Cell` change, so its
cached instances would fake an early convergence (measured: the second round on one runtime
reused the first round's 76909 instead of drawing 76913).

The old code recorded one scale-1 frame taken with the block still closed, then opened the
block. That figure missed the block's own glyphs and counted a different tessellation: shape
subdivision follows device pixels, so the capture-scale frame draws more instances than the
scale-1 pre-render of the same state.

The number is therefore taken from the converged pre-render frame, which is the frame the
snap capture draws from the returned state at the same scale and viewport. The block's other
lines, text and position are unchanged. The live app path (`on_frame_drawn` in `src/main.rs`)
is untouched: it records after each drawn frame, as before.

## The test that fails on the old behaviour

`demo::demo_stats_tests::the_stats_draw_line_reports_the_frame_the_capture_draws`
(`src/demo_stats_tests.rs`).

It builds the differ case explicitly: the same battle with the block closed at capture scale
draws 76802 instances, so the visible frame (76913) differs from the closed-block frame by
construction and equality cannot be a coincidence. It then runs `scene_stats`, renders the
returned state on a fresh runtime at capture scale, reads the printed `draw` figure out of
the `stats-line-2` element that frame laid out, and asserts it equals that frame's instance
count and differs from the closed-block count.

Verified against the old behaviour by temporarily restoring the old `scene_stats` body
(scale-1 pre-render, block closed, toggle after): the test failed with `draw line prints
57710, the capture frame drew 76913 instances (closed-block frame drew 76802)`. The fix was
then restored and the test passes. Only this one test was run; no gate was run, per the brief,
because a read-only look pass was capturing from the same tree.

## Capture

Rebuilt first (`cargo build` finished 19:41:51 SGT, newer than `src/demo.rs` at 19:41:44 SGT),
then captured with the binary already built:

```
RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap docs/research/captures/2026-12-13/stats-fixed.png --settle --snap-state=stats
```

Frontmost app was `Brave Browser` before and after; nothing took focus.

| Printed in the capture | Snap run's own instance count |
|---|---|
| `bullets 0  draw 76913` | `76913 instances` |

Capture: `docs/research/captures/2026-12-13/stats-fixed.png`. For contrast, the same capture
before the fix printed `draw 57710` beside a log line of `76913 instances`.

## Files changed

- `src/demo.rs`: `scene_stats` rewrite plus `SNAP_CAPTURE_SCALE`, and the test module
  registration. Nothing under `src/ui/**` or the battle modules.
- `src/demo_stats_tests.rs`: new test module.
- No commits, no pushes. Gate left to the coordinator.
