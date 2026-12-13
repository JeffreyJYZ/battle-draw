# 2026-12-13: the Dragon's folded wing now draws at rest

Lane: `docs/briefs/2026-12-13-dragon-wing.md`, behind it `docs/reports/2026-12-13-silhouette-audit.md` item 5 / Dragon line.

## What the gate was guarding

`src/visuals/dragon.rs:108,125` (before this change) had two locks, and they guarded different things.

The `m.dragon.at_rest()` lock kept the whole leap pose a pure overlay: the module said so plainly ("Every channel at rest draws nothing here: the resting silhouette stays the geometry file's own, byte for byte") and a test pinned the wingless rest draw at 9 shape ops, 5 fills, 277 points. It also skipped building a `Leap` at all for a resting Dragon.

The `leap.open > 0.0` lock inside each function kept the wing itself out whenever the `wings` channel was 0. That is the lock with a pose consequence: with wings folded in, the flap's beat and lift never touched a wing, because there was no wing. A test encoded that reading directly ("With the wings folded in, the flap alone draws nothing").

The reference does neither. In the bundle, `dragonBean` calls `dragonWing` twice, far wing behind the body and near wing over it, with no condition, and `spread` comes from `open` (`spread = open * (1.0 - DRAGON_FOLD * flap * rising)`). At `open` 0 the spread is 0 and the wing is the folded shape `dragon_wing.rs:74-80` already builds: wrist, three finger tips and root pulled in along the back. The beat still turns that folded shape when `flap` is 1, because `beat` does not read `open`. So the reference draws a folded wing at rest, and a folded wing turned by the beat if a pose ever sets flap without wings. Our sim never sets flap without a leap (`src/sim/dragon_pose.rs:36-44`: wings 1 and flap 1 through a leap, 0.35 through a kick, both 0 otherwise), so that second case is synthetic here, but the draw now follows the shader equation either way.

## What was relaxed

Only the two locks in `src/visuals/dragon.rs`. `behind` and `front` now return early only for a non-Dragon brush, build the `Leap` from the five channels, and draw their wing unconditionally with the leap's own spread, beat and lift. At rest that leap is all zeros, so the wing drawn is exactly the folded `open` 0 shape, unrotated and unlifted.

Everything the gates were protecting besides the wing stays protected:

- The jaws still draw only while the pose is live (`front` keeps an `at_rest` guard around `jaw::draw`, and `jaw::draw` itself returns below `jaws` 0.05, the shader's own threshold).
- The body warp in `dragon_warp.rs` is untouched. Its `at_rest` shortcut stays, and at rest the warp is the identity anyway (lift 0, tail swing 0, pitch 0).
- `src/visuals/dragon_wing.rs` needed no change. The folded shape, bones and claw at `open` 0 were already correct and are now reached at rest.

The 16 missing spines were not touched, as briefed. They live in `tools/geom/shapes.ts`, which this lane does not own, and the folded wing over the back does not depend on them.

## Painted extent, before and after

Measured from the built `Shape` at the layers fixture's spot and scale (feet at 400,400, quad 26, so one body radius is 26/6 points), all painted points (fills, the gradient body wash, and stroke centrelines):

- Rest draw counts: before 9 ops, 5 fills, 277 points. After 23 ops, 17 fills, 589 points. The difference is the two wings and nothing else: 14 ops, 12 fills, 312 points.
- Overall painted bounding box: unchanged, (387.39, 388.5236, 409.5745, 400.34622) before and after. The head and tail extremes own the box, so the wing does not widen it. The widening is over the back, between neck and tail.
- Over the back, in body radii, painted top against the geometry file's own loop top in the same x bin (the `widen` test's bins): bin [-1.45, -0.65) goes from the body outline at -1.705 to a painted top of -1.943, 0.238 radii above the back. Bin [-0.65, -0.15) goes from -1.7902 to -2.3399, 0.550 radii above. Before this change the painted top in both bins was the body outline itself, there being no wing.

## Tests

All in `src/visuals/tests/layers_dragon.rs`. Per the brief no gate was run; the targeted file was run (`cargo test --lib layers_dragon`), 7 passed. The coordinator gates the combined tree.

New:

- `the_folded_wing_widens_the_resting_silhouette_over_the_back`: painted points converted to body radii against `silhouette(20)` loops, asserting the painted top clears the body outline by over 0.15 radii in both back bins. This is the brief's first proof: measured from the painted shape, not from a layer name.
- `the_wing_leaves_one_brush_per_category_unchanged`: painted extents pinned to values measured before this change, one brush per category: Soldier (Army), Boar (Animals), Giant (Mythical), Wall (Terrain). This is the brief's second proof. The same probe run before and after the edit also showed Snake, Slime and Barrel extents unchanged, though only the four above are pinned.

Updated to the new behaviour:

- `a_leaping_dragon_spreads_wider_wings_than_a_walking_one`: now asserts folded span < kick span < leap span, where it asserted a walking Dragon drew no wing.
- `two_flap_values_draw_different_wings`: the folded-wing case now asserts the flap turns the folded wing, where it asserted the flap alone drew nothing.
- `at_rest_only_the_folded_wing_is_added` (was `every_channel_at_rest_is_the_current_draw`): pins the new rest counts and keeps the explicit-zeros-equals-rest assertion.

Unchanged and still passing: `an_open_jaw_differs_from_a_shut_one`, `the_tail_sweeps_and_the_head_turns`.

Line counts: `dragon.rs` 185, `dragon_wing.rs` 174 (unchanged), `layers_dragon.rs` 182, all under the 200 cap with tests counted.

## Captures

Binary rebuilt first (`cargo build`); `target/debug/battle-draw` mtime 2026-12-13 18:02:53, newer than `dragon.rs` (17:59:39) and `layers_dragon.rs` (18:02:41). `dragon_wing.rs` was not edited.

- `docs/research/captures/2026-12-13/dragon-wing-palette-mythical.png` (`--snap-state=palette-mythical`). Reading: the Mythical tab's fifth chip, the red Dragon, now carries a darker folded wing patch over its back, visible as a scalloped darker shape on the torso in front of the neck, where the wingless chip was plain body. It is subtle at chip size, a few points of extra height over the back (0.24 to 0.55 radii at unit scale), and it reads as a wing lying on the back rather than as a spread wing. The chip draws through the same `draw_layers` path as the field (`src/ui/chip/unit.rs` calls `draw_unit_pose` at `Motion::REST`, and `behind`/`front` are inside `draw_layers`), so chip and field agree by construction.
- `docs/research/captures/2026-12-13/dragon-wing-running-battle.png` (`--snap-state=running-battle`). Reading, stated plainly: this scene contains no Dragon. Its drawing is Soldier, Sniper, Wall and Tree strokes only (the counts panel reads 10 Soldier, 11 Sniper), because `push_demo_drawing` in `src/demo.rs` never draws brush 20 and `src/demo.rs` is outside this lane's files. So the field-at-rest wing has no picture in this capture; the evidence for it is the painted-shape tests above through the same draw path the field calls (`src/battle/field.rs` hands `draw_unit_pose` the same five channels, zero at rest when the Dragon is walking or idle), plus the chip capture. A field picture needs a scene that draws a Dragon, which is a `demo.rs` change for whoever owns it.

## Diff summary

- `src/visuals/dragon.rs`: module and `REST` docs updated; `behind`/`front` drop the `at_rest` and `open > 0` locks on the wing; the jaws keep their live-pose guard.
- `src/visuals/dragon_wing.rs`: no change.
- `src/visuals/tests/layers_dragon.rs`: two new tests, three updated, one helper (`all_points`) added.
- No commits, no pushes, no gate run, per the brief.
