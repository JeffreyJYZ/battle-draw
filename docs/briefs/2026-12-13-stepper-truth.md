# 2026-12-13 — the brush-size stepper disagrees with the brush

## Why

`docs/reports/2026-12-13-editor-pass.md` ranked this first, and it is the one question the brief called
load-bearing: the stepper shows a number and a dot, and the canvas draws a ring. They do not agree.

```
default   ring diameter 30 pt   stepper says "14"     the number is a radius, the ring is a diameter
max       ring 322              stepper says "160"
wall      242 vs "160" — the stepper crops max and wall to the same dot while the rings differ by 25%
dot       sqrt-scaled, 8 → 20 pt over a 28 → 320 ring, so it is never proportional to the brush
```

A readout that disagrees with the thing it reads is worse than no readout: a player sets 14, sees a ring
twice that wide, and cannot tell which one the game will use.

## What to do

1. **Decide what the number means and make everything agree.** Either the brush size is a diameter and the
   ring is right and the label should read 30, or it is a radius and the ring is drawn at half. Pick the one
   that matches how the sim uses the value (the stroke width the sim applies) and state which in the report —
   the label, the dot and the ring must then agree.
2. **Make the dot proportional enough to be useful**: a sqrt scale that never saturates differently from the
   ring is fine only if the ring is also mapped that way. If the ring is linear in size, the dot should be
   too, clamped rather than rescaled.
3. **The wall's ring is a different size from the same number** — if the wall brush is drawn at 0.75 of the
   radius by design, the stepper must show the size the wall will actually paint when the wall is selected,
   or say that it shows the generic size. Decide and say.
4. Do not change what the sim uses as the brush size; this is about the readout telling the truth.

## Proof

- A test that, for a set of sizes (4, 14, 40, 160), the stepper's stated number and the canvas ring's
  painted diameter satisfy the relationship you chose, within a stated tolerance — read the ring from the
  painted shape, not from a constant.
- A test that the dot's painted diameter is monotonic in size and does not equal the max at mid-range sizes.
- A capture of `--snap-state=cursor` at two sizes after a rebuild with the binary mtime confirmed newer, and
  a crop showing the stepper and the ring in the same frame, with your own reading.

## Rules

- Files you own: `src/ui/pills.rs`, `src/ui/pills_stepper_*` tests, and `src/editor/pointer.rs` only if the
  ring's size formula is what needs changing. Do not touch the palette header, `tools/geom/**`, the terrain
  modules or `src/demo.rs`.
- 200-line cap with tests counted. Format before finishing (`cargo fmt`, then `cargo fmt --check`).
- **Do not run a gate** if another is live (`pgrep -f gate.sh`); report the diff and test names and whether
  one was free at the end.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`. No
  commits, no pushes.

## Report

`docs/reports/2026-12-13-stepper-truth.md`: what the number means now, the chosen relationship, the ring's
formula, the wall case, the tests, and the crop.
