# Brief: drop the wordmark, and make the palette movable

## What the user asked for

- The `NEAL.FUN` wordmark goes. It is neal.fun's brand on their page, not ours, and the title beside it already names the game.
- The character selection panel (the tab strip and its chips) must be movable, so a player can push it out of the way of the drawing they are making.

## Goal

1. Remove the wordmark element and anything only it needed: its font size, position, tests and any layout constant used solely for it. The title stays where it is, and the hint line stays under it. If removing the wordmark shifts the title's centring, fix the centring rather than leaving a gap.

2. Make the palette movable: drag it by its tab strip or its padding, not by a chip, so a drag on a chip is still a chip press and not a move. It must stay inside the window, remember where it was put for the session, and keep its chips, tabs, tooltip and counts behaviour working at the new position.

The hit targets have to follow it. Chips, tabs, tooltip anchor and anything else that uses the panel's rectangle must use the moved position, or the panel will look moved and still take clicks where it used to be. That is the part to get right and the part to test.

## Constraints

- Chip hover tooltip and its digit keep working from the new position.
- A press that starts on a chip and moves off it still behaves as it does now.
- The panel is not persisted between launches; only the mute flag is.
- The field, the battle screen and the result card are untouched.

## Proof

- A test that dragging the tab strip moves the panel and that chips then hit at the new position and not at the old one.
- A test that a drag starting on a chip selects it and does not move the panel.
- A test that the panel cannot be dragged outside the window.
- Two captures at 1280x720: the editor with no wordmark, and the palette moved somewhere deliberately awkward with a stroke drawn, showing the panel clear of the drawing.
- Any test that asserted the wordmark is removed or rewritten, and the counts still read the same.

## Files

`src/ui/palette.rs`, `src/ui/layout.rs`, `src/editor/` for the panel's position in state, `src/ui/theme.rs` if a wordmark-only constant goes. Nothing in `src/sim/`, `src/audio/`, `src/battle/` other than the counts panel if it shares the palette's rect helper.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI: `--snap` only. Keep the tree compiling, wire any new test module last, and never sleep or poll for a build.