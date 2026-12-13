# 2026-12-13: look at the battle screens

Read-only lane. Captures and this report only. No source edits, no builds.

## Method

Every capture ran one at a time as
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`
with the binary already built (`target/debug/battle-draw`, 13 Dec 14:37).
Frontmost app measured `ghostty` before the first capture and after the last;
no capture took focus, and `pgrep -x battle-draw` finds nothing left running.

Capture files are 2560x1440 pixels, which is the 1280x720 logical canvas at 2x.
All coordinates below are logical points in that 1280x720 canvas, origin top-left,
unless a crop file is named. Crop files under `docs/research/captures/2026-12-13/crops/`
were cut with ffmpeg at the exact logical rectangles listed per scene and upscaled 2x
with nearest neighbour, so a crop rectangle states both where to look in the full
capture and which crop file proves it.

Reference evidence used: `docs/research/screens/05-battle-drawing.png` and
`06-team-battle.png` (1422x786), plus the bundle CSS in `docs/research/assets/1ba73cf.js`
(`#midline`, `#paused`, `.team-label`, `#start`, `.big-button`) and the team colour
table in `docs/research/assets/c3e6031.js` / `c3e6031.pretty.js:8931`
(`$ = ["Red team", "Blue team"]`, `tt = ["#f74444", "#4580f7"]`).
Where a screen has no reference counterpart, the judgement below is clarity on screen,
not parity. Cropping is not treated as a defect anywhere; wrong numbers, unreadable
marks and controls that misstate their state are.

## team

Capture: `docs/research/captures/2026-12-13/team.png`
Scene: `src/demo.rs` `SnapState::Team` = `demo_state(true)`, a team round held before
its start, which is why the START button is showing (`src/battle/view.rs:98-100`:
the button renders while `holding`).
Crops: `crops/team-top.png` logical (260,0)-(1150,110);
`crops/team-start-midline.png` logical (550,530)-(730,620);
`crops/team-left-units.png` logical (180,280)-(460,460);
`crops/team-counts.png` logical (0,640)-(120,720).

Reads right:

- Dotted midline at x=640 full height. The reference rule is
  `#midline{border-left:2px dotted rgba(0,0,0,.22)}` and the port uses the same
  2 pt dot, 4 pt period, 0.22 alpha (`src/battle/chrome.rs:9-13`). On screen it reads
  as a dotted rule, not a solid divider, and the dots resume below START exactly as
  in `06-team-battle.png`, where START also sits on the line.
- Team labels on the 50 pt line at 25% and 75% width (`top:50px`, `.left{left:25%}`,
  `.right{left:75%}` in the bundle; `src/battle/chrome.rs:14` `TEAM_LABEL_Y = 50.0`).
  Red pill centre near (320,63), Blue pill centre near (960,63). Text fits one line
  inside the pill in both cases, and neither pill touches the control strip: the
  Blue pill top at y=50 clears the strip buttons (bottom near y=48) by a few points,
  tight but not overlapping. See `crops/team-top.png`.
- Label dot colours match the bundle table exactly: red `#f74444` and blue `#4580f7`
  (`src/ui/theme.rs:156-157` TEAM_RED / TEAM_BLUE). Pill is white with hairline border,
  matching `.team-label` in the bundle.
- START button matches the bundle constants the code cites (`#start` bottom 120,
  `.big-button` background `#f74444`, border 2.5 `#1d1a22`, shadow 3.5, Luckiest Guy
  24; `src/battle/chrome.rs:20-35`). In `crops/team-start-midline.png` the word fits
  with margin, the drop shadow reads under the button, and nothing clips.
- Counts panel (bottom left, logical roughly (12,658)-(110,712)) reads `28 Soldier`,
  `18 Sniper`. The four trees above it (logical (40,600)-(170,655)) clear the panel
  with a small gap. No overlap.
- Units at rest are upright and legible: blue soldiers and tan snipers on both halves,
  guns, helmets and feet all read correctly. See `crops/team-left-units.png`.

Reads wrong:

- The dot colour does not match the units under it. The red dot sits over blue
  soldiers and tan snipers; the blue dot sits over the same blue and tan on the other
  half. This is parity with the reference design (unit colour is type colour in the
  bundle, team is side of the midline), and `06-team-battle.png` shows an empty editor
  field, so no reference battle screen proves what a player expects here. Judged on
  clarity alone it misleads on first read: half the army under "Red team" is blue.
  Recorded as a clarity defect, not a parity defect.
- The counts panel aggregates both teams: 28 soldiers is the combined total for the
  Red and Blue halves together (14 per side). Nothing on this screen lets a player
  split the count by team, even though the labels above invite exactly that reading.
- Both halves' units face right at rest (guns pointing at the right edge), including
  the right half, whose guns point away from the enemy. Spawn facing comes from the
  drawing stroke direction (`src/sim/spawn.rs:152`), and both demo strokes run
  left-to-right. In the editor this matches the reference palette poses; on a held
  battle screen it reads as the right team facing off-field. Low severity on its own;
  it becomes the serious defect in `running-battle` below.
- The erase and clear buttons in the top-right strip look like live round buttons.
  They are inert in battle (`src/battle/chrome.rs:145-149`), and the only cue is the
  glyph ink: erase/clear use muted grey, pause/sound use full ink
  (`src/ui/topbar.rs:74-75`, pinned by test at `topbar.rs:447-450`). The rings are
  identical, so at full-screen size the dimming is the sole signal. See
  `crops/team-top.png`, first two buttons.
- The mastheads in the reference screens are absent: `NEAL.FUN` top-left and the
  `BATTLE DRAW` logo top-centre in both `05-battle-drawing.png` and
  `06-team-battle.png` have no counterpart here. This is systematic across the app,
  not specific to this scene, and is recorded once here rather than per scene.
- The wall stroke at logical (380,200)-(560,212) reads as a grey ruler floating
  left of centre, not a wall. Brick ticks show only along its bottom edge; the top
  face is plain grey with faint crack outlines. Clearest in the terrain capture
  below, present in every battle scene that uses the demo drawing.

## paused

Capture: `docs/research/captures/2026-12-13/paused.png`
Scene: `SnapState::Paused` = `demo_state(false)` with `paused = true`. A non-team
round, paused.
Crop: `crops/paused-pill-strip.png` logical (590,0)-(1280,110).

Reads right:

- The PAUSED pill sits centred at y=52, matching `#paused{top:52px}` in the bundle
  (`src/battle/chrome.rs:17` `PAUSED_Y = 52.0`). Dark fill (0.12 grey in code,
  bundle `#1f1f1f`), white uppercase text, fully rounded corners. The word fits
  inside the pill with margin on both sides. See `crops/paused-pill-strip.png`.
- The strip's pause button swaps its glyph to a play triangle while paused, so the
  resume action is named by its icon. Pause is not showing `II` over a frozen field.
- Nothing overlaps: the pill at logical roughly (606,52)-(674,73) touches neither
  the strip (starts near x=955) nor the wall stroke lower down. Counts panel reads
  the same `28 Soldier` / `18 Sniper` as the team scene, correctly, since these are
  the same 46 units.
- The two left strip buttons stay muted grey here as in the team scene; see the
  team section for that cue being thin.

Reads wrong:

- Coverage gap, not a visual defect in this frame: this is the only paused scene
  that exists, and it is non-team, so the pill's team offset is untested by any
  capture. The bundle raises the pill under the team labels
  (`#paused.teams{top:86px}`; `src/battle/chrome.rs:18` `PAUSED_TEAMS_Y = 86.0`),
  and no `SnapState` combines teams with paused. Whether the pill at y=86 clears
  the labels at y=50 on a real team round has never been seen.
- The pause button itself does not change its ring or fill when pressed; only the
  glyph changes from `II` to the play triangle. The state is readable from the
  glyph, but the button carries no pressed affordance of its own.

## terrain-field

Capture: `docs/research/captures/2026-12-13/terrain-field.png`
Scene: `SnapState::TerrainField` draws brushes 22-28 as seven horizontal strokes
at y=120,200,280,360,440,520,600 from x=200 to x=900, starts a battle and pauses it
(`src/demo.rs:401-413`). Order in `src/data.rs:185-242` and `src/sim/terrain.rs:85-97`:
22 Wall, 23 Water, 24 Ice, 25 Mines, 26 Banana Peel, 27 Barrel, 28 Tree.
The field has no units, so the counts panel is correctly absent.
Crops: `crops/terrain-wall-top.png` logical (180,100)-(880,170);
`crops/terrain-wall-water-ice.png` logical (180,180)-(880,360);
`crops/terrain-lower.png` logical (180,420)-(880,580);
`crops/terrain-trees.png` logical (180,520)-(880,650).

Reads right:

- Trees (y=600) read clearly as trees: green canopies, brown trunks, evenly spaced.
  See `crops/terrain-trees.png` bottom row.
- Banana peels (y=440) read as peels: small yellow three-pronged marks, sparse
  because the stamp spacing leaves gaps, but each mark is recognisable.
  See `crops/terrain-lower.png` top row.
- The PAUSED pill from the paused scene repeats correctly at y=52 and overlaps no
  terrain row (first row at y=120).

Reads wrong:

- Water (y=200) does not read as water. The stroke renders as a chain of separate
  pale-blue octagon outlines with white gaps between them, like a row of badges or
  ice floes, not a continuous pool a player drew. See
  `crops/terrain-wall-water-ice.png` top row. The catalogue colour is a mid blue
  (0.30, 0.55, 0.82) in `src/battle/ground.rs:102`, but on screen the row is mostly
  outline and white interior.
- Ice (y=280) is near-invisible. The row is a chain of very pale rectangles
  (colour 0.87, 0.94, 0.98 on a white canvas, `src/battle/ground.rs:103`) that
  almost disappears at full-screen size and reads as faint UI chrome in the crop.
  A player who drew ice cannot tell from this capture where the ice is.
  See `crops/terrain-wall-water-ice.png` middle row.
- Barrel (y=520) renders as a solid tan bar with no barrel silhouette: no staves,
  no hoops, no round profile. It reads as a mud bank or a second wall.
  See `crops/terrain-lower.png` middle band and `crops/terrain-trees.png` top band.
- Mines (y=360) render as an olive scalloped strip, like hedge trim or a caterpillar
  track. No mine shape is visible at this stroke. The colour (0.376, 0.408, 0.275)
  is in `src/battle/ground.rs:104`; the shape is the problem, not the hue.
  See `crops/terrain-wall-water-ice.png` bottom edge.
- Wall (y=120) as the grey ruler noted in the team scene: brick ticks only on the
  bottom edge, plain top face, faint internal crack lines. See
  `crops/terrain-wall-top.png`.
- Everything water-shaped is also standing still: this capture is paused by
  construction, so no water motion can be judged from it. A live field needs a
  non-paused terrain scene, which does not exist in `SnapState`.

There is no reference field screenshot to compare against: `04-terrain.png` is the
editor tab, and `05-battle-drawing.png` / `06-team-battle.png` show no drawn terrain.
All six findings above are clarity judgements on what a player sees.

## stats

Capture: `docs/research/captures/2026-12-13/stats.png`
Scene: `SnapState::Stats` = `demo_state(false)` unpaused with the debug block
toggled on (`src/demo.rs:363-367`). The block is the `#stats` debug overlay the
reference toggles with Backquote (`src/editor/mod.rs:61`, bundle `toggleStats`),
so it is a player-reachable debug surface, not a hidden one.
Crop: `crops/stats-block.png` logical (0,0)-(260,130).

Reads right:

- All five lines fit on screen with no clipping:
  `60 fps  tick 0.00 ms`, `units 46  (soldiers 28  snipers 18)`,
  `bullets 0  draw 57011`, `shots 0  hits 0  charges landed 0`,
  `infected 0  turned 0  set alight 0`.
- The numbers agree with the counts panel on the same screen: 46 = 28 + 18, matching
  `28 Soldier` / `18 Sniper` bottom-left and the unit totals in the team and paused
  scenes. No wrong number found in this block.

Reads wrong:

- The block has no backing panel. Grey monospace text sits directly on the white
  canvas with no border or fill, so it reads as stray annotation over the field
  rather than a debug readout, and its grey on white is the lowest-contrast text
  on any of these screens. As a debug overlay that may be acceptable, but it is
  the only text element in the app with no surface under it.
- The `draw` figure does not describe the frame in this capture. The screen shows
  `draw 57011`; the snap run's own log for this capture reports 76075 instances
  for the frame it drew. The scene pre-renders one headless frame and records that
  frame's count before the stats block itself is laid out
  (`src/demo.rs:511-526`, `src/ui/stats.rs:129-132`), so the printed number is one
  frame stale by construction and excludes the block's own glyphs. Nobody playing
  sees the log line, so this is a debug-surface honesty defect only, ranked low.
- `tick 0.00 ms` beside `60 fps` is the pre-rendered frame's sample, not a live
  measurement of the captured frame, for the same reason as `draw`.

## running-battle

Capture: `docs/research/captures/2026-12-13/running-battle.png`
Scene: `SnapState::RunningBattle` = the demo drawing ticked 7 seconds without a
renderer, then held (`src/demo.rs:632-645`). Non-team, so no midline or labels,
correctly.
Crops: `crops/running-right-units.png` logical (700,240)-(960,490);
`crops/running-left-units.png` logical (380,320)-(580,540).

Reads right:

- The counts panel is live and current: `11 Sniper` over `10 Soldier`. Most units
  are dead after 7 seconds and the panel has shrunk accordingly from 28/18.
- Left-side units are upright: the blue soldiers at top-left of the fighting read
  correctly, helmets up, guns forward. See the top of `crops/running-left-units.png`.
- No counts panel overlap with the trees (same layout as the team scene), and the
  strip shows `II` over a running round, which is the correct glyph here.

Reads wrong:

- Every right-side unit is upside down or sideways. The six blue soldiers render
  with helmet bands below their eyes and their feet as detached blobs above their
  heads; the tan snipers at bottom-right lie horizontal with hats under their
  bodies. See `crops/running-right-units.png`, whole crop. The left-side units in
  the same frame are upright, so the difference is facing direction: right-side
  units face left. `Frame::at` in `src/visuals/frame.rs:99-109` rotates each point
  by the full facing angle (cosine/sine at `frame.rs:50-51,106-107`), and sim
  facing is a full `atan2(dy, dx)` heading (`src/sim/step_move.rs:78,91,112`), so a
  unit heading left is rotated by pi instead of mirrored. A side-view bean mirrored
  horizontally stays upright; rotated by pi it hangs from its own feet.
  No reference screen shows a left-facing unit (`05` and `06` units all face right),
  so this is judged on clarity: upside-down soldiers with feet in the air are wrong
  on any reading. This is the worst defect in this report.
- Left-side snipers lean hard. In `crops/running-left-units.png` the tan bodies are
  stretched near-horizontal with guns as long lines through the hat brim and a foot
  blob trailing detached behind. They read as prone or falling figures, not standing
  snipers advancing. Same root cause as above at a smaller angle: the heading tilt
  is applied as a whole-body rotation on the ground plane.
- The counts panel rows swap order between scenes. Paused/team read Soldier first
  (28 over 18); here Sniper is first (11 over 10) because rows sort by descending
  count (`src/battle/hud.rs:61`). The numbers are right, but the panel visibly
  rearranges itself mid-battle the moment one count passes another.
- One soldier cannot be verified. The panel says 10 soldiers; nine distinct blue
  soldier bodies are visible in the full capture (three left, six right), with the
  left cluster overlapping heavily at logical (380,320)-(580,540). The tenth is
  presumably occluded inside that cluster. This is not proof of a wrong number;
  it is recorded because the number cannot be checked against the picture, which
  is itself a readability failure in a crowded melee.
- A single 4 pt orange square floats alone at the centre of the melee (right edge
  of `crops/running-left-units.png`). Projectiles draw as 4x4 rects
  (`src/battle/field.rs:70`). At this size it reads as a stray pixel or rendering
  speck, not as a bullet in flight.
- The wall stroke again reads as a floating grey ruler at logical (380,200)-(560,212),
  now with units walking under it; nothing in the frame connects it to the ground
  the units stand on.

## Ranked defects

1. **Left-facing units render upside down or sideways.** All right-side units in
   `running-battle.png` (logical (700,240)-(960,490), `crops/running-right-units.png`):
   helmets under eyes, feet detached above heads, snipers horizontal. Root cause is
   whole-body rotation by heading angle instead of horizontal mirroring
   (`src/visuals/frame.rs:106-107`, facing from `src/sim/step_move.rs`). No reference
   counterpart; wrong on clarity alone. Every real battle has a right side, so this
   is on screen in every fight after units turn to engage.
2. **Water and ice terrain are unreadable on the field.** In `terrain-field.png`:
   Water (y=200) is a chain of separate pale octagon outlines with white gaps;
   Ice (y=280) is near-invisible pale rectangles (0.87, 0.94, 0.98 on white).
   Crop `crops/terrain-wall-water-ice.png` logical (180,180)-(880,360). A player
   cannot see the terrain they drew.
3. **Barrel and Mines strokes do not read as their objects.** Barrel (y=520) is a
   solid tan bar with no barrel profile; Mines (y=360) is an olive scalloped strip
   with no mine shapes. Crops `crops/terrain-lower.png` logical (180,420)-(880,580)
   and `crops/terrain-wall-water-ice.png` bottom edge.
4. **Wall reads as a grey ruler.** Plain top face, brick ticks only along the bottom
   edge, faint cracks. Present in every battle capture at logical (380,200)-(560,212)
   and across the full width in `terrain-field.png` (y=120).
   Crop `crops/terrain-wall-top.png` logical (180,100)-(880,170).
5. **Counts panel reorders rows when counts cross.** Soldier-first at 28/18
   (paused, team), Sniper-first at 11/10 (running-battle), per the descending sort
   in `src/battle/hud.rs:61`. Numbers are correct in both orders; the panel layout
   jumps mid-battle.
6. **Team labels mislead on first read.** Red dot over blue soldiers and tan snipers,
   blue dot over the same on the right (`team.png`, `crops/team-top.png` logical
   (260,0)-(1150,110)). Dot colours match the bundle hex exactly, so this is parity
   with the reference's type-colour design and a clarity defect, not a colour bug.
   Related: the counts panel totals both teams together, so no per-team count is
   readable anywhere on the team screen.
7. **No team-plus-paused capture exists.** `paused.png` is a non-team round with the
   pill at y=52; the bundle's team offset (`#paused.teams` top 86,
   `src/battle/chrome.rs:18`) has never been seen on screen, so its clearance from
   the team labels at y=50 is unverified. Similarly `terrain-field.png` is paused by
   construction, so live water/ice motion has never been captured.
8. **Inert erase/clear buttons look live in battle.** Same rings as pause/sound;
   only the glyph ink is muted grey (`src/ui/topbar.rs:74-75`). Visible in
   `crops/team-top.png` and `crops/paused-pill-strip.png` logical (590,0)-(1280,110).
9. **Stats block prints a stale `draw` count and sits on bare canvas.** Screen shows
   `draw 57011`; the captured frame logged 76075 instances. The number comes from a
   pre-rendered frame (`src/demo.rs:511-526`). Debug surface only (Backquote toggle,
   as in the reference); the unit numbers in the same block are correct.
10. **A 4 pt projectile reads as a stray pixel.** Single orange square mid-melee in
    `running-battle.png`, right edge of `crops/running-left-units.png` logical
    (380,320)-(580,540); projectiles draw as 4x4 rects (`src/battle/field.rs:70`).
11. **Reference mastheads absent.** `NEAL.FUN` and the `BATTLE DRAW` logo present in
    `05-battle-drawing.png` and `06-team-battle.png` have no counterpart in any
    capture. Systematic across the app, not battle-specific; recorded for
    completeness against the reference screens.

## What checked out clean

- Midline geometry and alpha match the bundle CSS exactly, full height, with START
  covering its segment as in the reference.
- Team label position (50 pt, 25%/75%), pill styling, one-line text fit, and both
  dot hex colours.
- START button size, position, colours, shadow and text fit against the bundle
  `#start` / `.big-button` constants.
- PAUSED pill position (52 pt non-team), fill, radius and text fit; strip glyph
  swaps `II` to play when paused.
- Counts arithmetic: 28 + 18 = 46 across the stats block and counts panel in three
  scenes; running-battle panel (11/10) matches the depleted field it shows.
- No chrome overlaps or clipping at 1280x720 in any of the five captures: Blue team
  label clears the strip, trees clear the counts panel, the pill clears every
  terrain row, and the stats block fits inside the canvas.
- Trees and banana peels are recognisable at capture size; left-facing defect in
  item 1 does not affect right-facing units, which read correctly in all scenes.
