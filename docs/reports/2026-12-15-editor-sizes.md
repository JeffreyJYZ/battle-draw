# 2026-12-15 editor chrome at 1024x640 and 1440x900

## Method

Read-only. `target/debug/battle-draw` was dated 2026-12-15 18:08:42, newer than every
production source (newest non-test source 17:40:49). The only newer file was the test module
`src/visuals/tests/katana.rs` at 18:18:32, which cannot change the non-test debug binary, so no
rebuild was run and no `cargo` command was used.

Each still came from
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name> --size WxH`.
Raw captures are 2x (2048x1280 or 2880x1800). Every 1x copy was made with `sips -z` to the
logical size (1024x640 or 1440x900) and verified with `sips -g pixelWidth -g pixelHeight`.
Element rects come from `--tree` dumps of the same state and size, in logical points. All
coordinates below are 1x logical, origin top-left, as `x,y,w,h` or crop `x0,y0,x1,y1`.

Crops use `sips -c H W --cropOffset y x`. A crop is a view aid only, never evidence of a pixel
that is not in the corresponding 1x still.

## State coverage note

Two states named in the brief cannot show the control they were named for:

- `paused-editor` sets `paused = true` with no units, and `chrome.rs` gates Start on
  `s.has_units()`. Neither paused-editor still contains a Start pill. Row 109 is judged instead
  from `terrain-editor`, whose seven terrain strokes do create units, at both sizes.
- `terrain-editor` leaves the palette on the Army tab, so it has no barrel chip. Row 112 is
  judged from `palette-terrain` at 1024x640, which opens the Terrain tab.
- `palette-army` also has no units, so it cannot show the eight-chip row and the pill in one
  still. The eight-chip row is judged from that still, and the pill from `terrain-editor`.

This is a brief-to-state mismatch, not a UI defect.

## paused-editor, 1024x640

- Files: `paused-editor-1024x640.png` (2048x1280), `paused-editor-1024x640-1x.png` (1024x640).
- Crops: titlebar `340,0,920,70` (`crop-titlebar-1024.png`); palette `240,495,710,600`
  (`crop-palette-1024.png`).
- Tree rects: title-text `363.0,16.0,178.7,30.0`; controls
  `729.4,10.0,36.0,36.0` through `861.4,10.0,36.0,36.0` (last edge 897.4);
  hint-bar `7.2,46.0,890.3,18.0`; palette `249.3,507.7,406.0,83.0`;
  tabs `317.6` to `587.0` at `y 515.7`; undo/redo `596.3` to `648.3` at `y 513.7`;
  chips `256.3` to `648.3` at `y 544.7`.
- No Start pill (no units). Title intact, wordmark fully inside the frame. Four controls all
  present, x 729.4 to 897.4, inside the 1024 edge. Controls end at y 46, hint-bar starts at y 46:
  adjacent, not overlapping. Chips and arrows end at x 648.3, palette ends at x 655.3, 7 px
  margin, no clipping.
- Still-provable: title and control clipping, chip row fit. Not still-provable: whether the
  tabs and pills respond to a press.

## paused-editor, 1440x900

- Files: `paused-editor-1440x900.png` (2880x1800), `paused-editor-1440x900-1x.png` (1440x900).
- Crops: titlebar `520,0,1300,70` (`crop-titlebar-1440.png`); palette `420,745,1320,850`
  (`crop-palette-1440.png`).
- Tree rects: title-text `546.7,16.0,178.7,30.0`; controls `1094.0` to `1262.0` at `y 10.0`;
  palette `433.1,747.6,406.0,83.0`; tabs `501.4` to `770.8`; undo/redo `780.1` to `832.1`;
  chips `440.1` to `832.1`.
- No Start pill (no units). Title and all four controls intact, 178 px between the wordmark
  and the first control. Palette is centred: edges 433.1 and 839.1 give 433.1 and 600.9 px
  side margins, sane for a left-anchored counts panel. No clipping.
- Still-provable: clipping and centring. Not still-provable: interactive reachability.

## palette-army, 1024x640

- Files: `palette-army-1024x640.png` (2048x1280), `palette-army-1024x640-1x.png` (1024x640).
- Crop: palette `240,495,710,600` (`crop-palette-army-1024.png`).
- Tree rects match paused-editor at this size: palette `249.3,507.7,406.0,83.0`, chips
  `256.3,544.7,42.0,38.0` through `606.3,544.7,42.0,38.0`, undo `596.3,513.7,24.0,24.0`,
  redo `624.3,513.7,24.0,24.0`, brush stepper `664.4,562.7,104.0,28.0`,
  team toggle `776.4,562.7,121.0,28.0`.
- Eight chips, both history arrows and all four tabs are fully inside the panel. Rightmost chip
  ends at 648.3, panel at 655.3. Panel right edge 655.3 to stepper left edge 664.4 is a 9.1 px
  gap, tight but not an overlap. No Start pill because there are no units.
- Still-provable: all geometry and gaps above. Not still-provable: click targets.

## terrain-editor, 1024x640 (row 109)

- Files: `terrain-editor-1024x640.png` (2048x1280), `terrain-editor-1024x640-1x.png` (1024x640).
- Crop: `240,430,700,610` (`crop-start-palette-1024.png`).
- Tree rects: start `385.8,447.7,133.0,44.0`; palette `249.3,507.7,406.0,83.0`;
  tabs `317.6` to `587.0` at `y 515.7`; counts `14.0,476.0,128.2,150.0`.
- Start bottom 491.7, palette top 507.7: exactly 16 px clearance. Start spans x 385.8 to 518.8;
  palette centre x is 452.3 and Start centre x is 452.3, so it is centred on the panel, clear of
  all tabs (which start at y 515.7) and clear of the counts panel (which ends at x 142.2).
  The pill is fully inside the frame and its white "START" label is legible. A terrain barrel
  row runs behind the palette; that is field content under chrome, not a collision with the
  pill or tabs.
- Still-provable: clearance, centring, legibility. Not still-provable: whether Enter or a click
  actually starts a battle.

## terrain-editor, 1440x900 (row 109, second size)

- Files: `terrain-editor-1440x900.png` (2880x1800), `terrain-editor-1440x900-1x.png` (1440x900).
- Crop: `420,670,880,850` (`crop-start-palette-1440.png`).
- Tree rects: start `569.6,687.6,133.0,44.0`; palette `433.1,747.6,406.0,83.0`;
  tabs `501.4` to `770.8` at `y 755.6`.
- Start bottom 731.6, palette top 747.6: the same 16 px gap. Start centre x 636.1 equals the
  palette centre x 636.1. Clear of tabs and counts. Field content is well above the pill at this
  height, so the still is cleaner here than at 1024.
- Still-provable: clearance, centring, legibility. Not still-provable: input behaviour.

## palette-terrain, 1024x640 (row 112)

- Files: `palette-terrain-1024x640.png` (2048x1280), `palette-terrain-1024x640-1x.png` (1024x640).
- Crops: barrel chip 1x `512,548,548,584` (`crop-barrel-chip-1x.png`, shown 8x as
  `crop-barrel-chip-1x-8x.png`); the same chip at native 2x `1024,1096,1096,1168`
  (`crop-barrel-chip-2x.png`).
- Tree rect: barrel is `chip-27` at `506.3,544.7,42.0,38.0`.
- The chip shows a red barrel, a yellow diamond with a dark outline, and a dark exclamation
  stroke inside. At logical 1024 the diamond reads as a hazard mark, not noise. Downscaling from
  2x keeps the outline and the inner stroke distinct in the crop. The chip is 42x38, the diamond
  about 13x10 logical pixels, and no neighbouring chip covers it.
- Still-provable: legibility of the mark at this size, and absence of overlap. Not
  still-provable: that a player recognises the symbol as a hazard without the tooltip.

## Four answers

1. **Start pill.** Clear at both sizes. It sits 16 px above the palette, centred on the panel,
   with no tab or count-panel overlap, and the label stays legible. Still-provable as geometry
   and pixels; a still cannot prove the press path.
2. **Palette fit.** Eight chips, four tabs and both history arrows fit 1024 with x 648.3 against
   a panel edge of 655.3, and the pill sits above the panel rather than in the row. Nothing
   clips. At 1440 the row is unchanged in size and centred. The 9.1 px gap to the brush stepper
   at 1024 is the tightest clearance, still not an overlap. Still-provable.
3. **Barrel chip.** The hazard diamond is legible at 1024 in `palette-terrain`, with its inner
   stroke visible after the 2x to 1x downscale. Still-provable from the crop.
4. **Titlebar.** Wordmark, PAUSED badge and all four circular controls are intact at both sizes,
   with no clipping and no overlap with the hint bar or palette. Still-provable.

## Ranked defects

None. No overlap, clipping or illegibility was visible in any of the six stills, and the tree
rects agree with the pixels. The only findings are the two state-coverage mismatches in the
section above; they limit which named snap state can answer rows 109 and 112, and a still can
show those mismatches by the absence of the target control.
