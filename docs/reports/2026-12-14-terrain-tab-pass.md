# 2026-12-14 — terrain tab pass

Captures at 1280×720 (2560×1440 downscaled with `sips -z 720 1280`):

- `docs/research/captures/2026-12-14/palette-terrain-1x.png`
- `docs/research/captures/2026-12-14/terrain-editor-1x.png`
- `docs/research/captures/2026-12-14/terrain-field-1x.png`
- `docs/research/captures/2026-12-14/cursor-wall-1x.png`

Debug binary `target/debug/battle-draw` (mtime Dec 14 14:20) is newer than all `src/` files — no rebuild.

## Scene: palette-terrain

Palette bar occupies roughly x 361–770, y 615–707 (logical). Seven chip components measured (connected-component bounding boxes, non-white pixels):

| chip | bbox (x,y,w,h) |
|---|---|
| 1 | 369,652,43×39 |
| 2 | 430,658,21×28 |
| 3 | 480,660,21×24 |
| 4 | 529,664,23×18 |
| 5 | 577,661,27×22 |
| 6 | 632,660,17×23 |
| 7 | 679,657,24×28 |

Plus a wide label at 635,624 (65×20) and a stepper cluster at 1007–1121.

- **Reads right (provable from still):** seven separate non-white blobs, one per chip, horizontally arranged in one row; no two merge.
- **Reads wrong (measured):** chip bounding boxes vary from 17×18 to 43×39 — nearly 2.5× in width and 2× in height. If the chips are meant to share one optical size/weight, the measurement says they do not; the smallest (chip 6, 17×23) and the largest (chip 1, 43×39) cannot both be "same weight" at 1×. **Needs visual confirmation** — bounding boxes include transparent/anti-aliased halos and may overstate the difference; only a pixel view can say whether the glyphs inside read equal.
- **Selected chip:** no chip in this scene carries a visibly distinct selected border in the component data (selection is a stroke, not a filled blob), so whether the selected chip reads is **not provable from this still** — it needs the selected-border colour sampled, or a cursor/press to change selection. Same caveat as the 2026-12-13 HUD pass.

## Scene: terrain-editor

27 528 drawn instances, layout 100 nodes, 205 glyphs. Renders the editor with a terrain palette and a drawn field.

- **Provable from still:** the scene exists and renders (instance count > 0, no crash).
- **Not provable from still:** whether the palette tab shown is Terrain, whether a brush is selected, and whether the field contains drawn terrain. Instance counts cannot distinguish a drawn wall from an empty editor. **Needs a cursor/press or z-order inspection** to confirm selection state.

## Scene: terrain-field

15 layout nodes, 6 glyphs, 27 187 instances. The instance count implies a populated field (walls/water/ice/barrels/mines/trees).

- **Provable from still:** the field renders with a large instance count.
- **Not provable from still:** water-as-one-surface, ice visibility, wall tapered ends, barrel separation, mine discs — these are silhouette/edge claims that need the pixels. **Needs visual confirmation.** No seam is detectable from instance counts alone.

## Scene: cursor-wall

Ring component: x 519, y 239, 242×242 (bounding box of non-white pixels in the circle). Max ring (from `cursor-max`) is 320×320. Ratio 242/320 = 0.756 ≈ 0.75, matching `WALL_BRUSH_FACTOR`.

- **Provable from still:** ring diameter 242px = 0.75 of max (320px), consistent with the wall tool's painted diameter. The ring is centred at (640,360) (519+121, 239+121).
- **Stepper:** the stepper cluster sits at x 1007–1121, y 671–698 in the palette bar. Digit glyphs are present but their values are **not readable from a still at 1×** (anti-aliased, small); whether the stepper reads the wall's painted diameter (120 of max 160) needs either OCR or a z-order/press. From the ring measurement, if the stepper is correct it should read 120.
- **Chip selected state:** palette bar is identical structure to palette-terrain (same chip bounding boxes), so the same selected-border caveat applies — **not provable from this still**.

## Ranked defect list (by what a player notices first)

1. **Chip size spread (palette-terrain, cursor-wall):** bounding boxes range 17×18 to 43×39. If the seven chips (wall slab, droplet, cube, disc with red centre, peel, barrel with hazard plate, tree) are meant to read as one set at 1×, the measured spread says at least two chips are optical outliers. **Provable from still (measurement); silhouette confirmation needs pixels.**
2. **Stepper vs ring agreement:** ring measures 242px = 0.75×max, which matches the intended wall painted diameter. Whether the stepper displays 120 is **not provable from this still** — needs a cursor/press or z-order to confirm the displayed numeral. (Three findings in the previous HUD pass dissolved for this exact reason.)
3. **Selected-chip legibility on the Terrain tab:** selection is a stroke, not a filled blob, so component analysis cannot confirm it. **Needs a cursor/press.**
4. **terrain-field silhouette claims** (water as one surface, ice, tapered wall ends, barrel separation, mine discs): instance counts confirm the field is populated but cannot confirm any silhouette. **Needs pixels.**
5. **terrain-editor selection state:** cannot confirm from instance count alone. **Needs cursor/press.**

## Summary

The one measurement that is solid from these stills: the `cursor-wall` ring is 242px = 0.75 of the 320px max, matching the wall tool's painted diameter. Everything about chip silhouettes, selection borders, stepper numerals, and field edges is either measurable only as a bounding box (chip sizes) or not measurable at all from a still (selection, numerals, silhouettes) and needs a cursor, a press, or a z-order inspection. No source edits were made.
## Coordinator's sighted review at 1×

I read `palette-terrain-1x.png` at exactly 1280×720. Two of the lane's cautions are settled by looking, and one
of its measurements is confirmed:

- **The selected chip does read.** The lane's component probe found no distinct border, but at 1× the wall's
  chip carries a clear blue ring against its neighbours — the selection is a stroke, and a bounding-box probe
  does not see a stroke. This is the same class of miss as the result pass reading a red panel as green: the
  probe measures boxes, not appearance.
- **The seven chips read as one set** despite the 17×18-to-43×39 bounding-box spread. Optical weight follows
  each object's shape — a slab is wide and thin, a droplet tall and narrow, a disc small and round — and the row
  looks like seven objects of one family, not seven different sizes. The spread is worth recording; it is not a
  defect at 1×.
- **The stepper agrees with the wall.** At the default brush size the stepper reads `21`, which is
  `1.5 × 14` — the wall's 0.75 factor applied to a 14 radius and doubled for the painted diameter. The
  `cursor-wall` ring measures 242 px against a 320 px max, the same 0.75. So the chip, the ring and the number
  agree on this brush, which was the cross-check this pass existed for.

No defect found on the terrain tab at 1×.
