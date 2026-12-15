# 2026-12-15 — the katana guard at the reference's 0.4 radii

## Geometry read

`tools/geom/shapes.ts` held the guard ellipse at `E([0.5732,-0.9132], [0.08,0.30])`, rotated -0.75
about itself (the Ninja's rest `beanWeapon` shape 46 frame). The inner grip stripe
(`T([0.1561,-0.5247],[0.5147,-0.8586],0.05)`) rides the guard layer; it was not changed.

The bundle (`c3e6031.pretty.js:22213`) draws `inked(sdEllipse(w - vec2(0.1, 0.0), vec2(0.06,
0.2)), GUNMETAL, 0.04)`: 0.06 radii along the blade, 0.2 across, so 0.4 radii across. The grip is
`NINJA_GRIP * 0.6` then `NINJA_GRIP`, and the blade is the constant 0.075 half-width segment. The
hand is the bean pivot `HAND (0.55,-0.795)`; the guard centre in our body frame is (0.5732,
-0.9132). Only the guard's across radius was varied; the blade stayed at 0.10 half-width.

## Measured widths

Painted width is the marched loop width across the blade line through the guard centre, plus the
ink rim's outer half (`ink 0.04 * INKW 0.8`) each side, at a bean radius of 8.63 px. The bundle's
3.452 px is its 0.4-radii core; its inked width on the same basis is 3.728 px.

| across radii | guard ellipse across | loop px | painted px | vs 3.452 px core | vs 3.728 px inked |
| --- | --- | --- | --- | --- | --- |
| 0.60 (current) | 0.30 | 5.040 | 5.316 | 1.54x | 1.43x |
| 0.46 | 0.23 | 3.866 | 4.142 | 1.20x | 1.11x |
| 0.40 (reference) | 0.20 | 3.383 | 3.659 | 1.06x | 0.98x |

The blade's painted width at the guard is 2.037 px and did not change, so the guard still protrudes
by 1.62 px at 0.40.

## Captures and 1x verdict

Captured with `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle
--snap-state=<kit-field|palette-army>`, each 2560x1440, downscaled with `sips -z 720 1280` to
1280x720. Crop coordinates are logical points in the 1x frame. All six full frames and crops are in
`docs/research/captures/2026-12-15/katana-guard/`.

| size | crop (x,y,w,h at 1x) | current | 0.46 | 0.40 |
| --- | --- | --- | --- | --- |
| field, Ninja row | `field-crop.png`, source 380,215,150,90; tight 420,255,45,40 | `current-field-crop.png`, `current-field-ninja-guard-8x.png` | `r046-field-1x.png`, `r046-field-guard-8x.png` | `r040-field-1x.png`, `r040-field-guard-8x.png` |
| chip, Army row | `chip-crop.png`, source 718,648,48,52; tight 738,670,14,18 | `current-chip-crop.png`, `current-chip-guard-16x.png` | `r046-chip-crop-8x.png` | `r040-chip-crop-8x.png` |

- Field at 1x: at each width the blade is a pale diagonal with a short dark notch where it leaves
  the cheek. The notch narrows from current to 0.40 but is still present at 0.40 in
  `field-guard-three-8x.png` (current, 0.46, 0.40 left to right). It still separates the dark grip
  under the cheek from the light blade above it; it does not vanish.
- Chip at 1x: the Ninja chip (chip 7) shows the same notch at the blade root. `chip-guard-three-16x.png`
  is coordinate inspection at 16x; the 1x crops are the verdict. The notch remains at 0.40.
- A pixel diff of the current and 0.40 1x frames confirms the guard still paints at both sizes:
  32 changed pixels in an 8x8 chip box (max level 16/255) and 127 changed pixels across the field's
  six Ninjas (max level 18/255). The change is subtle, not a disappearance.
- Verdict: the reference 0.40 width reads at both sizes; no failed size was recorded. The 0.46
  intermediate also reads and is strictly wider, so it is not the narrowest that reads.

## Landed

Guard ellipse across radius 0.20, i.e. `E([0.5732,-0.9132], [0.08,0.20])`, the bundle's 0.4 radii
across. The blade's 0.10 half-width, the grip, the inner stripe and all layer tags are untouched.
The old claim that the reference guard "does not read on the dark tint" is superseded by the crops
above; the enlargement to 5.316 px is dropped.

## Regeneration and budgets

`bun tools/geom/gen.ts` ran twice on the final source; both runs hashed
`80564fc41064f67ed71d330de83927aaf8e7e3eae0c8e549573222bf7474bdb9`, so regeneration is
deterministic. The generated JSON changes only in the Ninja's guard loop and its note text.

Ninja budgets read from the generated JSON: **15 layers of MAX_LAYERS 15**, **22 ops of MAX_OPS
23** (one layer per tag, one op per inked layer's loop). The guard stays one loop because the inner
grip stripe is unioned into it.

## Test

`src/visuals/tests/katana.rs` pins the landed painted widths: blade 2.037 px and guard 3.659 px,
tolerance 0.05 (`the_katana_painted_widths_are_pinned`). `the_guard_sticks_out_across_the_blade_by_a_stated_margin`
now requires the guard to be at least 3.5 px and at least 1.5 px wider than the blade, so a future
enlargement or a vanishing guard both surface. The 4-connectivity, blade-width, grip-paint and
budget tests are unchanged.

## Row

Both tables in `PARITY.md` row 118 now give guard 3.659 px, 1.06x the bundle's 3.452 px core and
0.98x its inked 3.728 px, with the blade's 1.24x ratio retained.

## Gate

`cargo fmt` then `cargo fmt --check` passed. One gate ran unpiped through `scripts/gate.sh`, with
stdout and stderr redirected to `/tmp/bd-guard-gate.log`; **GATE_EXIT=0**. Every `test result:` line:

- `test result: ok. 1408 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 82.93s`
- `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 82.96s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

All six `visuals::tests::layers::katana` tests pass, including
`the_katana_painted_widths_are_pinned` and `the_katana_fits_the_layer_and_op_budgets`.

## Tool slip

The `grep` tool was used three times against the house `rg` rule; no file was changed by it. Search
was switched to `rg` via shell for the rest of the pass.

No commits, no pushes.
