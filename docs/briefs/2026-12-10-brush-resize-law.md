# Brief: the brush resizes with a different law, and cannot get big enough

## The mismatch

Reference (`docs/research/assets/c3e6031.pretty.js:9471-9477`):

```js
onWheel: function (t) {
  t.preventDefault();
  this.radius = clamp(this.radius * Math.exp(0.0015 * -t.deltaY), 4, 160);
  const [e, n] = this.pos(t);
  this.moveCursor(e, n);
}
```

and the cursor is drawn `2 * radius` across (`:9707-9708`), so the ring spans 8 to 320 px.

Ours (`src/editor/pointer.rs:87-91`, `src/ui/theme.rs:140-142`):

```rust
st.brush_size = (st.brush_size + delta).clamp(MIN_BRUSH_SIZE, MAX_BRUSH_SIZE);
pub const DEFAULT_BRUSH_SIZE: f32 = 12.0;
pub const MIN_BRUSH_SIZE: f32 = 4.0;
pub const MAX_BRUSH_SIZE: f32 = 60.0;
```

Two consequences: a trackpad and a mouse behave identically here because the step is fixed, where the reference's exponential law gives fine control for small deltas and big jumps for large ones; and the ring tops out at 60 px where the reference reaches 320, so a fat brush cannot be drawn at all.

## Goal

Resize the way the reference does:

- wheel delta scales the size multiplicatively, `size * exp(0.0015 * -delta)`, so precision scrolling is fine and a wheel notch is not;
- the ring's diameter is clamped to the reference's 8 to 320 px, which means the stored size is the diameter and the bounds follow from the reference's radius clamp of 4 to 160;
- every consumer of the size keeps working across that range: the stroke width, the cursor ring, the wall brush's factor, the erase ring and the stamping spacing, and a stroke drawn at the maximum produces what the spawner makes from it.

## Proof

- A test that a delta of +100 multiplies by `exp(-0.15)` within a tolerance, and that two deltas of +50 do not equal one of +100 in the same way an addition would.
- A test that repeated large deltas stop exactly at the maximum and at the minimum, and that those bounds are 320 and 8 as ring diameters.
- A capture at the maximum size showing the ring at 320 px across, and one at the minimum, with the measured diameters.
- A test that a stroke at the maximum spawns the same count the preview shows.

## Files

`src/editor/pointer.rs`, `src/ui/theme.rs`, `src/editor/cursor.rs`, and the tests for those. Nothing in `src/ui/palette.rs`, `src/ui/layout.rs`, `src/ui/topbar.rs` or `src/editor/mod.rs`, which the palette lane currently holds, and nothing in `src/sim/`.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI: `--snap` only. Keep the tree compiling, wire any new test module last, and never sleep or poll for a build.