# 2026-12-13 — editor look pass: stepper verdict, scene by scene

Captures: `docs/research/captures/2026-12-13/` (2560×1440 PNG, 2× the 1280×720 logical canvas; coordinates below are PNG pixels, logical = px ÷ 2). Crops: `crops/editor-pass/`. Every capture one at a time with `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`. Read-only: no source edits, no builds, no commits.

## Binary freshness

`target/debug/battle-draw` is 2026-12-13 22:11:39. It is newer than every editor-relevant source: `src/demo.rs` and `src/main.rs` 21:26:40, newest `src/ui/` file (`chip/terrain_props.rs`) 18:49:31, `src/editor/history.rs` 14:03:58, `src/ui/palette/history.rs` 15:45:43. Strictly, the binary is not newer than the whole tree: `src/sim/attack_fire.rs` (22:15:15) and test files up to 22:19:50 postdate it. Those are sim logic and tests, not editor chrome, so the pictures below are trustworthy for the editor; they say nothing about sim behaviour after 22:11.

## Load-bearing question: does the brush-size stepper tell the truth?

No. Measured from the captures (ring scan along y=720 through centre 1280,720; dot scan along y=1370):

| scene | stepper number | stepper dot | ring diameter measured | ring diameter nominal (2×size) |
|---|---|---|---|---|
| `cursor` (default) | 14 | 16px = 8 logical | 60px = 30 logical | 28 |
| `cursor-max` | 160 | 40px = 20 logical | 644px = 322 logical | 320 |
| `cursor-wall` | 160 | 40px = 20 logical | 484px = 242 logical | 240 (0.75 factor) |

The ~2 logical over nominal is the 1.5pt ring stroke. Wall/max ratio measured 484/644 = 0.751, the code's 0.75 wall factor.

Three separate failures:

1. **The number is a radius, the ring is a diameter.** 14 claims a brush a player reads as 14 wide; the ring drawn is 28 wide. At max, 160 vs 320. The number is exactly half the painted ring for every non-wall tool.
2. **For the wall tool the number is simply false.** `cursor-max` and `cursor-wall` stepper crops are pixel-identical (crops `stepper-max.png` vs `stepper-wall.png`, same file size 32k): both read 160 with a full 20-logical dot. The wall ring's radius is 120, not 160. Nothing on screen changes when the ring shrinks 25%.
3. **The dot is not a scale drawing of anything.** It runs 4→20 logical on a square-root curve (`src/ui/pills.rs` `dot_diameter`). At default it is 8 logical against a 28 ring (29%); at max, 20 against 320 (6%). Going 14→160 multiplies the ring 11.4× and the dot only 2.5×. It reads as a level meter, not a brush preview, and its growth understates the ring's growth everywhere in the middle of the range.

What the stepper gets right: at max the `+` button correctly loses its blue tint and pointer cursor (`stepper-max.png`), and at default both buttons read live. The limit state is honest; the size is not.

## `paused` — not the empty editor

The brief names `paused` as the empty editor. It is not: `SnapState::Paused` is `demo_state(false)` with `paused = true`, a paused battle with both armies, wall and trees on the field, counts panel bottom-left (28 Soldier / 18 Sniper), and battle chrome (back arrow, play, step). Judge nothing about the empty editor from this file. The empty editor is `paused-editor`, below. No defect in either beyond the PAUSED pill note under `paused-editor`.

## `paused-editor` — the empty editor

Right: blank canvas; no counts pill bottom-left (correctly absent with no units); no START; palette on Army with Soldier selected; stepper at default 14 with both buttons live; Team battle toggle off, knob left on grey track. Disabled undo/redo in the palette header paint muted (see defect 2: they paint muted here too, correctly, but they also paint muted everywhere else).

Wrong: `docs/research/captures/2026-12-13/paused-editor.png`, and crop `crops/editor-pass/hint-paused.png`. The PAUSED pill sits centred at PNG x≈1215–1345, y≈100–140, directly on the hint line (y≈105). It covers "more · Sp" of "Tab for more · Space to pause", which reads "Tab for m[PAUSED]ce to pause". The pill is centred on the same y as the hint text it obscures.

## `drawn` — a drawn army

Right: START is the clear primary — the only saturated object on screen, 133×44 logical red pill at PNG x≈1145–1415, y≈1110–1200, sitting just above the palette with a small gap (crop `start-above-palette.png`). Counts pill populated bottom-left. Hierarchy reads: START first, palette second, stepper/toggle bottom-right quiet, undo/redo smallest in the palette header. It does not read as five equal corners.

Wrong:

- Undo does not read live. The scene comment in `src/demo.rs` says strokes are recorded through history "so the drawn scene's undo button reads live instead of disabled". Measured: in `drawn.png` the undo glyph's darkest pixel in PNG x1415–1545, y1235–1325 is luminance 140.0, RGB (140,140,140) — exactly the disabled ink `#8c8c8c`. Zero pixels below luminance 120 in either history button, in `drawn` or in `paused-editor`. The enabled ink `#3f4247` (luminance ~66) paints fine elsewhere in the same capture (topbar pencil glyph reaches 65.7; active Army tab reaches 47), so the measurement is sound and the buttons never paint it. Crops `palette-header-drawn.png` vs `palette-header-empty.png` are visually indistinguishable in the header's top-right pair. The code path (`history_ink(enabled)` → `p.icon` when `can_undo()`) reads correct; somewhere between that branch and the rasteriser the enabled ink is lost. A player cannot tell undo is available.
- START is centred on the screen (centre logical x=640), the palette is centred in the aspect-fit content rect (centre logical x≈566 in the capture). START therefore sits ~74 logical points right of the palette's centre, over its right third (crop `start-above-palette.png`). Noticeable when looking for the alignment; minor.

## `cursor` — default ring

Ring centred at PNG (1280,720), measured diameter 60px (30 logical, 28 nominal + stroke). Stepper reads 14 with an 8-logical dot (crop `stepper-default.png`). The ring reads cleanly as a cursor: thin grey outline, faint blue 7% disc. The only problem is the stepper's claim, covered above: number is the radius, dot is 29% of the ring.

## `cursor-max` — largest ring

Ring measured 644px (322 logical) across the centre of the canvas. Two readings: the pale tinted disc at this size dominates the middle of the screen and at full-frame glance reads as a drawn blob rather than a cursor; only the thin outline says "cursor". And the stepper defect at its sharpest: a 20-logical dot and "160" under a 320 ring (crop `ring-max.png`, `stepper-max.png`). The `+` disable reads correctly.

## `cursor-wall` — wall tool at max

Ring measured 484px (242 logical), visibly and measurably 75% of `cursor-max`. Stepper pixel-identical to `cursor-max`: 160, full dot, `+` dimmed (crop `stepper-wall.png`). Worse, nothing else on screen explains the smaller ring: the scene sets `selected_brush = 22` (wall) but leaves the palette on the Army tab, so the Army chip row shows no selected tile at all (`cursor-wall.png` bottom centre: eight Army chips, none boxed). In live play, picking the wall chip presumably switches tab and shows the selection; in this capture the only selected-tool evidence is missing, so the ring shrink reads as the stepper lying for no visible reason. Both facts belong in the defect list: the scene gap, and the real one — even with the Terrain tab showing the wall selected, the stepper still claims 160.

## `palette-army`

Selected Soldier tile reads clearly: blue border, pale fill, bright blue soldier (crop `palette-header-drawn.png` chips row). Eight chips fill the row. Header's six items (Army, Animals, Mythical, Terrain, undo, redo) fit without clipping; undo/redo clear of the tabs at the panel's right edge. Tab active state (pale pill behind Army) reads.

## `palette-animals`

Selected first chip (boar) tile reads the same way. Eight animal chips fill the panel. Chips are small and low-contrast at full-frame scale (grey mouse, grey elephant figure) but legible in crop. No layout defect.

## `palette-mythical`

Selected first chip (green creature) tile reads. Six chips only, and the panel keeps the eight-chip width: roughly the right quarter of the chip row inside the panel is empty white (crop `mythical-chips.png`). The panel does not shrink to content, so the Mythical tab looks unfinished next to Army/Animals. Chip sizes also vary more here — the dragon is a long flat shape, the pink blob round and low — though baselines hold.

## `palette-terrain`

Selected wall tile reads (blue border + pale fill), but the wall chip itself is a plain dark rounded bar: inside the selected tile it reads as a minus sign or a slider track end, the least identifiable chip in any row (crop `terrain-chips.png`).

The seven terrain chips do not read as one set with the unit chips, and only partly as one set among themselves. The terrain art uses thick black outlines and flat saturated fills against the unit chips' thin grey outlines and pastel fills — switching tabs changes drawing style, not just subject. Within the row, optical sizes jump around: water drop and tree stand tall, the ice cube is mid-size, the disc (mine?) is a flat wide ellipse, the banana sits small and low, the barrel a narrow vertical red rect. Baselines are not optically aligned; the banana and disc look like they belong to a smaller icon set dropped into the row. The brief's "four terrain chips whose art just changed" — the row now shows seven, and whatever changed, the row reads as two styles stacked: bold pictograms (drop, cube, tree, barrel) and flat side-view objects (wall bar, disc, banana).

## `moved-palette` — palette dragged to (820, 90)

Right: the panel clamps inside the window; at top-right (PNG x≈1640–2455, y≈180–340) it clears the topbar circles with a small gap and does not overlap them (crop `moved-palette-topright.png`). Header undo/redo stay inside the panel. Counts pill and stepper/toggle stay anchored bottom; no clipping anywhere.

Wrong: START does not follow the palette. START is anchored to the viewport bottom-centre (`src/editor/chrome.rs` `start_button`), independent of `palette_pos`. With the palette at top-right, START floats alone at bottom-centre, ~500 logical points from the panel it belongs to (`moved-palette.png`). In the default layout START reads as the palette's primary button; dragged, it reads as an orphaned control in empty canvas. The association the hierarchy depends on is positional, and dragging breaks it.

## `team` — the toggle-on state is not in this scene

`SnapState::Team` is `demo_state(true)`: team battle on, then `start_battle()`. The capture (`team.png`) is the battle placement screen — Red team / Blue team labels, dashed midline, team-split counts panel bottom-left — with START over the midline at bottom-centre. The editor chrome (palette, stepper, Team battle toggle) is not drawn, so the toggle-on editor state cannot be judged from any capture in this pass. What is visible reads well: the team counts panel splits cleanly (14 Soldier / 9 Sniper per side) and the midline passes behind START without either obscuring the other badly. If the toggle-on look matters, a scene is needed that renders the editor with `team_battle = true` and no battle started.

## Ranked defects (player notices first)

1. **The brush stepper misstates the brush, worst for the wall.** Number is the radius (half the ring diameter for normal tools: 14 vs 28, 160 vs 320 measured); for the wall it claims 160 while the ring radius is 120, and the stepper is pixel-identical between max and wall (`stepper-max.png` ≡ `stepper-wall.png`) while the rings differ 25%. The dot (sqrt scale, 8→20 over a 28→320 ring) compounds it: it grows 2.5× while the ring grows 11.4×. Measured, not eyeballed: ring diameters 60px / 644px / 484px at PNG centre; dot widths 16px / 40px / 40px at y=1370.
2. **Enabled undo is invisible.** Drawn-scene undo paints the disabled ink (`#8c8c8c`, luminance 140, zero pixels below 120) identically to disabled redo and to the empty editor. The scene was built to show it live; it does not. Players get no signal that undo exists except by pressing it.
3. **Dragged palette orphans START** (`moved-palette.png`): START stays viewport-anchored at bottom-centre while the palette sits top-right. The primary action detaches from its panel.
4. **PAUSED pill covers the hint line** in `paused-editor.png` (x≈1215–1345, y≈100–140 PNG): "Tab for more · Space to pause" is partially hidden behind the pill.
5. **In `cursor-wall.png` nothing on screen shows the wall tool selected** (Army tab up, no chip boxed), so the 25% smaller ring has no visible cause. Partly a scene-construction gap; the underlying stepper falsehood (defect 1) stands regardless.
6. **Mythical tab panel carries ~25% dead space** (`mythical-chips.png`): six chips in an eight-chip panel width.
7. **Terrain chips are a second art style** (crop `terrain-chips.png`): thick black outlines and saturated flat fills against the unit chips' pastel thin-outline style, uneven optical sizes and baselines within the row, and the selected wall chip reads as a plain dark bar.
8. **START sits off-centre over the palette** by ~74 logical points (screen-centred vs content-centred panel), visible in `start-above-palette.png`.
9. **Editor top strip: pause and speaker paint muted** (luminance 140, `#8c8c8c`) while pencil/brush paint full icon ink (66) in the same capture, and in battle the speaker paints full ink. The speaker therefore looks switched off while sound is on, and pause looks disabled while Space works. Consistent with the code's "inert treatment" for editor top-strip buttons, but the affordance misleads.
10. **At max size the cursor disc reads as a drawn blob** (`cursor-max.png`, `ring-max.png`): a 322-logical pale disc filling the canvas centre, held only by a 1.5pt outline.

## Coverage gaps in this pass

- No scene renders the editor with the Team battle toggle on (`team` is battle placement). Toggle-on look unjudged.
- No minimum-size cursor scene: stepper at MIN (minus dimmed, dot at 4) unjudged.
- No redo-enabled scene (draw → undo): redo's live ink unjudged, though undo's measured muted paint suggests the pair shares the fault.
- `paused` in the brief does not name the empty editor; the empty editor is `paused-editor`. Brief needs fixing so the next pass captures by the names the code uses.
