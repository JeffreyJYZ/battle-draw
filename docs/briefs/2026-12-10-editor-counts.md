# Brief: no live unit counts while drawing

## The mismatch

The reference keeps its counts component mounted the whole time the game is ready: `t.ready ? e("UnitCounts", {ref:"counts", attrs:{count:t.countByType, ...}})`, and `05-battle-drawing.png` shows the pill at the bottom left of the **editor** with `4 Soldier` while the drawing is being made. `01-landing-army.png`, with an empty canvas, shows no pill at all, so it appears when the count is non-zero.

In ours the pill only exists on the battle screen (`src/battle/hud.rs`), so while drawing you cannot see what you are building: a squad of twenty soldiers and a squad of three look the same until the round starts.

## Goal

The editor shows the same counts pill the battle shows, from the drawing's own strokes, at the same position and with the same rows: sprite, bold count, muted name, one row per brush present, hidden entirely when the drawing holds nothing.

Because the drawing is strokes and not units yet, the count is the number of units those strokes will stamp. Use the same stamping rule the spawner uses rather than an approximation, so the number you see while drawing is the number that appears when the round starts, and prove they agree.

## Proof

- A test that draws strokes and compares the editor's per-brush count against the count a battle built from the same drawing spawns, brush by brush.
- A test that an empty drawing shows no pill, and that clearing returns to no pill.
- A capture of the editor holding two brush types, with the pill's measured box and its rows, at 1280x720.

## Files

`src/editor/mod.rs`, `src/editor/chrome.rs`, `src/battle/hud.rs` if the counts panel needs a variant that takes counts instead of a snapshot, and a new test file of your own. Nothing in `src/ui/palette.rs` or `src/ui/chip.rs`, which another lane is editing right now, and nothing in `src/sim/`, `src/audio/`, `src/main.rs`.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI: `--snap` only. Keep the tree compiling and wire any new test module last, once it builds. Do not edit `PARITY.md` or `docs/briefs/`.