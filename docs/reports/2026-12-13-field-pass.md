# 2026-12-13 — field pass: look again at the whole field

## Method

Read-only. No source edits, no builds, no commits.

- Binary check before capturing: `target/debug/battle-draw` mtime 18:50 SGT, and a glob over
  `src/**/*.rs` found **0 sources newer than the binary** at capture start (19:31 SGT).
  Caveat, stated because it happened during this pass: a concurrent lane rebuilt the binary at
  19:41 SGT and left one untracked test file (`src/demo_stats_tests.rs`, 19:42) plus a modified
  `src/demo.rs` in the tree. The four captures below were all taken at 19:31–19:33 SGT from the
  18:50 binary, which was current then; they were not retaken after that rebuild.
- Captures, one at a time, each
  `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`,
  2560×1440:
  - `docs/research/captures/2026-12-13/field-bestiary.png` (`bestiary`)
  - `docs/research/captures/2026-12-13/field-running-battle.png` (`running-battle`)
  - `docs/research/captures/2026-12-13/field-team-paused.png` (`team-paused`)
  - `docs/research/captures/2026-12-13/field-terrain.png` (`terrain-field`)
- Crops beside them in `docs/research/captures/2026-12-13/crops/field-pass/`. Coordinates in this
  report are `x, y, w×h` in the original 2560×1440 capture, origin top-left.
- Coverage limit up front: the katana (Ninja), the skull staff (Necromancer) and the plain staff
  (Mage) appear in **none of the four named scenes**, so this pass cannot judge whether they sit
  on the body, cross the face, or move with the unit. Everything those weapons do was visible in
  isolation earlier today; on the field as captured here they are absent, and a fifth scene that
  fields them is needed before anyone calls that kit checked.

## 1. bestiary — the mixed force

### Reads right

- The mirrored lanes are legible: Dragons high, then Cavalry, Alligators, Zombies, Soldiers, with
  empty lane space between. Every unit faces the enemy: left lances point up-right, right lances
  up-left; zombie arms, soldier rifles and dragon heads all point inward.
- The paused pill (`x 1210, y 95, 140×40`) clears everything else on screen.
- The counts panel rows match the brushes fielded, and the tiny icons are recognisable.
- Up close the Wall shows two brick courses and a cracked top course; a Tree reads as a tree.

### Reads wrong

- **Cavalry rider is a floating head.** Crop `bestiary-cavalry-left.png` (`x 840, y 500, 640×340`)
  and `bestiary-cavalry-right.png` (`x 1900, y 360, 640×340`): each rider is a yellow
  featureless circle in a grey helmet sitting directly on the horse's back. No torso, arms or legs
  separate from the horse, because the rider's body is painted in the horse's own pale tint
  (tests in `src/visuals/tests/cavalry_coat.rs` assert exactly that sharing). At field scale the
  rider reads as a decapitated head balanced on a sheep, and the lance crosses the face at eye
  height. The horse is a pale cream cloud with two stick legs, no readable head, mane or tail:
  on the left group the head-end lump is at the rear. Rider against horse is the colour-separation
  failure the brief asked about, and it is total.
- **The two Dragons in each pair have unrelated wings.** `bestiary-dragons-left.png`
  (`x 400, y 300, 640×320`): the first dragon wears a small dark patch on its back with two white
  spikes; the second's wing is a large dark-red diamond covering its whole torso. Same shape
  mirrored on the right (`bestiary-dragons-right.png`, `x 1700, y 270, 700×360`). The scene is
  built paused at rest with the wing folded, yet per-unit beat phase leaves one dragon folded and
  its pair-mate spread over its body in the same still. The spread wing hides a leg and reads as
  a cape or saddle blanket, not a folded wing.
- **Every dragon floats.** Legs are two pink rounded rectangles that end well above their shadow
  ellipses, with a white gap between foot and shadow. No feet, no ground contact. The same gap,
  smaller, is under the cavalry horses.
- **Counts cannot be verified against the field.** Panel (`x 25, y 1185, 360×255`) says
  4 Alligator, but `bestiary-centre.png` (`x 800, y 650, 900×520`) shows three alligator
  silhouettes: the middle one carries two eye-stalks, i.e. two units sharing one body outline.
  The 12 Zombies and 12 Soldiers are similarly uncountable where heads and helmets overlap in
  pairs. The number may be right; a player counting bodies gets a different number.
- **Alligator reads as a flat arrowhead slab.** The eye-stalk loop hangs below the head end like
  a trunk; the near legs sit on top of the back like handles. Head, neck and tail are one
  undifferentiated triangle.
- **Zombie and Soldier weapons grow out of the mouth.** Zombie forward arms exit at cheek height
  beside a white teeth block, so the arms read as a gun held in the teeth. Soldier rifles are
  short grey sticks protruding from the cheek with no hand or arm connecting them.
- **The two Wall slabs float in the sky.** `bestiary-wall-left.png` (`x 80, y 90, 480×200`):
  square cut ends, a pale drop-shadow rectangle offset below-left, no ground, support or contact
  shadow. At full-field scale each wall reads as a grey UI bar parked at the top corners.
- **Frozen projectiles read as debris.** Five orange dashes hang over the zombies and one
  alligator (`x 1130–1400, y 500–930`) with no visible shooter alignment. In a paused still they
  look like fallen leaves, not shots in flight.
- The whole fight happens in a small central band (`x 800–1900, y 300–1000`); the rest of the
  canvas is empty white, and the two Tree rows sit far below the action doing nothing.

## 2. running-battle — an ordinary round underway

### Reads right

- Facing is correct everywhere: left rifles point right, right rifles point left, sniper rifles
  lie along the prone bodies toward the enemy.
- One projectile (`x 1060, y 715, 30×10`, crop `running-centre.png`) sits exactly on its soldier's
  rifle line. When a streak aligns like that, it reads instantly.
- Counts (10 Soldier, 11 Sniper, panel `x 25, y 1310, 330×130`) are at least consistent with the
  visible totals at a glance.

### Reads wrong

- **Sniper rear ball is detached from every prone sniper.** `running-centre.png`
  (`x 740, y 380, 900×520`) and `running-right.png` (`x 1380, y 620, 800×320`): behind each tan
  prone body floats a small separated tan oval. Nothing connects it. It reads as a dropped egg or
  a loose wheel trailing the unit.
- **Soldier feet are detached black ovals.** Same crops: several soldiers carry a black oval
  below-left of the body with a white gap, reading as a dropped ball, not a stepping foot. The
  rifle exits the cheek with no arm, as in the bestiary.
- **The left sniper block is a merged pile.** Hats overlap into one brown mass
  (`x 780–1000, y 680–880`); one blue soldier stands inside the pile. Eleven snipers cannot be
  counted from the field.
- **The Wall slab floats again**, top-left of the action (`x 720, y 380, 350×60`), cut off
  square with its shadow strip beneath it, one soldier hovering below it unrelated to it.
- **One tiny streak in a huge empty gap.** The armies are separated by roughly 40% of the
  canvas width; the single visible projectile is a 30-pixel dash in the void. The eye finds the
  empty middle faster than it finds either army.
- Trees bottom-left (`x 75, y 1190, 240×90`) end just above the counts panel; in this scene they
  do not touch it, but they sit close enough to read as part of the panel furniture.

## 3. team-paused — team chrome, per-team counts, midline

### Reads right

- Midline is a continuous dotted vertical at `x 1280` for the full height, and the PAUSED pill
  (`x 1210, y 165, 140×40`, crop `team-top-paused.png` at `x 1180, y 0, 500×260`) sits centred on
  it with the step button clear to its right. The pill does not touch the Red/Blue team labels.
- Per-team counts panel (`x 25, y 1265, 390×175`, crop `team-counts-trees.png` at
  `x 20, y 1140, 560×300`) is well formed: two labelled columns, aligned rows, icons beside each
  count.
- The disabled-looking strip buttons top-right read as disabled: the two brush buttons are grey
  while back, play and sound are dark. The state change between scenes (pause icon while running,
  play triangle while paused) is consistent.

### Reads wrong

- **Red team is blue.** The "Red team" label (`x 545, y 95, 190×50`) sits over a left block made
  entirely of blue Soldiers and tan Snipers; the Blue team block on the right is the same blue
  and tan. Team identity is carried only by which side of the midline a unit stands on. A player
  scanning for red units finds none, and the blue bodies under the red label actively argue with
  it. The counts panel repeats the problem in miniature: both columns show the same blue Soldier
  icon.
- **Snipers have two unrelated silhouettes in one frame.** `team-centre.png`
  (`x 700, y 500, 1100×600`): left snipers are prone horizontal capsules with the detached rear
  ball; right snipers (lower right of the crop) are upright figures with visible legs and feet
  dots. Same hat, same rifle, same class, two shapes a player cannot reconcile — the upright ones
  read as a different unit that happens to share a hat. The counts panel's Sniper icon is upright,
  matching only half the field.
- **Projectiles form a confetti diamond.** Four orange dashes (`x 1080–1230, y 590–690`) hang in
  the gap between armies in a loose diamond, none aligned with any rifle, all pointing right
  although both sides have guns. Frozen mid-flight they read as scattered dashes, not tracers.
- **Trees grow out of the counts panel.** In crop `team-counts-trees.png` the four tree trunks
  terminate exactly on the panel's top border: the panel reads as a planter box the trees are
  planted in. This is a straight layout collision, visible at full scale.
- **Left block overlaps itself.** The Red side Soldier queue (`x 905–1120, y 540–770`) merges
  helmets into a blue caterpillar; 9 cannot be counted by eye. The right block is better spaced,
  which makes the left one look worse by comparison.
- The Wall slab floats top-left of the left block again, and its drop-shadow strip is visible as
  a pale rectangle hanging below it.

## 4. terrain-field — wall, water, ice, mines, banana peels, barrels, trees

Rows top to bottom are brushes 22–28 (Wall, Water, Ice, Mines, Banana Peel, Barrel, Tree), each
one continuous strip, listed in `src/demo.rs` `scene_terrain_editor`.

### Reads right

- Up close, the Wall has brick courses, a cracked stone top and periodic seams
  (`terrain-wall.png`, `x 350, y 180, 1100×200`).
- Water has a visible outline and wavy current lines; Trees read as trees; Barrel hoops are
  visible up close; Mine spikes are visible up close.

### Reads wrong

- **Ice is nearly invisible.** `terrain-ice.png` and `terrain-water-ice-left.png`
  (`x 380, y 330, 700×500`): the ice strip is a pale blue-white band on a white field with no
  outline, made of overlapping rectangles with small notches along both edges where the segments
  meet. At full scale it is the faintest thing on the canvas. Water directly above it has a dark
  outline and saturated bars, so the pair reads as one decorated strip and one smudge. A player
  will not find the ice without being told it is there.
- **Water reads as a ladder, not a surface.** `terrain-wall-water.png` (`x 380, y 340, 1000×300`):
  vertical cyan bars at regular intervals protrude above and below the outline rectangle, paler
  rectangles repeat inside, and two wavy lines cross the bars. At the left end the pale fill
  extends past the outline on three sides. The brief for today was "continuous surface"; the
  drawing is a fence/ladder segment with misregistered layers, and the protruding bars break the
  rectangle that is supposed to bound the water.
- **Barrels merge into one log.** `terrain-barrels-trees.png` (`x 380, y 960, 1000×300`): a single
  horizontal tan tube, straight top edge, semicircular left cap, vertical hoop arcs at intervals.
  Adjacent barrels share one flat fill with no per-barrel shading break, so the row reads as a
  segmented caterpillar or a log, not as separate explosive barrels. Only the hoop arcs hint at
  the count.
- **Mines read as a row of eyes.** `terrain-mines-bananas.png` (`x 380, y 660, 1000×320`): each
  mine is a disc with concentric arcs and a red centre dot, overlapping its neighbours, with a
  scalloped shadow below. The row has no gaps and no mine-like silhouette at field scale; it is
  a caterpillar of red-centred eyes. Up close the tiny top spikes are the only mine cue.
- **Banana peels are sub-iconographic.** Same crop, row at `y ≈ 850`: identical tiny yellow
  three-prong marks evenly spaced. At field scale each is a few pixels and reads as a small
  bird, flame or confetti speck. Nothing about the mark says banana, peel, or slip hazard.
- **Every terrain row floats with square cut ends.** Wall, water, ice and barrels all begin and
  end mid-air on white with no ground line, contact shadow (the Wall alone has its offset slab
  shadow) or terrain context. In a real round these strips will sit on the drawing, but as drawn
  objects they read as UI bars pasted onto the field.
- **Wall seam ticks dangle below the brick band.** `terrain-wall.png`: at each seam interval a
  short grey tick protrudes below the wall's bottom edge like a drip or a staple. Visible only
  up close, but it is a registration defect in the one terrain piece that otherwise reads well.
- **Trees are identical clones.** `terrain-barrels-trees.png`: twenty copies of one tree at
  regular spacing, canopies touching. As a hedgerow it is fine; as individual Tree objects it
  reads as a repeated stamp — which, for fairness, is what a drawn row of trees is. Noted, not
  ranked high.

## Ranked defects — what a player notices first

1. **Cavalry rider is a floating head on a pale sheep-horse, lance across its face.**
   Bestiary, both sides, 6 units. The headline kit addition of the day does not read as a rider
   at all. (`bestiary-cavalry-left.png`, `bestiary-cavalry-right.png`)
2. **Dragon foil pair disagrees with itself: one folded wing patch, one torso-covering wing
   diamond, legs hovering above shadows.** Bestiary, 4 units, the largest things on the field.
   (`bestiary-dragons-left.png`, `bestiary-dragons-right.png`)
3. **Red team units are blue; team identity is position-only.** Team-paused, every unit on
   screen. The label and the bodies contradict each other at first glance.
   (`team-centre.png`, `team-label-red.png`)
4. **Ice is invisible and Water reads as a ladder; Barrels read as one log; Mines read as a row
   of eyes.** Terrain-field is the scene built to judge these objects, and four of seven rows
   fail at field scale. (`terrain-water-ice-left.png`, `terrain-barrels-trees.png`,
   `terrain-mines-bananas.png`) Ranked below the unit defects only because terrain rows are
   usually seen with units on them; judged as objects, this is the worst surface.
5. **Snipers have two silhouettes in one frame** (prone capsule with detached rear ball on the
   left, upright walking figure on the right, team-paused), and the detached rear ball is present
   in every prone sniper in every scene. (`team-centre.png`, `running-centre.png`)
6. **Weapons and feet detach from bodies.** Soldier rifles exit the cheek with no arm; black foot
   ovals float below soldiers with white gaps; zombie arms exit beside the teeth block.
   (`running-centre.png`, `bestiary-centre.png`)
7. **Counts panel numbers cannot be verified by counting the field.** Overlapping pairs share
   silhouettes (two alligators, one body; merged soldier helmets; merged sniper hats), so
   4/12/12 and the per-team 9/8/9/9 are acts of faith. (`bestiary-centre.png`,
   `team-centre.png`)
8. **Trees grow out of the counts panel.** Trunks terminate on the panel border in team-paused.
   A pure layout collision. (`team-counts-trees.png`)
9. **Walls float.** Grey slabs with square ends and offset drop-shadows, no ground contact, in
   three of four scenes; read as UI furniture. (`bestiary-wall-left.png`, `running-centre.png`)
10. **Projectiles read as confetti.** Isolated orange dashes in the empty gap, usually unaligned
    with any rifle; only one streak in four scenes clearly belongs to a gun.
    (`team-centre.png`, `bestiary-centre.png`; the aligned case is in `running-centre.png`)
11. **Banana peels are three-prong yellow specks** that read as birds or confetti at field scale.
    (`terrain-mines-bananas.png`)
12. **The field is mostly empty white.** Armies occupy a small central band with a large void
    between them; every terrain row floats unanchored. This is partly the game's drawing model,
    but at 2560 wide the units are small enough that kit details (lance, katana-scale parts)
    fall below legibility size.
13. **Alligator is a flat arrowhead with an eye-stalk trunk and handle legs.**
    (`bestiary-centre.png`) Recognisable as a long low animal, not as an alligator.
14. **Wall seam ticks dangle below the brick band** in the terrain row. (`terrain-wall.png`)
15. **Katana, skull staff and staff could not be judged**: no Ninja, Necromancer or Mage appears
    in any of the four scenes. Not a defect in the field; a hole in the coverage this pass was
    asked to provide.

## Chrome check (brief item 4), for the record

- Paused pill clears the team labels and sits on the midline; step button clear. **Pass.**
- Per-team counts agree with each other (columns sum to the totals the other scenes show for the
  same demo drawing) but not verifiably with the visible bodies — see defect 7.
- Strip buttons: disabled brush buttons read grey/disabled against dark enabled ones in all four
  scenes. **Pass.** Play/pause glyph swaps correctly between running and paused scenes.
- Midline: continuous, full height, dotted. **Pass.**
