# Brief: a capture for the cursor ring, at the sizes it now claims

## Why

The brush fix asserted the ring numerically: 320 px at the maximum, 240 with the wall tool selected, 28 by default. No picture exists, because the ring renders from `s.cursor`, which only pointer movement sets, and a headless `--snap` scene never moves a pointer. That is a real hole in the evidence: a shape drawn at the wrong scale would still pass a test that only compares the number it was given.

## Goal

A debug scene that shows the ring, so the diameter can be measured from pixels rather than trusted.

- A snapshot state that positions the cursor over the canvas, selects a brush, and optionally selects the wall tool, without a real pointer: `--snap-state=cursor` with the size and tool taken from the existing flags if there are any, or a small fixed set of states such as `cursor-max`, `cursor-wall`.
- The scene must go through the same view path the editor uses, so what is captured is the real ring and not a mock.

## Proof

- Three captures at 1280x720: the default size, the maximum size, and the wall tool at the maximum size.
- From each PNG, the measured ring diameter in pixels: 28, 320 and 240 respectively within a pixel or two, with the method stated (count the extent of the ring's border colour along a row through its centre, for example).
- A test that the scene sets the cursor and the tool it claims, so a capture cannot silently render an empty canvas.

## Files

`src/demo.rs` and `src/main.rs` for the scene, and a test file of your own. Nothing in `src/sim/`, `src/audio/`, `src/battle/`, `src/ui/palette.rs`.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI: `--snap` only. Keep the tree compiling, wire any new test module last, gate with `bash scripts/gate.sh` and report its exit code, and never sleep or poll for a build.