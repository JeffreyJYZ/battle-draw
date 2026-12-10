# Brief: the brush ring has no fill

## The mismatch

The reference's cursor ring is a lens, not a wire:

```
#brush{background:color-mix(in srgb,var(--brush-color,#000) 7%,transparent);
       border:1.5px solid var(--brush-color,#000); border-radius:50%;
       left:0; opacity:0; pointer-events:none; position:fixed; top:0; transition:opacity .12s}
#brush.visible{opacity:.8}
#brush.erasing{background:rgba(208,74,58,.06); border-color:#d04a3a; border-style:dashed}
```

(`docs/research/assets/1ba73cf.js`.)

Ours (`src/editor/cursor.rs:67-92`) draws the 1.5 px border and the red dashed eraser, and `RING_WIDTH` already matches at 1.5, but there is no fill at all: no 7% tint of the brush colour, and no 6% red when erasing. The ring therefore reads as a wire circle on white where the reference reads as a disc that takes the brush's own colour.

## Goal

Fill the ring as the reference does: the brush's colour at 7% while drawing, `#d04a3a` at 6% while erasing, with the existing 1.5 px border and the dashed eraser ring unchanged, and the ring's overall opacity at the reference's 0.8 when visible.

## Proof

- A headless test on the shape: while drawing, the ring has a fill whose alpha is 7% of full; while erasing, a fill at 6% in the eraser red; the border colour and width unchanged in both, and the erase dash pattern still present.
- Two captures at 1280x720, one drawing and one erasing, with the ring's measured diameter and the pixel colour inside the ring compared against the canvas colour, so the fill is shown rather than asserted.

## Files

`src/editor/cursor.rs` and its tests. Nothing else.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI: `--snap` only. Keep the tree compiling; wire any new test last.