# 2026-12-15 — does the katana blade still read at 0.09?

## Why

Row 118's 0.10 half-width blade is 1.24× the bundle's painted 1.640 px at a Ninja's 8.63-unit
radius. The first width experiment tried 0.09 but judged field-size crops only; the guard experiment
after it showed chip size can decide what field crops cannot. This pass captures both sizes at 1x and
judges the blade where a player actually sees it.

## Geometry read

`tools/geom/shapes.ts` held `T([0.6027,-0.9401],[1.7515,-1.9199],0.10,0.10)` for the blade and
`T([1.7515,-1.9199],[1.9081,-2.0476],0.12,0.012)` for the tip wedge. The trial set the blade to
0.09 and brought the wedge base down to 0.09 as well, so the old 0.03-radii (0.26 px) shoulder
cannot appear at the joint; the tip stays at 0.012. The grip, guard, layer tags and tip endpoint did
not move.

## Captures

Every frame was snapped with `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle
--snap-state=<palette-army|kit-field>` at 2560x1440 and downscaled with `sips -z 720 1280` to
1280x720 before any judgment. The debug binary was rebuilt after the geometry change and was newer
than the generated JSON. Frontmost app was `ghostty` before and after both capture pairs. Crops are
logical pixels in the 1x frame; `--snap <path>` was given as a value, never as a flag.

| size | 1x crop (x,y,w,h) | 0.10 | 0.09 |
| --- | --- | --- | --- |
| chip, Ninja on Army palette | `738,662,28,24` | `current/chip-sword-1x.png` | `trial/chip-sword-1x.png` |
| kit-field, leading Ninja | `432,262,26,22` | `current/field-sword-1x.png` | `trial/field-sword-1x.png` |

All four full frames, 1x frames and sword crops are under
`docs/research/captures/2026-12-15/katana-blade09/`, alongside `compare-chip-1x.png`,
`compare-field-1x.png` (0.10 left, 0.09 right), the two comparison crops at 16x and the ninja-context
crops. The 16x images are coordinate inspection only; the 1x crops carry the verdict.

## 1x verdict

- Chip: at 0.10 the blade is a pale diagonal with a darker core/edge from the guard to a visible
  tip. At 0.09 it is still that pale diagonal with the same two-tone edge and the same tip; it does
  not turn into a dark line. The wedge base following to 0.09 leaves no step at the joint.
- kit-field: at 0.09 the leading Ninja's blade reads the same as 0.10 at 1x, a light bar with an
  edge against both the dark body and the pale field, and the tip is still present.
- Pixel diff of the 1x sword boxes: chip 71/672 px changed, max channel delta 25, mean luminance of
  changed pixels 195.9 → 199.2; field 60/572 px changed, max delta 21, 193.4 → 195.9. The changed
  pixels got brighter on average, so 0.09 removes a little paint rather than darkening the blade.
- Verdict: 0.09 reads as a blade with an edge at both sizes. The original field-only dismissal is
  superseded by the chip crop. 0.09 lands.

## Painted widths and ratios

Measured from the generated JSON with the katana test's marched loop (0.004-radii step), ink 0.05,
`INKW` 0.8, radius 8.63 px:

| blade half-width | loop radii | loop px | painted full px | vs bundle 1.640 px |
| --- | --- | --- | --- | --- |
| 0.10 (before) | 0.1960 | 1.6915 | 2.0367 | 1.24× |
| 0.09 (landed) | 0.1760 | 1.5189 | **1.8641** | **1.14×** |

The bundle's own figures are unchanged: 0.075 core half-width 0.647 px, painted full 1.640 px,
guard 0.4 radii = 3.452 px core / 3.728 px inked. Our guard stays at 3.6591 px: 1.06× the bundle's
core, 0.98× its inked width, and 1.795 px wider than the landed blade, so the dark notch still
reads.

## Regeneration and budgets

`bun tools/geom/gen.ts` ran twice on the final source. Both runs hashed
`337aeedb40e79c9a5df64d2448a16a2dc5971e868602f8191684806623376d87`, so regeneration is
deterministic; the Ninja's note text was updated with the landed width as part of the source change.
Budgets from the final JSON: 29 brushes, at most **15 layers of MAX_LAYERS 15** and **23 ops of
MAX_OPS 23** across all brushes; the Ninja is **15 layers / 22 ops**. No walk table or other brush
changed.

## Test and row

`src/visuals/tests/katana.rs::the_katana_painted_widths_are_pinned` now pins the blade at 1.864 px
(tolerance 0.05) and the guard at 3.659 px; `the_blade_holds_a_stated_width_at_unit_scale_past_the_body`
still holds at 1.519 px of loop past the body. All six `visuals::tests::layers::katana` tests pass.
Both tables in `PARITY.md` row 118 now give the landed 1.864 px painted blade, 1.14× the bundle, with
the chip re-test as the reason; status and counts are unchanged.

## Gate

`cargo fmt` then `cargo fmt --check` both exited 0. One gate ran unpiped through `scripts/gate.sh >
/tmp/bd-blade09-gate.log 2>&1`:

- `GATE_EXIT=0`
- `test result: ok. 1408 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 98.19s`
- `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 90.99s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

## Shell slip

One capture shell call had its directory variable and the word `trial` on the same line, so zsh ran
`trial` as a command and the snapped paths resolved at the filesystem root. The captures failed with
a read-only-filesystem error and wrote nothing; the next call assigned the variable on its own line
and all four captures succeeded. No banned tool was used, and no other file was touched by the slip.

No commits, no pushes.
