# 2026-12-15 — every scene, one binary, after the six visual changes

## Method

Binary rebuilt once. `target/debug/battle-draw` at 11:53:02 is newer than
`src/visuals/frame.rs` (11:51:47), `src/app_view.rs` (11:03:29), and
`src/sim/necromancer_raise.rs` (00:56:36). Names enumerated from the single
`SNAP_STATE_TABLE` in `src/demo.rs` (27 states). Each state captured one at a
time with `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle
--snap-state=<name>`. Every capture is 2560x1440 from the binary; every 1x copy
was made with `sips -z 720 1280` and verified at exactly 1280x720.

Captures: `docs/research/captures/2026-12-15/sweep/<state>.png` (full res) and
`docs/research/captures/2026-12-15/sweep/1x/<state>.png` (1280x720, the frames
judged below). No state failed to render; no source edits; no gate; no commit.

## State ledger

| state | capture (`1x/`) | proof the scene applied | verdict |
|---|---|---|---|
| paused | paused.png | PAUSED badge, two unit clusters, tree row | clean; matches `2026-12-14/1x-paused.png` |
| stats | stats.png | top-left stats block (units 46, draw 80471), running icon | clean; same figures as `2026-12-14/stats-block.png` |
| team | team.png | Red/Blue labels, centre divider, START, 14v14 counts | clean; no same-state 12-14 capture |
| team-paused | team-paused.png | labels, divider, PAUSED badge, mixed units and bullets | clean; matches `2026-12-14/1x-team-paused.png` |
| drawn | drawn.png | wordmark, palette with Army tab, 28 count, unit clusters | clean; no same-state 12-14 capture |
| paused-editor | paused-editor.png | wordmark, PAUSED badge, palette, 28 count; empty field expected | clean; earlier captures exist at other sizes |
| terrain-editor | terrain-editor.png | seven terrain rows, left count panel, palette, START | clean; mine row art moved vs 12-14, see F4 |
| terrain-field | terrain-field.png | terrain rows, PAUSED badge, no palette | clean; matches `2026-12-14/terrain-field-1x.png` |
| moved-palette | moved-palette.png | palette relocated top-right, START below it, 14 units | clean; no same-state 12-14 capture |
| cursor | cursor.png | small tool ring at centre, palette, 28 count | clean; ring fits canvas; no same-state 12-14 capture |
| cursor-max | cursor-max.png | tool ring at max radius, 320 count | clean; ring not clipped; no same-state 12-14 capture |
| cursor-wall | cursor-wall.png | Terrain tab, wall chip selected, large ring, 240 count | clean; ring same size as `2026-12-14/cursor-wall-1x.png`; PAUSED badge now present |
| result | result.png | RED TEAM WINS banner, card, scrim, tree in field | clean; scrim new vs `2026-12-14/result.png`, see F1 |
| result-hover | result-hover.png | card plus chart tooltip (7s, 16/8) | clean; tooltip overlaps chart by design |
| counts-eight | counts-eight.png | dense cluster, counts panel with +1 more | clean; matches `2026-12-14/1x-counts-eight.png` |
| counts-eight-expanded | counts-eight-expanded.png | same, panel expanded to 8 rows | clean; matches `2026-12-14/1x-counts-eight-expanded.png` |
| team-many | team-many.png | labels, divider, PAUSED, large crowd, counts panel | clean; magenta fragments also in `2026-12-14/1x-team-many.png` |
| team-many-expanded | team-many-expanded.png | same, expanded counts | clean; matches `2026-12-14/1x-team-many-expanded.png` |
| running-battle | running-battle.png | running icon, units closing, bullet dash | clean; matches `2026-12-14/1x-running-battle.png` |
| bestiary | bestiary.png | PAUSED, dragons/cavalry/alligator/zombie/soldier, counts panel | clean; comparable to `2026-12-14/shadow-scenes/bestiary-1x.png` |
| kit-field | kit-field.png | PAUSED, grenadier/ninja/mage/necromancer clusters, counts | clean; blades readable, see F5 |
| audio-error | audio-error.png | muted speaker, `no output device named "__none__"` toast | clean; empty field expected |
| palette-army | palette-army.png | Army tab active, eight army chips | clean; comparable to `2026-12-14/palette-tabs-pass/army-1280.png` |
| palette-animals | palette-animals.png | Animals tab active, animal chips | clean; comparable to `.../animals-1280.png` |
| palette-mythical | palette-mythical.png | Mythical tab active, six chips (pink Slime chip among them) | clean; no fielded Slime, see F6 |
| palette-terrain | palette-terrain.png | Terrain tab active, seven terrain chips, 21 count | clean; comparable to `2026-12-14/palette-terrain-1x.png` |
| risen-beasts | risen-beasts.png | labels, divider, PAUSED, raised bodies with milky eyes, counts | clean; see F3 |

## Findings, ranked

These are observations of the six changes in situ. None is a new defect. Each
says what a still can prove and what needs motion.

**F1 — Result overlay (still-provable, confirmed).** New `result.png` and
`result-hover.png` show the card over a grey scrim, with a tree visible at the
bottom-left of the field. `2026-12-14/result.png` had a white background, so the
scrim is the change. The only mark behind the scrim is that tree, which is field
content, matching the 2026-12-15 left-edge finding (#104). No stray dark
fragment, no clipped card, both bottom buttons fully visible. The freeze from
the last field frame is a still property, fully provable here.

**F2 — Contact shadow (still-provable, confirmed).** Full-res crops of `paused`
and `risen-beasts` show soft grey ellipses under units, proportional to body
width, not bars and not absent. Present in the 12-14 shadow-scene captures too,
so the change is composed into every scene that has units, including
`running-battle`, `team-many`, `bestiary`, `kit-field`, `result`.

**F3 — Raised bodies keep their own silhouettes (still-provable, confirmed).**
`risen-beasts` full-res crop shows the raised giants as pink rounded bodies with
stub legs and one large milky white eye, and the raised boar keeping its boar
shape with visible ribs/teeth; the green zombie has milky eyes and exposed ribs.
`2026-12-14/risen-beasts-1x.png` shows the same kept-body shapes. The red Zombie
count moved 9 to 1, which is scene data, not a rendering regression. A live
unit being raised, and the eye/rib reveal during the raise, need motion.

**F4 — Terrain preview cap (partly still-provable).** In `terrain-editor` the
mine row now renders as small dark circle stamps; in `2026-12-14/terrain-editor-1x.png`
that row was a green scalloped band. The barrel row stays small brown stamps.
The left count panel is unchanged at 25/17/17/37/22/39/23, so the change is in
preview art, not counts. `cursor-wall` and `cursor` show the tool ring at brush
240 and 28 respectively; neither ring is clipped. The exact diameter equality
between the preview stamp and the stamp that lands is a code/test claim
(`terrain_stamp_radius`), not something a still proves; the landing itself
needs interaction.

**F5 — Katana 0.10 (still-provable for readability, not for swing).** Full-res
crop of `kit-field` shows the ninjas' blades as thin grey diagonals with red
headbands, readable at 1x. This matches `2026-12-14/shadow-scenes/kit-field-1x.png`
and the 0.10 width capture. The swing arc needs motion.

**F6 — Slime coil-only gait (needs motion; no scene covers it).** No
`--snap-state` fields a Slime. `demo.rs` has no Slime reference; the only Slime
visible in this sweep is the pink chip in `palette-mythical`. The gait change
therefore cannot be judged from any still. Verifying that a walking Slime coils
without bouncing needs a scene with a fielded Slime and motion.

## Anomalies checked and dismissed

- Magenta fragments in `team-many` and `team-many-expanded` are identical to
  those in `2026-12-14/1x-team-many.png`; field debris, not new strays.
- The top-edge clipped units in `team-many` and `risen-beasts` are present in
  their earlier captures; scene framing, not new clipping.
- Empty fields in `paused-editor`, `audio-error`, `cursor`, `cursor-max`,
  `cursor-wall`, and the three palette states are the editor states by design,
  not missing units.
- The PAUSED badge newly present in `cursor-wall` is a scene-setup difference
  from `2026-12-14/cursor-wall-1x.png`, not an overlap or missing panel.

## States not photographed

None. All 27 names in `SNAP_STATE_TABLE` produced a 2560x1440 PNG and a
1280x720 downscale with exit code 0.
