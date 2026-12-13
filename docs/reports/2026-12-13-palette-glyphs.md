# 2026-12-13 — every brush glyph, all four tabs

## Scenes

No snap scene opened a non-Army palette tab before this lane. Added four, in the `team-paused`
style (seeded headless editor state, registered in `src/main.rs`'s scene table and in
`demo::SnapState`):

- `palette-army` → `demo::scene_palette_army` (tab 0)
- `palette-animals` → `demo::scene_palette_animals` (tab 1)
- `palette-mythical` → `demo::scene_palette_mythical` (tab 2)
- `palette-terrain` → `demo::scene_palette_terrain` (tab 3)

Each calls `editor.open_tab(tab)` on an otherwise empty, unpaused editor, so the capture shows
exactly one tab's chips, the tab's first brush selected, nothing drawn on the canvas. A test
(`palette_scenes_open_their_own_tab` in `src/demo_tests.rs`) pins tab index, selected brush,
editor screen and empty drawing for all four names.

Captures, taken one at a time with
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`
after a rebuild whose mtime (`16:37:19`) is newer than `src/demo.rs` (`16:36:41`) and
`src/main.rs` (`16:36:44`):

- Army: `docs/research/captures/2026-12-13/palette-army.png`, crop `crops/palette-glyphs/palette-army.png`, reference `docs/research/screens/01-landing-army.png`, crop `crops/palette-glyphs/ref-01-landing-army.png`
- Animals: `docs/research/captures/2026-12-13/palette-animals.png`, crop `crops/palette-glyphs/palette-animals.png`, reference `docs/research/screens/02-animals.png`, crop `crops/palette-glyphs/ref-02-animals.png`
- Mythical: `docs/research/captures/2026-12-13/palette-mythical.png`, crop `crops/palette-glyphs/palette-mythical.png`, reference `docs/research/screens/03-mythical.png`, crop `crops/palette-glyphs/ref-03-mythical.png`
- Terrain: `docs/research/captures/2026-12-13/palette-terrain.png`, crop `crops/palette-glyphs/palette-terrain.png`, reference `docs/research/screens/04-terrain.png`, crop `crops/palette-glyphs/ref-04-terrain.png`

All 29 brushes exist in both orders; neither side has a brush the other lacks. Chip order in every
capture matches the reference exactly. No chip is empty, doubled, or cut off by its chip box or
the panel (verified on the crops, including a 4x zoom crop
`crops/palette-glyphs/army-first-chip.png`). The defect pattern is not emptiness: it is
silhouette and tint. Wide silhouettes (cavalry, dragon, snake, piranha, alligator, cheetah)
shrink to a low, small strip because `ui/chip.rs` fits by `max(width, height)`, and several
figures lose the prop, limb or colour block that makes them identifiable.

One cross-tab defect first, because it affects all four captures: the selected chip has no
visible selection. Each scene selects the tab's first brush, and the reference boxes that chip
(pale blue fill, blue border). In ours no chip is outlined or filled differently in any capture,
including the 4x crop. `ui/palette/chips.rs` asks for a 2px `chip_selected_border`, and
`ui/chip.rs` then paints a full-tile white field rect inside the chip, which covers the border.

## Army

Reads right: Soldier (blue, helmet, gun bar — gun is a short grey bar at mouth height in the
zoom crop, weak but present), Sniper (tan wide hat, gun line), Roman (red, spear/shield hinted),
Archer (green hood, bow readable at the chip's right edge, thin).

Does not read right:

- **Flamethrower**: ours is a blue oval with two yellow goggle dots and a grey blob; the
  reference is black over red with a long horizontal nozzle. The red tank is a thin strip at the
  left edge. At chip size it reads as a blue soldier with goggles, not a flamethrower. Wrong
  tint (blue body vs black/red) and the hose/nozzle assembly collapsed.
- **Grenadier**: ours is a turquoise oval under a helmet with the weapon reduced to a small tan
  nub at the lower right; the reference carries a dark bomb/grenade at the side. The tint band
  is close, the identifying prop is effectively missing.
- **Cavalry**: the worst Army chip. The reference is a white horse with a yellow rider and a
  raised spear. Ours is a small tan wide shape with a hat-like top and four stub legs, like a
  table or a beetle; no horse head/neck, no rider figure, no spear. It does not read as cavalry
  at all.
- **Ninja**: dark blue rather than the reference's black, the red headband tails read, but the
  swords are missing (reference crosses two blades at the body). Reads as a ninja-ish head;
  borderline.

## Animals

Reads right: Ant (red, three-part body, antennae, legs — the clearest animal chip), Boar
(brown quadruped with snout, though lighter/oranger than the reference's dark brown and the
legs are stubs), Rat (mouse silhouette with tail and round ear, but tinted orange-tan where the
reference and catalogue colour are grey-brown — silhouette passes, value band does not).

Does not read right:

- **Ape**: ours is a bright purple upright blob; the reference is a dark grey hunched gorilla in
  profile with long arms to the ground. Tint is wrong (purple vs near-black grey), posture is
  upright not hunched, head/face merged into the body. Reads as a purple creature, not an ape.
- **Alligator**: ours is a flat bright-green strip at the chip's baseline, head indistinct at
  the right end; the reference is a longer green crocodile in profile with a raised snout and
  visible legs. Correct hue family, but so flattened it reads as a slug with bumps.
- **Piranha**: ours is a solid blue round fish (pointed top fin, eye); the reference is a grey
  piranha with a red belly, spiny fins and teeth. Belly and fin structure are gone and the tint
  is solid blue vs grey-over-red. Reads as "fish", not piranha.
- **Snake**: ours lies flat as a horizontal green slug with an eye; the reference rears up in an
  S with the head raised. Reads as a worm/slug, not a snake. The fitted-by-width squash is the
  visible cause: a horizontal silhouette fills the chip width and its height collapses.
- **Cheetah**: ours is a plain tan four-legged cat/dog standing still, no spots; the reference
  is a spotted cat in a running stride. The animal family reads; the cheetah does not.

## Mythical

Reads right: Slime (pink dome — the only Mythical chip that reads at a glance, though the
reference's large front eyes shrink to two dots on top), Mage in part (pointed wizard hat
recognisable; see below).

Does not read right:

- **Zombie**: ours is a bright green upright oval with feet at the bottom and eyes at the right
  edge; the reference is a hunched green figure with spiky hair strands and both arms thrust
  forward. No arms, no hair, no hunch. Reads as an alien blob.
- **Mage**: hat yes, everything else no — the reference's white beard, robe and staff with a
  blue orb are absent; ours is a small purple body under an oversized blue hat. A player can
  guess "wizard" from the hat alone, nothing more.
- **Giant**: ours is an orange oval with one eye and two thick legs; the reference is a larger
  tan cyclops carrying a club. One eye carries the identification, but the club is missing, the
  tint is orange vs skin-tan, and nothing about the chip says giant (it is the same size as
  every other chip, which matches the reference grid — the club and bulk are what is missing).
- **Dragon**: ours is a tiny red quadruped in profile, like a lizard or small dog; the
  reference has horns, a winged back, a long neck and a red/yellow belly. No horns, no wings,
  no tail shape to speak of. Does not read as a dragon.
- **Necromancer**: ours is a purple hooded head with eyes, on a barely visible body; the
  reference is a near-black hooded figure holding a skull-topped staff. Staff/skull missing,
  tint bright purple vs near-black. Reads as a hooded figure, not a necromancer.

## Terrain

Reads right, partially: Banana Peel (yellow peel shape recognisable, though flatter and lower
than the reference's upright peel), Barrel (red, barrel-tall — but a plain red rounded
rectangle: no bands, no yellow diamond hazard mark), Tree (green canopy on a stem —
recognisable as a tree, but the trunk is green/thin where the reference's is brown, and the
canopy is bright lime vs olive).

Does not read right:

- **Wall**: ours is a solid red rectangle; the reference is a dark grey rounded brick slab. The
  catalogue colour is mid-grey (`0.5,0.5,0.5`), so the red is not the brush tint — the chip
  paints terrain through the unit-silhouette path and lands on the wrong colour outright.
  Wrong tint, wrong surface: no brick edge, no rounding visible at this size.
- **Water**: ours is a tiny flat blue smear at the chip's baseline; the reference is a tall
  blue droplet. Reads as a puddle or paint dab, not the water drop a player picks for a pool.
  The fit-by-width squash again (a droplet silhouette scaled by height would fill the chip).
- **Ice**: ours is a flat blue rectangle with a dot, like a screen or card; the reference is a
  pale isometric cube with visible top and side faces. No cube faces, wrong value (saturated
  blue vs pale ice blue).
- **Mines**: ours is a red mound with a dark slot, like a helmet or a mouse; the reference is
  an olive disc with a red centre seen from above. Wrong tint (red vs olive), wrong view
  (side mound vs top disc), the red centre that names the mine is inverted into the whole body.

## Ranked defects for the next lanes

1. **Terrain chips paint the wrong thing (Wall red, Mines red mound, Ice flat rectangle,
   Water smear).** Four of seven terrain chips do not show the terrain object. Terrain chip
   art needs its own shapes (dark slab, droplet, faceted cube, olive disc with red centre)
   instead of the unit silhouette path. Crop `crops/palette-glyphs/palette-terrain.png`.
2. **Cavalry and Dragon do not read as their creatures** (no horse/rider; no horns/wings).
   Animals/Mythical silhouettes for the wide quadrupeds need head, neck and rider/wing shapes
   that survive at chip size. Crops `palette-army.png`, `palette-mythical.png`.
3. **Snake, Alligator and Zombie lost their posture** (flat slug, flat strip, armless oval).
   The identifying shapes are the raised S-neck, the crocodile profile and the forward arms;
   all three are absent. Crops `palette-animals.png`, `palette-mythical.png`.
4. **Tint bands wrong on Ape (purple), Piranha (solid blue), Necromancer (bright purple),
   Rat (orange-tan) and Flamethrower (blue).** Silhouettes for Ape/Rat are passable; the colour
   is what misidentifies them. Reference crops `ref-02-animals.png`, `ref-03-mythical.png`.
5. **Props missing at chip size:** Grenadier's bomb, Ninja's swords, Mage's staff/beard,
   Giant's club, Necromancer's skull staff, Barrel's hazard diamond. Each chip keeps the body
   and drops the object that names the brush.
6. **Selected chip is invisible in all four tabs** (see Scenes). Fix at the chip interior: the
   full-tile field rect in `chip_shape` covers the 2px selection border, and the selection
   fill `chip_selected` is never used as the chip fill.
7. **Wide silhouettes shrink vertically** (`ui/chip.rs` fits by `max(width, height)`): Snake,
   Alligator, Cheetah, Dragon and Cavalry all sit as low strips. A per-brush fit or a
   height-aware minimum would restore them without touching the narrow figures that read fine.

## Gate

`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-glyphs-gate.log 2>&1`

GATE_EXIT: 0

- `test result: ok. 1272 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 182.13s`
- `test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 88.29s`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
