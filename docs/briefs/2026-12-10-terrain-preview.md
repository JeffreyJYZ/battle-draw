# Brief: does the editor preview match the field for terrain?

## Why

The editor now paints the units a stroke will spawn, and for units that is proven: sprite count equals spawned count. Terrain is the other half of the palette, and nothing checks whether a wall, a tree, a mine or a barrel looks the same in the editor as it does on the field.

A player draws terrain to change the fight, so the preview is the only way to know what they placed. If the editor stamps terrain with the unit path or the wrong scale, the drawing lies about the battle.

## Goal

For every terrain brush in the palette, compare the editor preview against the field:

- wall, tree, mine, barrel, and anything else the Terrain tab carries;
- the same stroke drawn in the editor and spawned in a battle must produce the same count of props, at the same size, drawn as the same art;
- a capture of the editor holding a stroke of each, and a capture of the field from the same drawing, side by side in measurements rather than in the eye: prop count, prop size in px, and the art each uses.

## Fix what disagrees

If a terrain brush previews as a unit, at the wrong size, or with different art, fix it at the source and say which. If the editor legitimately cannot show something the field does, for example a prop that only exists once the round starts, say so and record it.

## Proof

- Counts and sizes per terrain brush, editor against field, in one table.
- Two captures at 1280x720 with paths.
- A test that each terrain brush's preview count equals its spawned count, mirroring the unit test that already exists.

## Files

`src/editor/canvas.rs`, `src/editor/count.rs` if the counts need the terrain path, `src/battle/terrain_layer.rs` only to read how the field draws a prop, and a new test file of your own. Nothing in `src/ui/palette.rs`, `src/audio/`, `src/main.rs`, `src/demo.rs` unless a snapshot scene is needed, which you should ask about first. Do not edit `PARITY.md` or `docs/briefs/`.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI: `--snap` only, and `--snap-state=drawn` already renders the editor with a drawing. Keep the tree compiling, wire any new test module last, and never sleep or poll for a build.