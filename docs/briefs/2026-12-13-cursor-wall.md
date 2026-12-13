# 2026-12-13 — `cursor-wall` shows no selected chip because its scene selects one

## Why

Two observations from `docs/reports/2026-12-13-editor-pass.md` item 5, both still unexplained:

- in `--snap-state=cursor-wall` **no chip shows as selected**, while the Army tab is up;
- its ring is smaller than `cursor-max`'s, which the pass could not account for.

One read of the scene explains both, and it needs proving rather than assuming:

```rust
pub fn scene_cursor_wall(s: &mut AppState) {
    s.editor.brush_size = crate::ui::theme::MAX_BRUSH_SIZE;
    s.editor.selected_brush = 22;          // the Wall, a Terrain brush
    s.editor.cursor = BrushCursor::at(true, 640.0, 360.0);
}
```

It selects **brush 22 (Wall)** but never opens the Terrain tab, so the visible Army tab has nothing
selected — correct behaviour for an inconsistent state — and the ring is smaller because the wall paints at
`WALL_BRUSH_FACTOR` 0.75 of the radius, which the stepper now reports correctly as 240 at max.

So the likely verdict is "the scene is wrong, the app is right". Prove it, then fix the scene.

## What to do

1. **Prove the diagnosis** with tests, not assertions: in the `cursor-wall` state, the selected brush's chip
   is absent from the visible tab (drive the real palette builder and look for the selected key), and the
   painted ring is 0.75 of the max ring for the same size.
2. **Fix the scene** so its state is coherent: open the Terrain tab when it selects the wall, so the chip is
   visibly selected and the capture shows what a player drawing a wall would see.
3. If the 0.75 ring turns out **not** to be the whole explanation — e.g. the ring is also scaled by something
   else in that scene — say so and stop rather than papering over it.

## Proof

- A test that after the fix, the `cursor-wall` scene's view contains the selected chip key for brush 22 in
  the Terrain tab (drive the real builders).
- A test that the painted ring in `cursor-wall` is `WALL_BRUSH_FACTOR` of the painted ring in `cursor-max`
  at the same brush size, within a stated tolerance.
- A capture of `--snap-state=cursor-wall` after a rebuild with the binary mtime confirmed newer, and your own
  reading: is a chip selected, and does the ring look like a wall brush?

## Rules

- Files you own: `src/demo.rs` and the demo test module. Do not touch `src/ui/**`, `src/editor/**` or the
  terrain modules — the app code is not what is wrong here unless your test proves otherwise, and then report
  it rather than editing.
- 200-line cap with tests counted. Format before finishing (`cargo fmt`, then `cargo fmt --check`).
- **Do not run a gate** — a PR is in CI; report the diff and test names.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`. No
  commits, no pushes.

## Report

`docs/reports/2026-12-13-cursor-wall.md`: the diagnosis with its test output, what the fix changes in the
scene, the 0.75 relation measured, and the capture.
