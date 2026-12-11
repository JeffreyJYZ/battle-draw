# The four unverified screens, captured

A headless evidence pass over the states the 2026-12-11 look pass could not reach:
the result screen, the report chart with a pointer over a sample, the counts panel
folded and expanded with eight brush types, and a running battle.

No fix was made. The only source changes are the five capture scenes and making the
counts panel's thread-local setter visible to a scene.

## What was added

- `result`: the seeded demo battle run to its outcome before the first frame.
- `result-hover`: the same result state with `rune::scene_hover("report-hover-zone")`,
  so the plot's real pointer handler picks the nearest sample and draws the tip.
- `counts-eight`: eight unit types drawn on the left half, counts panel folded.
- `counts-eight-expanded`: the same drawing with `hud::set_expanded(true)`.
- `running-battle`: the seeded battle ticked seven virtual seconds without a renderer,
  then left on the battle screen.

Scenes are in `src/demo.rs` and `src/main.rs`; the capture names match
`--snap-state=result|result-hover|counts-eight|counts-eight-expanded|running-battle`.

## Method

Each capture was written with:

```sh
RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <png> --settle \
  --snap-state=<name> --no-audio
```

The binary is a debug build of the tree at `d2c4175` plus the scenes above. Captures
are 2560 x 1440, 2x the 1280 x 720 logical window. The frontmost application was
Xcode before and after every one of the five captures. No OS screenshot, no
`screencapture`, no `open -a`, no activating launch.

`--no-audio` is new here: the earlier pass noted a headless audio-device error. It
keeps the picture unchanged and the console clean.

`--tree` dumps were taken for the counts and result states, so the pixel readings
below are backed by logical-point rects rather than estimates from a scaled image.

## Coverage

| screen | capture | what it shows |
|---|---|---|
| result, no hover | `docs/research/captures/2026-12-12/result.png` | banner, report card, chart, team panels, three highlight tiles, actions |
| result, chart hover | `docs/research/captures/2026-12-12/result-hover.png` | the same screen with the pointer at the 9 s sample |
| counts folded, 8 types | `docs/research/captures/2026-12-12/counts-eight.png` | seven rows and `+1 more` |
| counts expanded, 8 types | `docs/research/captures/2026-12-12/counts-eight-expanded.png` | eight rows and `Show less` |
| running battle | `docs/research/captures/2026-12-12/running-battle.png` | 7 s into the 18 s demo round, normal mode, four controls, counts 11 and 10 |

Tree dumps: `counts-eight.json`, `counts-eight-expanded.json`, `result-hover.json`,
`running-battle.json`, beside the captures. Crops used while reading are under
`docs/research/captures/2026-12-12/crops/`.

## Findings, in the order a player meets them

### 1. The counts panel runs off the bottom of the window when it has a `+N more` row

Captures: `counts-eight.png`, `counts-eight-expanded.png`; crop
`crops/counts-folded.png`, `crops/counts-expanded.png`.

The folded panel is `rect [14, 554, 137.58, 171]`, so its bottom is 725 against a 720
window: 5 logical points of the panel's bottom padding and its bottom border and
rounded corner are outside the frame. The `+1 more` control itself is
`rect [20, 700, 125.58, 19]`, bottom 719, so the text is fully visible with 1 point
to spare and remains clickable, but the panel it belongs to is clipped.

The expanded panel is `rect [14, 534, 137.58, 191]`, the same 725 bottom, and
`Show less` is `rect [20, 700, 125.58, 19]`. Same clipping, same one-point margin.

The cause is measurable from the two rects: the panel's top comes from
`list_height(listed)`, which counts only the unit rows, while the `count-more` child
is added after them. The control is 19 high, so the content is 19 taller than the top
offset assumed. The panel is bottom-anchored in intent but top-computed from an
under-estimate.

The smaller version of the same arithmetic is visible in the running battle:
`counts` is `[14, 654, 96.98, 50]`, bottom 704, a 16-point bottom inset where
`PANEL_INSET` is 14. Nothing is clipped at two rows, but the panel still sits 2 points
higher than its own constant promises.

This is the first finding because it is met in the editor, before Start: draw more
than seven unit types and the fold control pulls the panel past the window edge. The
control is still usable; the panel around it is not fully drawn.

Reference comparison: `docs/research/screens/05-battle-drawing.png` has the same
bottom-left 14-point inset, the same rounded 10-point panel and the same order of
sprite, bold count, muted name. That crop is `crops/ref05-counts.png`. The reference
has only one row, so it does not exhibit the overflow.

### 2. The result page is white where the bundle dims it

Capture: `result.png`.

The card, banner, chart and actions all read correctly on white. The divergence is the
page colour. The bundle's own report overlay is
`.report{background:rgba(20,18,24,.45)}` (`docs/research/assets/1ba73cf.js`), a 45%
dark scrim across the whole page. The capture's page is `#ffffff`; `result_theme::page`
returns `palette().canvas` and the layout test asserts that white fill.

There is no result-screen reference in `docs/research/screens/`, so this is a
bundle-versus-capture comparison, not two pictures. It may be a deliberate choice: the
card and banner read cleanly on white, and the comments describe the white page as
intentional. Recorded so the choice is not mistaken for an omission. If the report
card is meant to behave like the bundle's modal, this is the one visible colour
difference on the screen.

### 3. The highlight tile text wraps with orphaned words and a lone number

Capture: `result.png`; crop `crops/result-tiles.png`.

All three tiles are inside the card and nothing is clipped. Their text is the bundle's
own forms, and their measured text boxes are `[388, 583.5, 141.34, 32.5]`,
`[569.34, ...]`, `[750.66, ...]`, each two lines.

The first tile reads:

> A red sniper took down
> 5

The second reads:

> 13 fell in 3 seconds, 4s
> in

The third wraps at a word boundary and reads cleanly. So tile 1 orphans a one-digit
number and tile 2 orphans the word `in`. Readable, but the kind of ragged wrap a
player notices after a win. It follows from the 141-point tile width and the reference
templates; it is not missing copy.

### 4. The chart tip is correct; its two sample dots overlap at close counts

Capture: `result-hover.png`; crop `crops/chart-tip.png`.

The tip contents are exactly the reference's three rows:

- `9s`
- red swatch, `Red team`, `9`
- blue swatch, `Blue team`, `8`

Placement is correct. The plot is `[388, 227, 504, 160]`; the tip is
`[645.95, 237, 128, 63]`. Its left edge is 12 points past the snapped sample's
crosshair (x 633.95), it is top-aligned to the plot's top padding, its right edge is
774 against the plot's 892, and its bottom is 300 against the plot's 387. It does not
need to flip and does not leave the plot.

The crosshair line runs from the plot's top padding to the zero axis. The sample dot
for red and blue are drawn at the same x with counts 9 and 8, about 5 points apart, so
the blue dot's white ring covers most of the red dot and the pair reads as one blue
marker with a red crescent. The tip still carries both numbers, so the reading is not
lost, but the chart itself cannot show both samples distinctly at a close count.

### 5. The running battle reads as a mid-fight, not a broken field

Capture: `running-battle.png`; crop `crops/running-controls.png`.

Units are visible on both sides, each has a soft ground shadow, and no sprite is
floating or doubled. The two ranks have not fully collided at 7 s: the left snipers and
the right soldiers are still separate groups, with snipers firing. It reads as an
advance trading shots, not a static or broken frame. The counts panel agrees with the
field, 11 snipers and 10 soldiers, and it is the two-row panel whose 2-point inset
offset is noted under finding 1.

The four controls sit at the editor's content edge (erase at x 953.8, sound ending at
1121.8), and the inert pencil and brush marks are visibly grey against the dark pause
and sound marks. The speaker is the drawn vector, not an emoji.

The only non-unit marks in the field are a few small orange squares, the projectiles.
They have no visible trail or direction cue at this size, so in a still they read as
detached dots. This is a still-image observation, not proof of a motion defect.

Reference comparison: `docs/research/screens/06-team-battle.png` is the held team
screen, not a running fight. It confirms the four-control strip and the same content
edge, and it has no running field to compare against. No reference running battle
exists in `docs/research/screens/`.

## What reads correctly

- The result card fits the page: card `[350, 98, 580, 550]` ends at 648, actions
  `[350, 658, 580, 44]` end at 702, leaving the 16-point page inset below. The banner
  is `[437.83, 18, 404.34, 70]` and is fully inside the page.
- The chart, legend, grid, axis labels, red and blue step lines and end labels all draw
  inside the card at the reference's measurements.
- The team panels, winner badge, totals and highlight icons are all present. The icons
  are the port's brush silhouettes, consistent with the app, not font emoji.
- The counts panel's row order is heaviest first, its sprites are the real brush art,
  and the label and numbers are legible in both states. Only the panel's bottom edge is
  clipped.
- The running battle's controls are the same four as the editor, at the same strip,
  with the same dimming rule for the inert pair.

## Limits of this pass

- No reference capture exists for the result screen, for a folded or expanded counts
  panel with more than one row, or for a running battle. Those three are compared
  against the bundle's CSS and the reference screens' chrome, not against a same-screen
  image.
- The two results below are not defects and were not followed further: the white result
  page, and the projectile squares. Both are recorded so a fix lane can decide.
