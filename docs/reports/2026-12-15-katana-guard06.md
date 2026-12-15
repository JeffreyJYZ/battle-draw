# 2026-12-15 — the katana guard at the bundle's exact ellipse (0.06, 0.20)

## Why

The blade sits at the bundle's own 0.075 half-width (1.588 px painted, 0.97×). Row 118's last
remaining difference was the guard: our `(0.08, 0.20)` painted 3.6591 px against the bundle's
`sdEllipse(w - vec2(0.1, 0.0), vec2(0.06, 0.2))` = 3.452 px core (1.06×). The blade history says a
remaining constant should be tested at the reference's own value before an enlargement stays
recorded, so the trial set the along radius to the bundle's 0.06 with the 0.20 across radius,
rotation and centre unchanged.

## Geometry read

`tools/geom/shapes.ts` held the guard as `E([0.5732,-0.9132], [0.08,0.20])`, rotated -0.75 about
itself, in the Ninja's rest `beanWeapon` shape 46 frame. The inner grip stripe
(`T([0.1561,-0.5247],[0.5147,-0.8586],0.05)`) rides the same guard layer; it was not changed.
The bundle (`c3e6031.pretty.js:22213`) draws `inked(sdEllipse(w - vec2(0.1, 0.0), vec2(0.06,
0.2)), GUNMETAL, 0.04)`: 0.06 radii along the blade, 0.2 across, so 0.4 radii across. Only the
guard's along radius moved; blade, grip, inner stripe and layer tags stayed put.

## Captures and 1x verdict

Baseline `(0.08,0.20)` and trial `(0.06,0.20)` were snapped with
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<palette-army|kit-field>`
at 2560x1440 and downscaled with `sips -z 720 1280` to 1280x720 before judgment. Frontmost app was
`ghostty` before and after each capture pair, so no focus was stolen. `--snap <path>` was always a
value. All full frames and crops are under `docs/research/captures/2026-12-15/katana-guard06/`,
one directory per guard (`current/`, `trial/`).

| size | 1x crop (x,y,w,h) | context crop | current | trial |
| --- | --- | --- | --- | --- |
| chip, Ninja on Army palette | `738,668,16,20` | `718,648,48,52` | `current/chip-guard-16x.png` | `trial/chip-guard-16x.png` |
| kit-field, leading Ninja | `432,262,26,22` | `420,255,45,40` | `current/field-guard-8x.png` | `trial/field-guard-8x.png` |

The 1x chip and field frames hash differently between baseline and trial
(chip `c4e629cd…` → `710d3bb0…`, field `1861e89f…` → `8471380c…`), so these are distinct renders
and not a repeated stale frame. The binary was rebuilt after regeneration and was newer than the
generated JSON before each pair.

- **Chip at 1x:** the dark notch across the blade root is present at both radii, separating the
  dark grip under the cheek from the pale blade above it. It does not disappear into the hand.
- **Kit-field at 1x:** the same notch reads at both radii in the leading Ninja and in the wider
  three-Ninja context crop; the blade still leaves the cheek as a pale diagonal with a dark root.
- A pixel diff of the same 1x frames confirms a subtle change, not a disappearance: 50 changed
  colour channels in the 16x20 chip box (max 13/255) and 47 in the 45x40 field box (max 10/255);
  the tighter 26x22 field blade crop changed 39 channels (max 10/255).
- **Verdict:** the dark notch reads at chip and field with `(0.06,0.20)`. The bundle's exact
  ellipse lands; no size failed.

## Painted widths and ratios

Measured from the generated JSON with the katana test's marched loop (0.004-radii step), ink
0.04, `INKW` 0.8, radius 8.63 px:

| guard along radius | guard ellipse | painted px | vs 3.452 px core | vs 3.728 px inked |
| --- | --- | --- | --- | --- |
| 0.08 (previous) | `(0.08,0.20)` | 3.6591 | 1.06× | 0.98× |
| 0.06 (landed) | `(0.06,0.20)` | **3.6246** | **1.05×** | **0.97×** |

The blade's painted width stays 1.588 px (0.97× the bundle's 1.640 px) and the guard still
protrudes 1.588 px past the blade's 2.037 px painted width at the guard, so the notch has margin.
The 0.97×/1.05× gaps are the marched loop sampling against analytic widths, sub-pixel at 1x, not
different geometry: both terms now use the bundle's own constants.

## Landed, regeneration and budgets

Guard ellipse `E([0.5732,-0.9132], [0.06,0.20])` rotated -0.75, i.e. the bundle's exact
along and across radii. `bun tools/geom/gen.ts` ran twice on the final source; both runs hashed
`3055eadb87a550321409d99c1d35a1e47a91cff847c5427f1a7a7d0416d94874`, so regeneration is
deterministic. The JSON changes only in the Ninja's guard loop, its SDF radii and its note text.

Budgets from the final JSON: **29 brushes, at most 15 layers of MAX_LAYERS 15 and 23 ops of
MAX_OPS 23 across rest and pose layers; the Ninja is 15 layers / 22 ops**. No budget moved.

## Test

`src/visuals/tests/katana.rs::the_katana_painted_widths_are_pinned` now pins the guard at 3.625 px
(tolerance 0.05) and the blade at 1.588 px. `the_guard_sticks_out_across_the_blade_by_a_stated_margin`
still requires the guard to be at least 3.5 px and at least 1.5 px wider than the blade. The file
stays at 200 lines, inside the cap. The other four katana tests are unchanged.

## Row and counts

Both tables now carry row 118 as `match`: the blade is at the bundle's 0.075 half-width and the
guard at its exact `(0.06,0.20)` ellipse, with the 1x chip and kit-field verdict as the reason.
The row is removed from section 3, which buckets only differs and missing rows. `PARITY.md` now
reads match 92, differs 25, missing 1, invented 6 over 124 rows, and the section-3 buckets are
accepted divergence 14, by rule 8, deliberate additions 4, open 0 = 26 differs or missing rows.
A script verified all of these: 124 table-2 rows, every status count and summary line, 26
section-3 rows, no row 118 there, row 118 `match` in table 2, differs+missing = bucket total = 26,
and deliberate additions 4. All 12 checks passed.

## Gate

`cargo fmt` then `cargo fmt --check` both exited 0. One gate ran unpiped through
`scripts/gate.sh > /tmp/bd-guard06-gate.log 2>&1`: **GATE_EXIT=0**. Every `test result:` line:

- `test result: ok. 1408 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 177.22s`
- `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 547.26s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

All six `visuals::tests::layers::katana` tests passed in that run, including
`the_katana_painted_widths_are_pinned` at 3.625 px and `the_katana_fits_the_layer_and_op_budgets`.
No commits, no pushes.
