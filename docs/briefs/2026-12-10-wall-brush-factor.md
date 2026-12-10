# Brief: the wall brush paints at 0.75 of the ring

## The mismatch

Reference (`docs/research/assets/c3e6031.pretty.js`):

```js
const bt = 0.75;                                    // :9427
this.sim.paintWall(n, o, n, o, this.radius * bt);   // :9539
```

and the cursor shrinks to match while the wall tool is active (`:9704-9705`: `radius * ("wall" !== kind || eraser ? 1 : bt)`), so the ring shows the stroke that will be painted.

Ours passes the brush size straight through (`src/editor/pointer.rs:26`: `width: st.brush_size`) for every brush, wall included, and the ring is not scaled for the wall tool either. So a wall stroke here is a third wider than the reference's at the same ring size, and the ring promises a width the wall does not get.

That matters because a wall's width sets how much ground it covers and how many props it stamps: the same player motion builds a bigger wall than the reference would.

## Goal

- A wall stroke's width is the brush size scaled by 0.75, and the ring shrinks to the same 0.75 while the wall tool is selected, so the ring always shows what will be painted.
- The eraser keeps the full size, as the reference's condition does.
- Every other brush keeps the full size.
- The count the editor previews for a wall stroke follows the new width, since spacing and area come from it.

## Proof

- A test that a wall stroke's stored width is 0.75 of the brush size, and that a soldier stroke at the same size keeps the full width.
- A test that the ring's diameter is 0.75 of the brush size with the wall tool and the full size with any other tool and with the eraser.
- A capture with the wall tool showing the smaller ring, and the counts pill agreeing with the narrower stroke.

## Files

`src/editor/pointer.rs`, `src/editor/cursor.rs`, `src/ui/theme.rs` if the factor needs a named constant, and the tests for those. Nothing in `src/ui/palette.rs`, `src/ui/layout.rs`, `src/ui/topbar.rs` or `src/editor/mod.rs`, which the palette lane holds, and nothing in `src/sim/`.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI: `--snap` only. Keep the tree compiling, wire any new test module last, never sleep or poll for a build.