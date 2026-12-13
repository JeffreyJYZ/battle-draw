# 2026-12-13 — chip tints carry each brush's own saturation

## The relationship chosen

`tint()` in `src/ui/chip/tint.rs` no longer discards the brush's saturation. It now paints at

```text
painted_hsl_saturation = min(brush_hsl_saturation × 0.9244, 0.6189)
```

at the unchanged shared lightness `TINT_VALUE = 0.62`.

The scale is derived from the saturated anchors, not picked: Soldier's colour `(58, 110, 216)`
has HSL saturation 0.669, and 0.6189 (the old flat value, which renders as the reference's
painted 0.55) divided by 0.669 is 0.9244. Roman's 0.651 lands just under the cap at a painted
0.539. The old 0.6189 is kept as a **cap**, so a fully saturated brush still paints at the
reference paint-core saturation, but it is no longer a floor: a near-neutral brush stays
near-neutral. A linear scale was chosen over a softer curve (such as a square root) because it
is the identity the anchors already satisfied, it sends near-grey to near-grey in proportion,
and every brush's painted saturation stays a fixed, testable fraction of its own.

One deliberate divergence, following the brief's "keep the palette's shared lightness": the
Necromancer's body tint sits at the shared lightness like every other chip, so it is a muted
purple-grey rather than a near-black value. Its saturation drops from the old flat 0.55 to
0.309 and its brightest channel from 0.855 to 0.733; making it truly near-black would take it
out of the shared value band the brief requires the row to keep.

## The five brushes, before and after

Measured on the painted sRGB bytes from `tint_srgb`. Before, every brush painted at saturation
0.550 with a channel spread of 0.470, whatever the brush was.

| Brush | Own colour | Own HSL sat. | Before (painted sat. / spread) | After (painted sat. / spread) | Reference family |
|---|---|---|---|---|---|
| Ape | (92, 88, 98) | 0.054 | 0.550 / 0.470, bright purple | 0.059 / 0.038 | dark grey |
| Rat | (124, 112, 104) | 0.088 | 0.550 / 0.470, orange-tan | 0.095 / 0.062 | grey |
| Piranha | (128, 138, 150) | 0.095 | 0.550 / 0.470, solid blue | 0.102 / 0.067 | grey (red belly is a kit layer, untouched) |
| Flamethrower | (44, 45, 51) | 0.074 | 0.550 / 0.470, blue | 0.080 / 0.052 | black and red (red tank is a kit layer, untouched) |
| Necromancer | (58, 40, 78) | 0.322 | 0.550 / 0.470, bright purple | 0.309 / 0.226 | near-black purple, muted at the shared lightness (see above) |

Anchors after the change: Soldier paints at 0.550 (capped, unchanged), Cavalry at 0.550
(capped), Roman at 0.539. Hues are preserved exactly by construction; the tests pin them
within 0.02 of a turn. No brush colour in `src/data.rs` changed. The tint is applied in
`src/ui/chip.rs` and passed through `src/ui/chip/unit.rs`, which needed no change.

## Tests

In `src/ui/chip/tint_tests.rs`, all measuring the painted bytes:

- `the_five_mis_tinted_brushes_paint_in_their_reference_family`: Ape, Rat, Piranha and
  Flamethrower each paint with channel spread below 0.08 and painted saturation below 0.15;
  Necromancer paints below 0.35 saturation, below 0.25 spread, brightest channel below 0.80,
  hue within 0.02 of its own.
- `saturated_brushes_keep_their_hue`: Soldier (blue), Roman (red) and Zombie (green) keep
  their hue within 0.02 and still paint at saturation 0.25 or above. There is no Orc in the
  catalogue, so Zombie is the green anchor.
- `saturated_brushes_paint_at_the_reference_saturation`: Soldier, Cavalry and Slime still
  paint at the reference 0.55 within 0.01.
- `every_army_chip_stays_in_the_value_band`: the pre-existing value-band test, kept: every
  Army chip's luma stays in 0.40..0.90 at the shared lightness; colourful brushes
  (own HSL saturation at least 0.30) keep a spread of at least 0.20, near-neutral ones stay
  under 0.10, and the row still has at least five distinct hues.

`src/ui/chip_tests.rs` also pinned the old flat saturation (`the_tile_is_white_and_every_chip_
carries_visible_colour` asserted every Army chip at 0.55 with spread at least 0.20). That test
encoded the defect, so it now asserts the same split: colourful brushes carry colour, the two
near-neutral Army brushes stay grey, painted saturation never exceeds the reference value, and
the saturated anchors (own saturation at least 0.66) still paint at 0.55. This file was outside
the brief's owned list, but the gate cannot pass with it asserting the old behaviour.

## Captures

Rebuilt first (`cargo build`): binary mtime 17:27:07, newer than `src/ui/chip/tint.rs`
(17:23:07) and `tint_tests.rs` (17:27:03). Captured with
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`:

- `docs/research/captures/2026-12-13/palette-army-tint.png`: Flamethrower (second chip) is
  grey now, not blue; Soldier is still blue; Ninja is dark grey.
- `docs/research/captures/2026-12-13/palette-animals-tint.png`: Ape is grey, Rat is muted
  grey-brown, Piranha is a grey fish, none of them the old saturated purple/orange/blue.
- `docs/research/captures/2026-12-13/palette-mythical-tint.png`: Necromancer (last chip) reads
  as a dark muted plum-grey figure instead of bright purple.
- `docs/research/captures/2026-12-13/palette-terrain-tint.png`: unchanged, as terrain chips
  paint through their own path.

Read against `docs/research/screens/02-animals.png` and `03-mythical.png`: the five named
chips now sit in their reference colour families. Silhouette defects from the palette-glyphs
report (Ape posture, Piranha belly, Necromancer's missing staff) are untouched by this lane.

## Gate

`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-tint-gate.log 2>&1`

The first run exited 101 on one assertion in the updated `chip_tests.rs` (Roman, own saturation
0.651, fell inside my 0.65 anchor threshold but paints at 0.539, just outside the 0.01 window).
The threshold moved to 0.66 so only Soldier and Cavalry count as capped anchors, and the gate
was re-run.

GATE_EXIT: 0

- `test result: ok. 1287 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 101.20s`
- `test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 70.63s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

No commits, no pushes. Changed files: `src/ui/chip/tint.rs`, `src/ui/chip/tint_tests.rs`,
`src/ui/chip_tests.rs` (see Tests above), plus this report and the four captures.
