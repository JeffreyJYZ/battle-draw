# 2026-12-15 third scene sweep, after the rim and naming changes

## Method

Brief: `docs/briefs/2026-12-15-scene-sweep-3.md`. Read-only: no source edits, no gate, no commits, no pushes.

The first capture loop failed before writing any frame because zsh does not word-split an unquoted
string, so the whole state list was passed as one state name. The loop was rerun with an explicit
list and completed cleanly. This cost no source change and no extra binary build.

`target/debug/battle-draw` was rebuilt once with `cargo build --quiet`. Its mtime is 22:13:27,
newer than `src/battle/terrain_ice_rim.rs` (21:13:34), `src/battle/terrain_water_rim.rs` (21:32:46)
and `src/ui/result_state.rs` (21:13:34). The build was needed because two ice sheen sources had
mtime 22:04, later than the previous binary. No gate was run.

The single `SNAP_STATE_TABLE` in `src/demo.rs` was enumerated, 32 names. Each state was captured
one at a time with `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle
--snap-state=<name>`. All 32 native frames are 2560x1440. Each 1x frame was made with
`sips -z 720 1280` and verified at exactly 1280x720. No state failed to render.

Captures: `docs/research/captures/2026-12-15/sweep3/<state>.png` and
`docs/research/captures/2026-12-15/sweep3/1x/<state>.png`. Diff, zoom and contact-sheet evidence
sits beside them in `sweep3/`.

Each 1x frame was compared byte-for-byte with `sweep2/1x/<state>.png`. 18 states are identical.
14 differ. Difference images use `blend=all_mode=difference` with a 12x luma lift; raw peak
channel deltas were measured with `signalstats`. Every difference was traced to either the new
water rim or the katana blade and guard refinements that landed after the second sweep. Contact
sheets `sweep3/contact-a.png` and `sweep3/contact-b.png` were read for an all-state visual pass.

## State ledger

`DIFF` means not byte-identical to sweep2. Proof is the visible marker that the named scene was
actually drawn, read from the 1x frame.

| state | proof the scene applied | vs sweep2 | verdict |
|---|---|---|---|
| paused | PAUSED badge, two unit clusters, tree row, 28 Soldier / 18 Sniper chip | identical | clean |
| stats | top-left stats block (units 46, draw 80471), running icon, unit clusters | identical | clean |
| team | Red/Blue labels, centre divider, START, 14v14 counts | identical | clean |
| team-paused | labels, divider, PAUSED badge, mixed units and bullets | identical | clean |
| drawn | wordmark, Army palette tab, 28 count, unit clusters | katana pixels | clean, see F2 |
| paused-editor | wordmark, PAUSED badge, palette, 28 count, empty field by design | katana pixels | clean, see F2 |
| terrain-editor | seven terrain rows, left count panel, palette, START, wordmark | water rim outline | clean, see F1 and F3 |
| terrain-field | terrain rows, PAUSED badge, no palette, water strip intact | water rim outline | clean, see F1 and F3 |
| moved-palette | palette relocated top-right, START below it, 14 units | katana pixels | clean, see F2 |
| cursor | small tool ring at centre, palette, 28 count | katana pixels | clean, see F2 |
| cursor-max | tool ring at max radius, 320 count | katana pixels | clean, see F2 |
| cursor-wall | Terrain tab, wall chip selected, large ring, 240 count, PAUSED badge | identical | clean |
| result | RED TEAM WINS banner, card over grey scrim, tree at bottom-left, both buttons | identical | clean, see F4 |
| result-hover | card plus chart tooltip (7s, 16/8) | identical | clean, see F4 |
| counts-eight | dense cluster, counts panel with +1 more | katana pixels | clean, see F2 |
| counts-eight-expanded | same, panel expanded to 8 rows | katana pixels | clean, see F2 |
| team-many | labels, divider, PAUSED, large crowd, counts panel, magenta debris | katana pixels | clean, see F2 |
| team-many-expanded | same, expanded counts | katana pixels | clean, see F2 |
| running-battle | running icon, units closing, bullet dash, 9 Soldier / 15 Sniper | identical | clean |
| bestiary | PAUSED, four Dragons, Cavalry, Alligator, Zombie, Soldier, counts panel | identical | clean |
| kit-field | PAUSED, grenadier/ninja/mage/necromancer clusters, counts | katana pixels | clean, see F2 |
| audio-error | muted speaker, no output device named "__none__" toast, empty field | katana chip pixel | clean, see F2 |
| palette-army | Army tab active, eight army chips | katana chip pixel | clean, see F2 |
| palette-animals | Animals tab active, animal chips | identical | clean |
| palette-mythical | Mythical tab active, six chips including pink Slime chip | identical | clean |
| palette-terrain | Terrain tab active, seven terrain chips, 21 count | identical | clean |
| risen-beasts | labels, divider, PAUSED, raised bodies with milky eyes, counts panel | identical | clean |
| giant-swing-overhead | PAUSED, 2 Giant chip, left club raised above the head | identical | clean |
| giant-swing-smash | PAUSED, 2 Giant chip, both clubs down at ground contact | identical | clean |
| giant-swing-rest | PAUSED, 2 Giant chip, rest pose | identical | clean |
| dragon-kick | PAUSED, 1 Dragon chip, tail gathered forward and lifted | identical | clean |
| dragon-bite | PAUSED, 1 Dragon and 1 Soldier chips, head down, white jaw gap with teeth | identical | clean |

## Findings, ranked

**F1, new visible change, not a defect. A still shows the water rim edge quality, not its motion.
The banded water rim landed.** `diff-terrain-editor.png` and `diff-terrain-field.png` trace a thin
outline around the whole water strip at 1x y=188 to 212, with no change in the strip interior. The
raw peak channel delta is 45 in `terrain-editor` and 43 in `terrain-field`. This is the banded
smoothstep replacing the older flat stroke, not a new band or a shifted strip. The 16x corner
crops `zoom-water-corner.png` and `zoom-water-right-corner.png` show a soft cyan fade on the top,
bottom, left and right edges. Both corners meet with a rounded inset. No spike, seam, gap or dark
hard line appears at either corner, so the inset band stroke does not show a miter bug here. A
still settles the final edge and corner shape. It cannot settle shore drift over time or rim order
over a ripple, because no snap state carries a ripple.

**F2, new visible change, not a defect. A still shows the final pixels, not the blade travel.
Katana refinements reached every place a katana is drawn.** Twelve non-terrain states differ from
sweep2 only by a few pixels on tiny katana blades and guards, and one katana chip icon. The
amplified crops `zoom-diff-counts.png` and `zoom-diff-stepper.png` locate the marks on diagonal
blades and on the small sword icon at 1x x=750, y=675. Raw peak channel deltas are 31 to 53,
highest in `team-many` and `team-many-expanded`. The matching visual crops `zoom-counts-new.png`
and `zoom-counts-old.png` are identical to the eye at 1x, as are the two stepper crops. These trace
to the katana blade and guard commits between the two sweeps, not to the rim work. No blade is
clipped, detached or drawn over a panel. A still proves the shipped blade and guard pixels. The
swing path and contact timing need motion.

**F3, ice rim not exercised by these stills. A still cannot show it.** The ice row at 1x y=271 to
287 is byte-identical to sweep2 in both terrain states. Its region YMAX on the amplified difference
is 0. `src/battle/terrain_layer.rs:59-82` drops the rim for bridged runs of ice dabs, and the
editor stroke that both terrain states field is one continuous bridged run. The soft pale edge
visible in `zoom-ice-corner.png` and `zoom-ice-right-corner.png` is the sheet mask itself, not the
four-band rim. No `SNAP_STATE_TABLE` state fields an isolated ice sheet with its rim on, so these
captures can prove neither the four-band ramp nor the inner-bisector miter. That needs a scene with
a single unbridged ice dab or a live battle with an isolated sheet.

**F4, result naming still not visible. A still cannot show it.** `result` and `result-hover` are
byte-identical to sweep2. The result card crop `zoom-result-rows.png` reads Red Team Soldier
14 to 4, Sniper 9 to 9, Total 23 to 13, and Blue Team Soldier 14 to 0, Sniper 9 to 0, Total 23 to
0. No `Skeleton <base>` row appears. `scene_result` runs a demo battle to an outcome, and that
battle ends with no surviving risen unit to key a risen row. No snap scene fields a risen unit on a
result card, so the `Skeleton <base>` text cannot be judged here. The result cards are otherwise
clean: no clipped row, no stray fragment behind the scrim, and the single tree behind the scrim is
unchanged.

**F5, no change. A still settles it.** The 18 byte-identical states include every Giant, Dragon,
bestiary, palette and team scene with no katana or terrain change. Their contact-sheet frames match
sweep2, with no clipping, overlap, missing panel or empty scene where content is expected.

## Anomalies checked and dismissed

- The magenta fragments in `team-many` and `team-many-expanded` are still field debris. The only
  difference in those frames is on katana pixels, not on the debris.
- The grey scrim, chart and tree in the two result states are unchanged.
- Empty fields in `paused-editor`, `audio-error`, `cursor`, `cursor-max`, `cursor-wall` and the four
  palette states are editor scenes by design. No missing units.
- The small mark at 1x x=750, y=675 in the non-terrain differences is a katana icon, not a new
  stray fragment. Its shape is confirmed in `zoom-diff-stepper.png`.
- The water outline in the two terrain differences follows the strip exactly. No stroke extends
  into the white field or into the other terrain rows.

## What the stills cannot settle

- The four-band ice rim and its corner miter, because both terrain rows are bridged and drop the
  rim by design.
- Shore drift ending and rim over ripple order, both motion or scene dependent.
- `Skeleton <base>` on a result card, because no snap state reaches a result with a risen survivor.
- Katana swing travel and contact timing, Giant wind-up travel, Dragon intermediate head and tail
  phases, and Slime gait, all inherited from earlier sweeps.

## States not photographed

None. All 32 names in `SNAP_STATE_TABLE` produced a 2560x1440 PNG and a 1280x720 downscale with
exit code 0. No source was edited, no gate was run, and nothing was committed or pushed.
