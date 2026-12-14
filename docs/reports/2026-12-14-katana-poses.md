# 2026-12-14 — the katana after 0.10, in the poses the game paints it

Read-only capture pass. No source edits, no geometry regeneration, no gate, no commits or pushes.

## Method

Rebuilt first because `target/debug/battle-draw` was older than three sources (`src/main.rs`,
`src/ui/stats_tests.rs`, `src/sim/stats_lines_tests.rs` at 17:31:37 SGT against the old binary's
17:16:16). `cargo build --quiet` exited 0 and left the binary at **19:58:03 SGT**, newer than every
source it draws.

Every scene was snapped one at a time with `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap
<path> --settle --snap-state=<name>`; each `-full.png` is 2560x1440 and every `-1x.png` was made
with `sips -z 720 1280` and verified at exactly 1280x720. All crops below come from those 1x
images, with coordinates in logical points, origin top-left. Magnified crops are **coordinate
inspection only**; verdicts are from 1x unless stated. Files are in
`docs/research/captures/2026-12-14/katana-poses/`.

Tool slip to report: one shell call used `sed -n` on `src/demo.rs`; the guard refused it, printed
nothing and changed no file. The section was read with the `read` tool instead.

## bestiary — no katana in this scene

Capture: `bestiary-full.png`, `bestiary-1x.png`. Crop: `bestiary-lanes-1x.png`, x 440-840, y 230-510.

The scene fields Dragon (20), Cavalry (6), Alligator (12), Zombie (16) and Soldier (0), with Wall
(22) and Tree (28) off the lanes. There is **no Ninja brush (7)** in `scene_bestiary`, so there is
no katana to crop and no posed ninja to judge. What the crop proves is only that the other brushes'
props read at 1x.

- Reads: Cavalry riders, Alligator backs, Zombie heads, Soldier helmets.
- Does not read: any katana; none is drawn.
- A still of this scene cannot answer the question. It needs a snap state that fields Ninja —
  `kit-field` or `team-many`, both captured below.

## kit-field — held/run pose, 1x

Capture: `kit-field-full.png`, `kit-field-1x.png`. The Ninja row is at y 275, ticked two seconds
and paused before contact, so the six ninjas a side are in a held running pose, not a swing.

Crops:

| file | x, y, w, h at 1x |
| --- | --- |
| `kit-field-left-lanes-1x.png` | 200, 150, 240, 260 |
| `kit-field-ninja-left-1x.png` | 380, 215, 150, 90 |
| `kit-field-ninja-right-1x.png` | 760, 215, 150, 90 |
| `kit-field-ninja-single-mag.png` | source 420, 255, 45, 40 at 8x |
| `kit-field-ninja-right-single-mag.png` | source 820, 250, 50, 45 at 8x |

- Reads at 1x: the blade is a pale grey diagonal stroke about 8-10 px long and 1-2 px thick with a
  darker rim, leaving the dark body at the cheek/hand. It does **not** thin into a dark line: at
  field scale the light stroke still separates from the body tint, which is the 0.10 width doing
  its job.
- Does not read at 1x: taper, edge quality, guard and grip. In the 8x crops the blade has a visible
  taper toward the tip and a clean join at the hand, but the guard is gunmetal on the Ninja's dark
  tint and the grip is inside the silhouette, so neither separates even magnified. That is the
  recorded guard/grip divergence, not a new effect of 0.10.
- Swing: no still can show it. `tools/geom/poses.ts` gives the Ninja no sword-swing branch; the
  weapon is the same shape in every pose, and this scene holds the running frame before contact.
  Judging the blade "in the swing" needs an attack frame with motion, not another snap state.

## running-battle — the pile is not a katana pile

Capture: `running-battle-full.png`, `running-battle-1x.png`. Crops: `running-battle-pile-left-1x.png`,
x 380, y 310, 200x150; `running-battle-pile-right-1x.png`, x 790, y 320, 120x140.

`push_demo_drawing` fields Soldier (0), Sniper (2), Wall (22) and Tree (28) only. Both piles are
soldiers and snipers with rifles; there is no Ninja and no katana in this scene. The crop shows
rifles separating from bodies, which says nothing about the katana. A still of this snap state
cannot answer question 3; it needs a Ninja-inclusive pile.

Supplement, because the question was about bodies hiding a blade: `team-many-full.png` /
`team-many-1x.png` fields brushes 0..7, including Ninja, and is ticked three seconds into contact.
`team-many-pile-1x.png` (x 420, y 250, 400x250) and the 8x `team-many-ninja-*-mag.png` crops
(sources x 470, y 360, 55x50; x 480, y 330, 100x80; x 610, y 370, 90x70) show both outcomes:

- Where a blade projects into white space or over a pale neighbour, it still reads as a short grey
  diagonal with a dark rim (clear in `team-many-ninja-b-mag.png`).
- Where a body covers it, only the Ninja's red headband remains; the blade is gone. This is a
  z-order effect, not a width effect. 0.10 does not newly cause the disappearance.
- A still can show both current states. Whether the blade stays legible through a hit and through
  changing overlaps needs an animated frame or a different z-order, not a wider blade.

## palette-army — the chip, 1.5-1.7x the field size

Capture: `palette-army-full.png`, `palette-army-1x.png`. The Army row is at y 648-700; the Ninja is
chip 7 (`src/ui/tests_content.rs` pins chip 7's label), the last chip in the row.

Crops:

| file | x, y, w, h at 1x |
| --- | --- |
| `palette-army-chip-row-1x.png` | 370, 645, 400, 60 |
| `palette-army-ninja-chip-1x.png` | 718, 648, 48, 52 |
| `palette-army-ninja-chip-mag.png` | above at 8x |
| `palette-army-grenadier-chip-1x.png` / `-mag.png` | 580, 648, 48, 52 at 1x / 8x |

- Reads: the grey blade, its taper and its pale-on-white edge. At this size the blade is a clear
  short sword, longer than any same-tab neighbour's prop. The red headband makes the body
  unmistakably the Ninja.
- Does not read: guard and grip. The guard is dark on dark and the grip sits inside the body, so
  the sword appears to start at the cheek rather than at a visible hand. This is the same
  divergence seen at field scale, not a new chip-size loss.
- Against neighbours: Grenadier (chip 4) carries a round dark bomb and no long prop, so the Ninja
  chip stays the only diagonal blade on the Army tab. Mage and Necromancer live on the Mythical
  tab; `palette-mythical-1x.png` and its chip crops (Mage source x 475, y 648; Necromancer source x
  635, y 648, each 48x52 at 8x) show a thick tan staff with a cyan orb for Mage and a low-contrast
  staff on a dark robe for Necromancer. The thinner katana still reads better than the Necromancer's
  staff because it projects outside the body into white; it is thinner than the Mage's staff but
  different in shape and angle. No new identity loss from 0.10.

### The tip wedge verdict

`tools/geom/shapes.ts:324-325`: the blade is 0.10 half-width to `(1.7515, -1.9199)`, then a tip
wedge starts at 0.12 and tapers to 0.012. The step is 0.02 radii.

- At 1x field: 0.02 * 8.63 = **0.17 px**, far below one source pixel.
- At the chip: the body is roughly 26-27 px across at 1x (radius about 13 px, 1.5-1.7x the field
  body), so 0.02 radii is about **0.26-0.29 px**. Still sub-pixel.
- In the 8x chip crop the blade narrows smoothly into the point; no shoulder is visible where the
  wedge meets the blade. The magnified view is coordinate inspection, not a 1x verdict.

So the wedge base is a real geometric mismatch but **no still at chip or field size can show it**.
Proving or fixing it needs a geometry measurement or a magnified coordinate crop, never a 1x
screenshot. No fix was made in this lane.

## Ranked findings

| rank | finding | still or motion |
| --- | --- | --- |
| 1 | No sword-swing frame exists: `kit-field` is a held run and the bestiary has no Ninja, so "reads in the swing" is untested. | Needs motion/attack frame; a still cannot show it. |
| 2 | 0.12 wedge base against 0.10 blade is a 0.17 px field / 0.26-0.29 px chip step. | Needs magnified crop or geometry measurement; still cannot show it at either size. |
| 3 | In a real ninja pile the blade reads where it projects into a gap and vanishes behind bodies. | Still shows both current cases; the live readability across a hit or changing z-order needs animation or a different z-order. |
| 4 | At 1x field the 0.10 blade still reads as a pale stroke with a dark rim; taper, edge and guard do not resolve. | Still proves presence and connection; edge quality needs the magnified crop, not motion. |
| 5 | The chip katana still reads against Grenadier, Mage and Necromancer; guard and grip do not read at chip size either. | Still proves blade and identity; guard/grip would need a colour or layering change, not interaction. |
| 6 | `running-battle` and `bestiary` carry no Ninja, so they cannot answer katana questions at all. | Still proves the scene contents; needs a Ninja-inclusive snap state. |

No gate was run. No commits, no pushes. No source or data files were changed.

## Coordinator's note

The missing Ninja in `bestiary` is expected, not a defect: `scene_bestiary`'s own doc names one brush per category —
Dragon, Cavalry, Alligator, Zombie, Soldier — plus a Wall and a Tree, and never claims every brush. The scene name
is the misleading part, and a lane that read the doc before capturing would have skipped that still.

The lane also reported its own tool slip: one `sed -n`, refused by the guard, no output and no file changed.
