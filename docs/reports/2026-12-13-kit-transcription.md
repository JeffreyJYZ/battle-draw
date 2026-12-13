# 2026-12-13: kit transcription: bomb, katana, staffs, zombie arms, rider

Transcribed the six missing pieces from the reference shader's own branches into
`tools/geom/shapes.ts` at rest (pose/sway channels 0, each branch's pivot and angle kept),
colours and rim weights from the shader's palette/`inked()` calls in `tools/geom/accents.ts`
and `tools/geom/ink.ts`, regenerated `assets/data/unit-geometry.json` with
`bun tools/geom/gen.ts` (never hand-edited), and wired the new weapon tags into the sway
mapping in `src/visuals/desc.rs` (`PartKind::Weapon`, so a held part still lags about `HAND`
instead of detaching from its handle). No commits.

## Per brush

| brush | reference branch | ops added (tag: geometry in `g`) | extent at unit scale |
|---|---|---|---|
| Grenadier | `beanWeapon` shape 8, `h = g-HAND`, `pose.y<=0.5` | `bomb`: circle (0.8,-0.795) r 0.38; `bomb.fuse`: taper (0.93,-1.095)-(1.07,-1.345) r 0.06 | bomb extent 1.180, fuse 1.405 (gate 0.032) |
| Ninja | `beanWeapon` shape 46, pivot HAND-(0.05,0.05), angle -0.75 | `katana.grip`: taper (0.134,-0.504)-(0.529,-0.872) r 0.095; `katana.guard`: ellipse r (0.06,0.2) at (0.573,-0.913) turned -0.75; `katana.blade`: two tapers along the `0.07*x^2/3` curve to (1.908,-2.048) | blade 2.058, grip 0.967, guard 1.065 |
| Mage | `beanWeapon` shape 21, pivot HAND+(0.25,0), rot -1.45 | `staff`: taper (0.704,-0.001)-(0.993,-2.383) r 0.12; `staff.orb`: circle (1.029,-2.681) r 0.32 | staff 2.503, orb 3.001 |
| Zombie | `zombieArm`, `w = g-HAND`, halfLen 0.675 | `arm.far`: box (1.025,-1.095) half (0.575,0.05) round 0.1, back stage at 0.78x tint; `arm.near`: box (1.025,-0.595), weapon stage | both 1.700 |
| Cavalry | `cavalryBean` rider: `rg=(g-rc)/0.46+BODY_C`, rc (-0.18,-2.2); HAT_19; lance rot -0.62 from (0.3,-1.78) | the wide hat is gone. `rider`: body ellipse (0.4692,0.5175) at rc, carried in the body layer (the shader paints it in unit `base`, as the horse is); `rider.eye`/`rider.pupil`: scaled beanFace ellipses; `rider.helmet`: dome cut at g.y=-2.4185; `rider.plume`: ellipse (0.0828,0.1564) at (-0.295,-2.754) turned 0.5; `lance`: shaft taper raised to (1.887,-2.913); `lance.tip`: steel taper to (2.074,-3.047); `lance.flag`: pennant taper (1.591,-2.554)-(1.932,-2.798) | helmet 2.768, plume 2.897, lance 2.997, tip 3.058, flag 2.817 |
| Necromancer | `beanWeapon` shape 45, pivot HAND+(0.2,0), rot -1.5; skull counter-rotates upright | `staff`: taper (0.690,0.053)-(0.860,-2.341) r 0.11; `staff.skull`: dome circle (0.888,-2.790) r 0.38 smin jaw box (0.908,-2.470) half (0.2,0.12) round 0.04. Existing tags kept, so the sway mapping is unchanged | staff 2.451, skull 3.170 |

Extent gate (`src/visuals/draw.rs:111`, `MIN_PART_PX` 0.55 in `src/visuals/frame.rs`): at a
bean's radius of 8.63 points the drop threshold is 0.032 radii. Every new layer above clears
it by an order of magnitude, and each new layer's bounding box is at least 1.19 points in
both dimensions at that radius (smallest: the rider pupils' layer height), so none of them
vanishes at drawing size. The Rust test `new_layers_survive_the_extent_gate_at_unit_scale`
asserts both checks from the parsed descriptions.

## What was not transcribed, and why

- Animated paint, not geometry: the bomb's spark star and highlight, the mage orb's pulsing
  glow disc and flare star, the katana's throwing-star flick, the necromancer skull glow
  (`raise > 0.05`, off at rest), and the lance pennant's sine wave. The mage orb is drawn at
  its rest colour (spell 0, `(0.55,0.95,1.0)`); the reference recolours it per spell through
  `more.w`, which this port does not model.
- The necromancer staff's `0.04*sin(w.x*6)` gnarl: under half the staff's own radius, dropped.
- The rider's boot ellipse on the flank and the HAT_19 brim line: paint inside the horse
  outline, no silhouette. The rider's mouth is likewise paint.
- Zombie hair: the audit allows it optionally; the brief names only the forward arms, so the
  three `HAT_3` segments were left out.
- Pose channels (`pose.w` raise, `pose.x` aim, dash and cut angles, `ZOMBIE_LIMP` for a dead
  zombie) stay at their rest values, exactly as the already-transcribed Soldier rifle does.
  A dead zombie will therefore still show forward arms where the reference hangs them limp.

## Proof

- The kit assertions live in three sibling modules under `src/visuals/tests/` (registered
  from `src/visuals/tests/layers.rs`), split by subject at the 200-line cap:
  `kit_weapons.rs` (116 lines; Grenadier, Ninja, Mage, Necromancer),
  `kit_body.rs` (65 lines; Zombie, Cavalry), `kit_untouched.rs` (109 lines; collateral).
  - `weapon_kit_is_in_the_silhouette_and_its_layer` / `body_kit_is_in_the_silhouette_and_its_layer`:
    for each brush, a probe point only the new geometry covers must read inside both the
    entry silhouette loops and the named layer's own loops in the generated file.
  - `weapon_layers_survive_the_extent_gate_at_unit_scale` / `body_layers_survive_the_extent_gate_at_unit_scale`:
    every added layer's extent and bounding box at radius 8.63 (see above; the Necromancer's
    existing `staff`/`staff.skull` tags are asserted too).
  - `cavalry_lost_the_wide_hat`: no `hat.brim`/`hat.crown` layer remains on Cavalry.
  - `necromancers_skull_is_raised`: the Necromancer skull layer no longer covers its old
    waist point (0.8,-0.36) and its top reaches past y -3.0 beside the hood.

### Collateral proof against `7ec4d6d`

Regenerating `assets/data/unit-geometry.json` is where unintended changes hide, so the
painted loops of every brush this lane did not touch were compared byte-for-byte against
commit `7ec4d6d` (`git show 7ec4d6d:assets/data/unit-geometry.json`), the last commit whose
geometry file this lane's regeneration started from (`git diff 7ec4d6d HEAD --stat --
assets/data/unit-geometry.json` is empty, so `7ec4d6d` and the pre-lane `HEAD` file agree).

The comparison hashes, per brush, the f32 bits of the rest entry loops (the painted
silhouette), the rest layer loops with their tags, and each pose's entry loops (FNV-1a,
32-bit, as in `kit_untouched.rs`). Two independent runs of it agree:

1. The Rust test `untouched_brushes_paint_byte_identical_silhouettes`
   (`src/visuals/tests/kit_untouched.rs`, run in the gate below) recomputes the hashes from
   the regenerated file and asserts the table recorded from `7ec4d6d`.
2. A standalone script recomputed the same hashes from both
   `git show 7ec4d6d:assets/data/unit-geometry.json` and the regenerated working-tree file:
   all 23 untouched brushes matched (`UNTOUCHED identical=23 differs=0`), and exactly the
   six touched brushes differed (Grenadier `dd376c60` to `cae5d428`, Cavalry `f266b28a` to
   `70e077e2`, Ninja `c024b37b` to `e72eb362`, Zombie `9c9ec4dd` to `53daa4f4`, Mage
   `3612f75a` to `98db1634`, Necromancer `8d481887` to `fdea05f2`).

The 23 untouched brushes, with their `7ec4d6d` hashes (identical in the regenerated file):
Soldier `44729c0a`, Flamethrower `974c23f0`, Sniper `ffd72e9b`, Roman `46162a47`,
Archer `ff60ba1c`, Boar `69c2d7eb`, Rat `e0b2cbf5`, Ant `4c6f8044`, Ape `9d6ddea6`,
Alligator `bc468b51`, Piranha `4f7743b7`, Snake `1f6aed28`, Cheetah `8d058694`,
Slime `bd37b039`, Giant `0a3eafc5`, Dragon `f17b5dee`, Wall `d568932d`, Water `1622c2ec`,
Ice `6f60b178`, Mines `5902f886`, Banana Peel `6b1941bf`, Barrel `35841166`,
Tree `a7699d37`. A green suite alone does not establish this; the hash comparison against
`7ec4d6d` does.
- Captures, taken after a rebuild with the binary (17:57:11 SGT) newer than every source
  file (`kit_weapons.rs` 17:56:20, `kit_body.rs`/`kit_untouched.rs` 17:56:10,
  `desc.rs` 17:57:07, `unit-geometry.json` 17:46:53):
  - `docs/research/screens/kit-2026-12-13/running-battle.png` (`--snap-state=running-battle`).
    Note: this scene's drawing is built by `push_demo_drawing` in `src/demo.rs`, which seeds
    only Soldier and Sniper strokes, so the field capture cannot show the new kit; the field
    proof is the silhouette/layer tests above, which read the same loops `draw_layers`
    paints. I did not edit `demo.rs` (outside this lane's files) to seed the six brushes.
  - `docs/research/screens/kit-2026-12-13/palette-army.png` and `palette-mythical.png`
    (`--snap-state=palette-army` / `palette-mythical`), read at crop scale: the Grenadier
    chip holds its black bomb at its front; the Cavalry chip is a horse with a helmeted
    rider and a raised lance, not a hat on a table; the Ninja chip carries the katana
    diagonally; the Zombie chip reaches both arms forward; the Mage chip stands its staff
    with the pale orb at its top; the Necromancer chip raises its staff with the pale skull
    beside the hood. All six read at chip size.
- Gate: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-kit-gate.log 2>&1`
  finished `GATE_EXIT=0`, with:
  - `test result: ok. 1294 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 171.01s`
  - `test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 111.49s`
  - `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

## Files changed

- `tools/geom/shapes.ts`: the six brushes' ops and notes (Cavalry's hat ops replaced by the rider).
- `tools/geom/accents.ts`: colours/stages for `bomb`, `bomb.fuse`, `katana.*`, `staff`, `staff.orb`,
  `arm.far`, `arm.near`, `rider.*`, `lance.tip`, `lance.flag` (Cavalry's hat accents removed).
- `tools/geom/ink.ts`: rim widths from each branch's `inked()` call; `bomb.fuse`, `katana.grip`,
  `rider.eye`, `rider.pupil` are `paint()`-only in the shader, so they take no rim.
- `assets/data/unit-geometry.json`: regenerated with `bun tools/geom/gen.ts`.
- `src/visuals/desc.rs`: the new weapon tags join `PartKind::Weapon` (one match arm).
- `src/visuals/tests/kit_weapons.rs` (116 lines), `kit_body.rs` (65 lines),
  `kit_untouched.rs` (109 lines) + registration in `src/visuals/tests/layers.rs`: the
  assertions above, split by subject under the 200-line cap.
