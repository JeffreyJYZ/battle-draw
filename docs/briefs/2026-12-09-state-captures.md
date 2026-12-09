# Brief: capture the states nobody has looked at

## Why

Three screens have been verified by eye: the editor, the battlefield and the result card. The paused overlay, the stats panel and a team battle have never been captured, so a wrong glyph, a washed-out pill or a panel that clips is invisible to every test we have.

## Goal

Add a headless way to render a chosen state to a PNG, and use it to capture those three.

- Extend the debug-only `--snap` path with a state selector, for example `--snap-state=paused|stats|team`, defaulting to today's behaviour when absent.
- `paused` renders a running battle with the pause pill showing.
- `stats` renders the stats panel open.
- `team` renders a team battle with two drawn sides, so the team colours and labels are visible.
- Debug builds only, as `--snap` already is; a release build ignores it, and a normal launch and `--demo` are unchanged.

## Proof required

For each of the three states: the PNG path, its dimensions, its distinct colour count, and the share of non-white pixels. A blank, single-colour or near-empty frame means the capture failed.

Also confirm the shapes you would expect are present in each frame, by measuring rather than by asserting the element exists: the paused pill's rounded rect in the paused frame, the stats rows in the stats frame, both team tints in the team frame.

## Files

`src/dev/`, `src/demo.rs`, `src/main.rs`. Nothing in `src/sim/`, `src/ui/`, `src/audio/`, `src/battle/`, `src/editor/`, `src/run.rs`.

## Rules

No GUI, no window: headless `--snap` only. `rg` never `grep`/`find`. No worktree. Keep the tree compiling in one piece. Report the three captures with their statistics.