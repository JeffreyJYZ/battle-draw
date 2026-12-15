# 2026-12-15 second scene sweep, after the Giant, Dragon and water changes

## Method

Binary rebuilt once with `cargo build --quiet`. `target/debug/battle-draw` at 13:52:49 is newer
than all three named sources: `src/visuals/giant_club.rs` (12:38:10),
`src/visuals/dragon_jaw.rs` (13:50:58) and `src/battle/terrain_water.rs` (12:55:52). Names were
enumerated from the single `SNAP_STATE_TABLE` in `src/demo.rs`, now 32 states (27 from the first
sweep plus five new). Each state was captured one at a time with
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`.
All 32 native captures are 2560x1440, and every 1x copy was made with `sips -z 720 1280` and
verified at exactly 1280x720. No state failed to render.

Captures: `docs/research/captures/2026-12-15/sweep2/<state>.png` (native) and
`docs/research/captures/2026-12-15/sweep2/1x/<state>.png` (1280x720, the frames judged here).
Extra crops and difference images used as evidence sit in `sweep2/`. To isolate changes, each
1x frame was compared byte-for-byte with `sweep/1x/<state>.png` from the first sweep. 23 of the
27 repeated states are byte-identical. Four are not: `palette-mythical`, `risen-beasts`,
`terrain-editor` and `terrain-field`. Difference images made with `ffmpeg` show that
`palette-mythical`, `terrain-editor` and `terrain-field` differ only by one or two pixels of
time-driven wave phase, while `risen-beasts` differs by three new clubs.

Read-only brief: no source edits, no gate, no commits, no pushes.

## State ledger

`vs sweep` means comparison with `docs/research/captures/2026-12-15/sweep/1x/<state>.png`.

| state | proof the scene applied | vs sweep | verdict |
|---|---|---|---|
| paused | PAUSED badge, two unit clusters, tree row, 28 Soldier / 18 Sniper chip | byte-identical | clean |
| stats | top-left stats block (units 46, draw 80471), running icon, unit clusters | byte-identical | clean |
| team | Red/Blue labels, centre divider, START, 14v14 counts | byte-identical | clean |
| team-paused | labels, divider, PAUSED badge, mixed units and bullets | byte-identical | clean |
| drawn | wordmark, palette with Army tab, 28 count, unit clusters | byte-identical | clean |
| paused-editor | wordmark, PAUSED badge, palette, 28 count, empty field by design | byte-identical | clean |
| terrain-editor | seven terrain rows, left count panel, palette, START, wordmark | two 1px wave-phase dots | clean |
| terrain-field | terrain rows, PAUSED badge, no palette, water strip intact | two 1px wave-phase dots | clean |
| moved-palette | palette relocated top-right, START below it, 14 units | byte-identical | clean |
| cursor | small tool ring at centre, palette, 28 count | byte-identical | clean |
| cursor-max | tool ring at max radius, 320 count | byte-identical | clean |
| cursor-wall | Terrain tab, wall chip selected, large ring, 240 count, PAUSED badge | byte-identical | clean |
| result | RED TEAM WINS banner, card over grey scrim, tree at bottom-left, both buttons | byte-identical | clean |
| result-hover | card plus chart tooltip (7s, 16/8) | byte-identical | clean |
| counts-eight | dense cluster, counts panel with +1 more | byte-identical | clean |
| counts-eight-expanded | same, panel expanded to 8 rows | byte-identical | clean |
| team-many | labels, divider, PAUSED, large crowd, counts panel, magenta debris | byte-identical | clean |
| team-many-expanded | same, expanded counts | byte-identical | clean |
| running-battle | running icon, units closing, bullet dash, 9 Soldier / 15 Sniper | byte-identical | clean |
| bestiary | PAUSED, four Dragons, Cavalry, Alligator, Zombie, Soldier, counts panel | byte-identical | clean; jaw cut intact, see F3 |
| kit-field | PAUSED, grenadier/ninja/mage/necromancer clusters, counts | byte-identical | clean |
| audio-error | muted speaker, no output device named "__none__" toast, empty field | byte-identical | clean |
| palette-army | Army tab active, eight army chips | byte-identical | clean |
| palette-animals | Animals tab active, animal chips | byte-identical | clean |
| palette-mythical | Mythical tab active, six chips including pink Slime chip | one tiny mark under 2px, visually identical | clean |
| palette-terrain | Terrain tab active, seven terrain chips, 21 count | byte-identical | clean |
| risen-beasts | labels, divider, PAUSED, raised bodies with milky eyes, counts panel | three new clubs on blue Giants | new, not a defect, see F1 |
| giant-swing-overhead | PAUSED, 2 Giant chip, left club raised above the head | new state | clean; club raised, see F2 |
| giant-swing-smash | PAUSED, 2 Giant chip, both clubs down at ground contact | new state | clean; club down, see F2 |
| giant-swing-rest | PAUSED, 2 Giant chip, rest pose | new state | clean; unchanged, see F2 |
| dragon-kick | PAUSED, 1 Dragon chip, tail gathered forward and lifted | new state | clean; tail curled, see F3 |
| dragon-bite | PAUSED, 1 Dragon and 1 Soldier chips, head down, white jaw gap with teeth | new state | clean; jaw cut, see F3 |

## Findings, ranked

**F1, new visible change, not a defect. A still shows it fully.
`risen-beasts` now draws clubs on all three blue Giants.** The
`sweep2/risen-beasts-blue-crop.png` crop shows three brown shafts with green heads held in the
Giants' hands. `sweep2/risen-beasts-blue-old-crop.png` from the first sweep shows the same Giants
with no clubs. This is a scene-wide consequence of the Giant club change reaching every Giant, not
only the three swing scenes. The shapes are proper clubs, none is clipped, and no stray dark
fragment appears. One lower club crosses a nearby rat, which reads as contact between units, not
an overlap error. Giants canonically carry clubs, so this reads as more correct rather than a
regression. A still proves the club presence and shape; the wind-up and smash timing needs motion.

**F2, new scenes, confirmed. A still shows each pose, not the transition.**
`giant-swing-overhead` shows the left Giant's club raised above its head while the right Giant
keeps its club down. `giant-swing-smash` shows both clubs brought down to ground contact, with the
green club head meeting the right Giant's lower body. `giant-swing-rest` shows the left club at
shoulder height and the right club down. All three match the earlier isolated crops in
`docs/research/captures/2026-12-15/giant-club/` exactly, so rest is unchanged and the two extremes
are the new poses. Each frame proves its own pose through the PAUSED badge, the 2 Giant count chip
and the unit shapes. The wind-up travel between raised and down, and the contact instant, are
motion and cannot be judged from one still.

**F3, new scenes, confirmed. A still shows all three Dragon changes at their extremes.**
The `sweep2/dragon-kick-crop.png` crop shows the tail gathered forward and lifted over the back,
with the head level and the eye visible. That is the curl, not the old outward swing. The
`sweep2/dragon-bite-crop.png` crop shows the head turned down toward the Soldier below, with a
white triangular gap between the jaws and teeth inside it. The gap is white field, not the old
opaque mouth fill, so the cut reads correctly. `sweep2/bestiary-dragon-crop.png` shows the bestiary
Dragons intact, with closed jaws and no hole; the byte-identical `bestiary` frame confirms the cut
does not break any other Dragon state. The PAUSED badge and the 1 Dragon or 1 Dragon plus 1 Soldier
chips prove each scene applied. Intermediate head positions, the mid-kick phase and the jaw
opening progression need motion; these stills pin only the published extremes.

**F4, water change landed but not visible in any capture. A still cannot show either fix.**
`terrain-field` and `terrain-editor` are visually unchanged from the first sweep. Their
difference images show only two 1px dots on the water band, which is time-driven wave phase, not
the shore. The shore drift removal is motion: a paused frame cannot show a shore ceasing to slide
over time. The rim after ripple reorder needs a scene that carries a ripple, and no
`SNAP_STATE_TABLE` state does, so no crest is available for the rim to clip. Both proofs live in
the tests named in `docs/reports/2026-12-15-water-fixes.md`, not in these stills. The water strip,
its 1px rim and the flat interior show no regression at 1x.

**F5, no change. A still settles it.** `palette-mythical` differs by one tiny mark under 2px near
the bottom centre. The two frames are visually identical: same Mythical tab, same six chips, same
pink Slime chip, same count and controls. No action.

## Anomalies checked and dismissed

- The magenta fragments in `team-many` and `team-many-expanded` remain byte-identical to the first
  sweep, so they are field debris, not new strays.
- The grey scrim in `result` and `result-hover` and the single tree behind it remain byte-identical
  to the first sweep. No new stray fragment behind the scrim.
- Empty fields in `paused-editor`, `audio-error`, `cursor`, `cursor-max`, `cursor-wall` and the four
  palette states are editor scenes by design. No missing units.
- The two 1px water dots in `terrain-editor` and `terrain-field` are within the time-driven wave
  bands, not a new band or a shifted rim.
- No clipping, overlap or missing panel was found in any of the 32 frames.

## What the stills cannot settle

- Giant wind-up travel, smash contact timing and the return to rest.
- Dragon intermediate head positions, mid-kick tail phase and jaw opening progression. The stills
  pin only the two published extremes.
- Water shore drift ending, which is motion, and rim over ripple order, which needs a rippled
  scene that no snap state provides.
- Slime coil-only gait, inherited from the first sweep: no snap state fields a Slime, only the pink
  chip in `palette-mythical`.

## States not photographed

None. All 32 names in `SNAP_STATE_TABLE` produced a 2560x1440 PNG and a 1280x720 downscale with
exit code 0. No source was edited, no gate was run, and nothing was committed or pushed.
