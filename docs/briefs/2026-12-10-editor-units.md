# Brief: the editor draws bars where the reference draws units

## The mismatch

The core of this game is drawing an army. Our editor canvas paints each stroke as a thick rounded line in the brush's tint (`src/editor/canvas.rs:10-28`, `draw_stroke`), so a squad looks like a coloured bar, and the first time a unit appears is when the round starts.

The reference stamps the actual units as you draw, so the thing under your cursor is the soldier that will fight. `docs/research/screens/05-battle-drawing.png` shows it: four strokes drawn, four soldier sprites standing there, counts pill reading `4 Soldier`.

The capture that exposed it is `--snap-state=drawn`: two long blue bars and two beige bars, no sprite anywhere.

## Goal

The editor canvas draws each stroke as the stamps the spawner would make: the brush's own sprite at each stamp position, at the spacing and size the simulation uses, so the picture you draw is the army that fights. The stroke is still what gets stored; only its rendering changes.

That includes the stroke being drawn right now, and erase still cutting ink.

## Constraints

- Use the spawner's own rule for stamp positions and unit size, so the preview cannot disagree with the battle. If that logic lives in `src/sim/spawn.rs`, factor out the part that both need rather than copying the numbers, and say what you factored.
- Use the sprite art the chips and counts rows already draw (`ui::chip::sprite_shape`), so a unit looks the same in the palette, the preview, the counts pill and the field.
- Draw in the brush's own colours. The bars' tint was a stand-in; units carry their own palette.
- Performance is part of the job: a 4000-stroke drawing must still render one editor frame inside the 16.7 ms budget, and a 200-stroke drawing, which is what a player actually makes, must be well inside it. Report both numbers from a release bench.
- An empty drawing is still a blank canvas.

## Proof

- A capture of the drawn editor at 1280x720 with two brush types, where a reader can see unit sprites along the strokes rather than bars. Report dimensions, distinct colours, non-white share.
- A test that the number of sprites a stroke draws equals the number of units the battle spawns from that stroke, for several stroke lengths and widths, which is the property the preview exists for.
- The two frame numbers above.

## Files

`src/editor/`, `src/ui/chip.rs` for reuse, `src/sim/spawn.rs` only if a rule must be factored out and shared. Nothing in `src/ui/palette.rs`, `src/battle/`, `src/audio/`, `src/demo.rs`, `src/main.rs`. Do not edit `PARITY.md` or `docs/briefs/`.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI: `--snap` only. Keep the tree compiling and wire any new test module last, once it builds. Report the capture, the sprite-versus-spawn test, and the two frame numbers.