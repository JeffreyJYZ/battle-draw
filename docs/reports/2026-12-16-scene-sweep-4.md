# 2026-12-16 fourth scene sweep, after the AI, motion, core-stats, specials and visuals fixes

## Method

Brief: `docs/briefs/2026-12-16-scene-sweep-4.md`. Read-only on tracked source: no source edits, no gate, no
commits, no pushes. Only captures under the gitignored `docs/research/captures/2026-12-16/sweep4/` and this
report were written.

`target/debug/battle-draw` was stale at 12:13:55 against `src/editor/mod.rs` at 17:07:09 (and the 17:04:31
cluster in `src/visuals/`, `src/sim/` and `src/battle/`). It was rebuilt once with `cargo build --quiet`, exit
0. New binary mtime is **17:13:42**, newer than every source file (latest 17:07:09). No gate was run.

The single `SNAP_STATE_TABLE` in `src/demo.rs` was enumerated: **33 names**, one more than sweep3's 32
(`skeleton-boar` is new). Each state was captured from that one binary with
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`; all 33 native
frames are 2560x1440. Each was downscaled with `sips -z 720 1280` and verified at exactly 1280x720.
No state failed to render.

Captures: `sweep4/<state>.png` (native) and `sweep4/1x/<state>.png`. Diff, zoom and evidence sit beside
them in `sweep4/`. Each 1x frame was byte-compared with `sweep3/1x/<state>.png` where one exists:
**11 identical, 21 differing, 1 new**. Difference images use ffmpeg `blend=all_mode=difference` with a 12x
lift (`geq`), and raw peak channel deltas were measured with `signalstats`.

## State ledger

`SAME` / `DIFF` is versus sweep3. Proof is the visible marker read from the 1x frame.

| state | proof the scene applied | vs sweep3 | verdict |
|---|---|---|---|
| paused | PAUSED badge, two clusters, wall strip, 28 Soldier / 18 Sniper chip | DIFF, wall ramp only | clean |
| stats | stats block (units 46, draw 81077), running icon, clusters | DIFF, wall ramp + draw number | clean |
| team | Red/Blue labels, centre divider, START, 14v14 counts | DIFF, wall ramp only | clean |
| team-paused | labels, divider, PAUSED, mixed units and bullets | DIFF, wall ramp + positions | clean |
| drawn | wordmark, Army tab, 28 count, clusters | SAME | clean |
| paused-editor | wordmark, PAUSED, palette, 28 count, empty field by design | SAME | clean |
| terrain-editor | seven terrain rows, count panel, palette, START, wordmark | DIFF, wall ramp only | clean, F1/F5 |
| terrain-field | terrain rows, PAUSED, no palette, water strip intact | DIFF, wall ramp only | clean, F1/F5 |
| moved-palette | palette top-right, START below, 14 units | SAME | clean |
| cursor | small tool ring at centre, palette, 28 count | DIFF, ring colour | clean, F2 |
| cursor-max | tool ring at max radius, 320 count | DIFF, ring colour | clean, F2 |
| cursor-wall | Terrain tab, wall chip, large ring, 240 count, PAUSED | DIFF, ring colour | clean, F2 |
| result | RED TEAM WINS card, 180 plot, both team panels, two buttons | DIFF, new outcome data | clean, F3 |
| result-hover | card plus chart tooltip (8s, 8/9) | DIFF, new tooltip data | clean, F3 |
| counts-eight | dense cluster, counts panel with +1 more | SAME | clean |
| counts-eight-expanded | same, panel expanded to 8 rows | SAME | clean |
| team-many | labels, divider, PAUSED, crowd, counts, magenta debris | DIFF, positions/counts | clean |
| team-many-expanded | same, expanded counts, Show less | DIFF, positions/counts | clean |
| running-battle | running icon, closing units, bullet dash, counts | DIFF, positions/wall | clean |
| bestiary | PAUSED, four Dragons, Cavalry, Alligator, Zombie, Soldier, counts | DIFF, positions/rotations | clean |
| kit-field | PAUSED, grenadier/ninja/mage/necromancer clusters, counts | DIFF, positions | clean |
| audio-error | muted speaker, "__none__" toast, empty field | SAME | clean |
| palette-army | Army tab active, eight army chips | SAME | clean |
| palette-animals | Animals tab active, animal chips | SAME | clean |
| palette-mythical | Mythical tab active, six chips | DIFF, one chip eye pupil | watch, F4 |
| palette-terrain | Terrain tab active, seven terrain chips, 21 count | SAME | clean |
| risen-beasts | labels, result card with risen rows, raised bodies, counts | DIFF, new risen rows | clean, F3 |
| skeleton-boar | RED TEAM WINS card, 180 plot, Skeleton Boar row, bodies | NEW | clean, F3 |
| giant-swing-overhead | PAUSED, 2 Giant chip, club raised above head | DIFF, pose + eye | clean, F4 |
| giant-swing-smash | PAUSED, 2 Giant chip, clubs down at contact | DIFF, pose + eye | clean, F4 |
| giant-swing-rest | PAUSED, 2 Giant chip, rest pose | DIFF, pose + eye | clean, F4 |
| dragon-kick | PAUSED, 1 Dragon chip, tail gathered forward | SAME | clean |
| dragon-bite | PAUSED, Dragon and Soldier chips, jaw gap with teeth | SAME | clean |

## Findings, ranked

**F1, known fix, not a defect. The wall face `FOOT_DARK` 0.82 ramp landed and reads cleanly.**
`diff-terrain-field.png`, `diff-terrain-editor.png`, `diff-paused.png`, `diff-team.png`,
`diff-team-paused.png` and `diff-stats.png` localise their entire change to the wall strip at 1x y=110 to
137 (x=198 to 903 in the terrain scenes, the shorter strip in the others). Raw peak luma delta is 11 in
those six, the smallest in this sweep; nothing outside the wall moved. `zoom-wall-new.png` against
`zoom-wall-old.png` shows the face going from flat grey to a subtle top-to-foot darkening that meets the
dark base without a hard seam. The top edge is unchanged and the crack/chip lines are unchanged. No band,
step or detached edge appears where the ramp meets the chips or ends. A still settles the final gradient;
it cannot settle a ramp seam that only appears under a different wall height or lighting.

**F2, known fix, not a defect. Cursor ring colours changed from grey to black.**
`cursor`, `cursor-max` and `cursor-wall` differ only on the ring. `zoom-ring-cursor-new.png` against
`zoom-ring-cursor-old.png` shows the old medium-grey ring and bluish fill replaced by a black ring around a
neutral light disc (black at 7% over white); the max-radius crop shows the same on the large ring. Ring
geometry, radius, counts (28 / 320 / 240) and the Terrain chip selection are unchanged. No erase-red ring is
exercised by any snap state. The ring is continuous at 1x, with no gap or jagged corner beyond the
neighbour-scaled zoom.

**F3, known fix, not a defect. Result cards now carry risen-unit rows, the 180 plot and scrolling.**
`result`, `result-hover`, `risen-beasts` and the new `skeleton-boar` all show the result card at 1280x720.
`skeleton-boar.png` reads Decisive victory in 37 seconds, a 180-unit / 0s-to-30s standing plot, a Red panel
with Rat 8 to 0, Skeleton Rat 8 to 8, Giant 3 to 3, Necromancer 3 to 3, Boar 2 to 2, **Skeleton Boar 1 to 1**
(fully visible, not clipped), Skeleton Giant 1 to 1 and Skeleton Necromancer 1 to 1, a Blue panel with
Necromancer / Boar / Giant rows and Total 4 to 0, and both NEW BATTLE and CLOSE actions fully visible. The
Red panel shows eight rows ending at the card bottom, which is the expected scroll viewport at this height,
not a clipped row. The bottom stat cards in `result` and `result-hover` are cut by the same card bottom,
also the expected viewport. `result` changed from 13s / 23 to 13 to 17s / 23 to 4 and the tooltip from
7s / 16 / 8 to 8s / 8 / 9: these are the new battle outcome data from the AI, motion and core-stats work,
not a layout defect. `zoom-tooltip-new.png` and `zoom-tooltip-old.png` show the tooltip as a plain rounded
box in both, with no arrow and no overlap of the plot or gridlines. A still proves the row list, plot, panel
alignment and actions; it cannot prove the scroll interaction or the plot's redraw over time.

**F4, watch item, not a proven defect. Eye pupil dart position changed, and no still can attribute the Y.**
On the Mythical palette chip, `zoom-mythical-eye-new.png` shows the one-eyed club creature's pupil sitting
at the very top edge of the eye, partly against the outline, where `zoom-mythical-eye-old.png` has it
centred. On the three Giant scenes the pupil stays in the upper-left quadrant of the eye in both sweeps; the
zoom crops `zoom-eye-giant-swing-overhead-*` and `zoom-eye-giant-swing-smash-*` show at most a couple of
pixels of shift, while the club, body and green blob poses moved much more. This is the Giant eye Y hash
change reaching the small chip icon as well as the battle scene. A still shows only the final pupil
position, not the sim value the hash consumed, so it cannot name a Y destination or say whether the
top-edge pupil on the chip is intended. Flag for a live check, do not call it a defect from these frames.

**F5, unchanged, clean. Water rim soft, no miter spike; ice rim still not exercised.**
The water band at 1x y=188 to 212 and the ice band at y=271 to 287 are byte-identical to sweep3 in both
terrain states; the amplified terrain diffs are black there. `zoom-water-corner.png` and
`zoom-water-right-corner.png` show a soft cyan edge with a rounded inset at both ends, no miter spike,
dark line or gap. `zoom-ice-corner.png` shows only the pale sheet mask, not a four-band rim, because the
fielded ice is one bridged run and the rim is dropped for bridged runs. No clip changed.

**F6, no new defects in the remaining changed scenes.** `bestiary`, `kit-field`, `team-paused`, `team-many`,
`team-many-expanded`, `running-battle` and `stats` differ only in unit placement, rotation or count text
from the motion mass/turn, AI sight/reaction/reach and core-stats work. The magenta fragments in the two
team-many states are field debris, not new stray geometry (they sit outside the crowd and the counts panel
is clear of them). No panel overlaps, missing units, text wrap or empty scene where content is expected.

## Anomalies checked and dismissed

- The 11 byte-identical states inherit sweep3's clean verdict; no katana pixel or rim change reached them.
- `paused`, `team`, `terrain-field`, `terrain-editor` and `stats` have a non-zero diff because of the wall
  ramp only. The raw peak luma of 11 is not a layout change.
- The card bottom clip in `result`, `result-hover`, `risen-beasts` and `skeleton-boar` is the expected
  viewport. The Skeleton Boar row itself is above the clip and fully readable.
- The tooltip in `result-hover` has no arrow in either sweep; the only change is the hovered second value.
- No state shows an erase-red cursor ring, so the erase colour cannot be judged here.

## What the stills cannot settle

- Which Y destination the Giant eye hash selects: the hash input is sim state that a static frame does not
  expose, so neither the chip nor the battle eyes can be attributed beyond "pupil moved".
- Whether the top-edge pupil on the Mythical chip is intended or a regression.
- Water shore drift, rim order over a ripple, and any four-band ice rim or inner-bisector miter: no snap
  state fields an unbridged ice sheet or a ripple.
- Result-card scrolling interaction and 180-plot redraw over time, since only the settled frame is captured.
- Motion timing: katana travel, Giant wind-up travel, Dragon intermediate head/tail phases, Slime gait.

## States not photographed

None. All 33 names in `SNAP_STATE_TABLE` produced a 2560x1440 PNG and a 1280x720 downscale with exit code
0. No source was edited, no gate was run, and nothing was committed or pushed.
