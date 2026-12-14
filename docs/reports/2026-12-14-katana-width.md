# 2026-12-14: katana width, matched units, and a thinner blade that still reads

## Matched units

Bundle (`c3e6031.pretty.js:22213`, Ninja radius 8.63 px, INKW 0.8):
- blade `sdSegment(...) - 0.075`, STEEL inked 0.05
- half-width (core): 0.075 * 8.63 = **0.647 px**
- painted full width: (0.15 + 0.05*0.8) * 8.63 = **1.640 px**
- guard `sdEllipse(..., vec2(0.06, 0.2))`: 0.4 radii = **3.452 px**

Ours (0.10 half-width, ink 0.05, INKW 0.8), measured from the built shape:
- painted full width: **2.037 px**
- guard painted width: **5.316 px**

Matched ratios: half-width 1.57x, painted full width 1.24x. The prior 3.6x mixed a half-width against a painted full width.

## Shared geometry

Only the Ninja (shape 46, `beanWeapon`) uses the katana tags: `katana.grip`, `katana.guard`, `katana.blade`. The tip wedge segment keeps its 0.12->0.012 taper. No other brush or shape references these tags.

## Captures and 1x judgement

Captures (kit-field scene, 2560x1440 @2x -> downscaled 1280x720; `docs/research/captures/2026-12-14/katana-width/`):
- `katana-0.12.png`, `katana-0.10.png`, `katana-0.09.png` (scene, 24 units, PAUSED badge)
- `katana-0.12-1x.png`, `katana-0.10-1x.png`, `katana-0.09-1x.png` (1280x720)

At 1x the 0.09 / 0.10 / 0.12 blades do not visibly differ: the change is 0.02 radii = 0.17 px, sub-pixel at unit scale. The thinner blade is kept for fidelity to the 0.075 reference, not because a still proves legibility at 1x.

Trap recorded: an unknown `--snap-state` (e.g. `kitfield`) silently renders the default editor with exit 0; the units on the field and the PAUSED badge are the proof the scene applied.

## Tip wedge

The tip wedge base stays 0.12 radii against the 0.10 blade, a 0.02-radii (0.17 px) shoulder that cannot show at 1x or chip size; left as-is.

## Budgets

Ninja: 15 layers / 22 ops, within MAX_LAYERS 15 / MAX_OPS 23. Gate: see below.

## Test

`src/visuals/tests/katana.rs::the_katana_painted_widths_are_pinned` pins painted full width 2.037 and guard 5.316 (tol 0.05).

## Final row text

See PARITY.md row 118.