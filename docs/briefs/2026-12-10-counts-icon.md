# Brief: the counts pill is missing its unit icon

## The mismatch

The reference's bottom-left pill shows a unit **sprite** for each row, then the count, then the muted name: a 260x120 crop of `docs/research/screens/05-battle-drawing.png` at offset 674,10 shows an ~18 px soldier sprite, a bold `4`, then grey `Soldier` inside one rounded row.

Ours (`src/battle/hud.rs:70-87`) draws only the number and the name. The sprite is the thing that tells a player at a glance which of 29 brushes the row is about; a bare number plus a word is not the same readout, and it is the only place the field tells you your composition while a battle runs.

## Goal

Each counts row draws that brush's sprite at the reference's size and in its own colours, before the number and the name, sharing the layout the reference uses: sprite, count in bold, name in the muted ink, the same 10 radius pill.

Use the brush art the chips already draw rather than new geometry, so a chip and a counts row can never disagree about what a soldier looks like.

## Proof

- A capture of a held round with at least two brush types, so two rows with two different sprites are visible, at 1280x720, with the PNG path, dimensions, distinct colours and non-white share.
- A measured comparison against the reference crop: sprite left edge, sprite size, and the x of the number, within a pixel or two of the reference's own proportions at 1280 wide.
- A test that each row's element carries the brush's sprite for its id, and that two different brushes produce two different sprites.

## Files

`src/battle/hud.rs` and, if the sprite routine needs a small accessor, the visuals module that owns it. Nothing in `src/ui/stats.rs`, `src/main.rs` or `src/ui/mod.rs`, which another lane holds right now, and nothing in `src/sim/`.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI. Keep the tree compiling, and wire any new test module last, once the file builds. Report the capture and the measurements.