# 2026-12-13 — the Sniper prone fix

## Why two forms in one frame

State, not paint variance. A Sniper draws prone only when `stance.prone >= 0.5`
(`src/sim/pose.rs`, `PRONE_AT`), and `stance.prone` ramps up only through the extracted gates
in `src/sim/stance_prone.rs`: a target at least 300 px away, state `Engage` or `Alert`, the
body still (`vel <= 1`), settled (not burning, stunned or airborne), after a settle dwell of
roughly 0.75–1.125 s; it stands again inside 260 px, when moving, fleeing, or idle over 4 s.
The ramp down takes 0.7 s.

In `team-paused` (the round ticked 3 s, then held) the left Snipers have reached their
holds-ground stop with a target past 300 px, so they are down. On the right, some Snipers are
down and some are still upright and closing — see `team-right-mixed.png`, where the upright
beige figures have boots apart under them and the prone ones are flat, rifles forward. Both
forms in one frame is therefore legitimate; what was wrong was how the prone form painted.
No sim change was made: the gates are the bundle's own, and `src/sim/stance_tests.rs` already
pins them.

## What the ball was

The prone boots, emitted by the geometry generator. `tools/geom/poses.ts` built the prone feet
as two separate ellipse ops tagged `feet`. In `tools/geom/layers.ts` only a `min()` tagged
`feet` splits into boot layers, and the accent table names its key `foot`, so the loose `feet`
ops matched no accent and fell into the body layer. The body layer's SDF is then
`min(body ellipse, boot, boot)`, and the far boot (centre (-1.87, -0.30), radius 0.33) ends at
x -1.54 while the body ellipse's rear at that height reaches only about -1.36: a 0.18-radii gap
that marching squares cut as a second body loop, painted in the body colour. That loop is the
detached ball behind every prone Sniper in the field-pass crops.

## The fix

`tools/geom/poses.ts`, `sniperProne()` only (the standing Sniper in `tools/geom/shapes.ts` was
not touched, so no coordination was needed there):

- the two loose boot ellipses become one `min()` op tagged `feet`, which `layers.ts` splits
  into `foot.0`/`foot.1` boot layers in boot colour, exactly as the standing Sniper draws;
- two tapered body-coloured legs run from inside the stretched body out to each boot's centre,
  so the trailing boots are joined to the body as one silhouette.

`assets/data/unit-geometry.json` was regenerated with `bun tools/geom/gen.ts`. Against HEAD the
regeneration changes only the Sniper entry (mine) and the Cavalry entry (the cavalry lane's own
uncommitted shape changes, reproduced from their current `shapes.ts`/`accents.ts`); every other
brush is byte-identical.

## Tests

New module `src/visuals/tests/sniper_prone.rs` (192 lines, wired in `src/visuals/tests/layers.rs`),
rasterising the painted fills of `draw_unit_pose` on a feet-anchored grid:

- `a_prone_sniper_is_one_connected_body` — prone ink at both facings is exactly one
  4-connected body and lies wider than tall;
- `prone_boots_are_boot_layers_and_the_body_is_one_loop` — the prone layers carry
  `foot.0`/`foot.1`, the body layer marched one loop, the silhouette has one outer loop;
- `same_state_snipers_paint_equal_bounds` — prone and upright Snipers at three positions and
  both facings paint equal ink bounds within one grid step (0.75 pt);
- `one_brush_per_category_is_unchanged` — pinned rest areas: Soldier 4.3868 (Army), Sniper
  4.6479 rest, Boar 3.7676 (Animals), Zombie 4.4438 (Mythical), Wall 2.4905 (Terrain).

Targeted runs (no gate, per the brief): the four tests above pass, as do the existing
`a_prone_sniper_lies_lower_than_it_stands`, `every_pose_matches_its_branch_sdf` and
`the_pose_families_are_all_present`.

## Capture

Rebuilt first (`cargo build`); binary mtime 19:56:54 is newer than `tools/geom/poses.ts`
(19:53:37), `assets/data/unit-geometry.json` (19:54:08) and the test module (19:56:14).
Command: `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap
docs/research/captures/2026-12-13/sniper-prone-fixed.png --settle --snap-state=team-paused`.

Crops: `docs/research/captures/2026-12-13/crops/sniper-prone/team-left-prone.png` (left team,
all prone) and `team-right-mixed.png` (right team, prone beside upright).

Reading: a prone Sniper now reads as a Sniper lying down, not as debris and not as a casualty.
The stretched body lies along the ground with the wide hat and eyes up at the front, the rifle
pointing forward at eye height, and the legs trailing out behind to dark boots joined to the
body — the same hat, rifle and boot cues the upright Sniper carries, rotated into the ground
plane. No detached ball remains behind any prone figure in either crop.
