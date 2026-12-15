# 2026-12-15: the Giant's club swing, both pose channels published

## Channels implemented

The audit (`docs/reports/2026-12-15-giant-club-channel.md`, section 4) is implemented end to end:

1. `src/sim/stance.rs`: `attack_time` returns `0.6` for the Giant (`unit_giant.js:67`); its decay
   reaches zero after two body poses' worth of time instead of the default `0.3`.
2. `src/sim/anim.rs`: `Anim::windup` integrates the bundle's `t = 1 - cooldown/0.6` at `10/s`
   (`c3:24145-24153`) only for a Giant in `Engage` with no active attack, and is zeroed outright
   while `stance.attack > 0`. Other brushes keep zero.
3. `src/sim/snapshot_motion.rs`: `giant_windup` (`pose.w`) and `giant_attack` (`pose.y`) ride beside
   `giant_lift`/`giant_tree`, zero for other brushes.
4. `src/sim/snapshot_rebuild.rs`: both published from `u.anim.windup` / `u.stance.attack`, gated on
   `UnitKind::Giant`.
5. `src/battle/field.rs` + `src/visuals/motion.rs`: both copied into `visuals::Motion`, plus the
   body tint the shader passes as `base` so the club's front arm fills with the unit's colour.
6. `src/visuals/giant_club.rs`: the shader's angle table (`rest -> -2.6 -> 0.55`, with
   `GIANT_SMASH = 0.15`, `GIANT_HOLD = 0.55`), the fist's travel
   `(0.62, -0.8) -> (0.45, -2.02)` through the reversed-edge smoothstep, the eating mix, the
   front arm from `ARM_SHOULDER` on the same fist, and the plain wooden club
   (`WOOD = (0.54, 0.35, 0.18)`) when `role == 0`.

The shader-only motion-blur smear (`:2495-2499`) and finger creases (`:2503-2511`) were not added.

## Tests (production paths, not copied constants)

- `src/sim/anim_tests.rs::a_giant_winds_up_only_in_the_last_six_tenths_of_cooldown`: long cooldown
  gives zero; a 0.3 s cooldown targets 0.5 and one 60 Hz tick lands exactly at `0.5/6` (the 10/s
  lag), settles at 0.5, and an armed attack zeroes it and its target.
- `src/sim/anim_tests.rs::windup_stays_zero_outside_a_giants_engage`: `Charge` and non-Giant
  brushes keep zero. The determinism test also compares `windup` bit for bit across two seeds.
- `src/sim/stance_tests.rs::a_giants_attack_pose_falls_over_six_tenths_not_three`: a real
  `stance::tick` leaves 0.5 at 0.3 s, still positive at 0.45 s, zero at 0.6 s.
- `src/sim/snapshot_tests.rs::the_animation_rows_are_index_parallel`: the Giant's seeded 0.4 / 0.75
  channels reach rows 0; the neighbouring Soldier reads zero for both.
- `src/visuals/tests/giant_carry.rs`: `a_tree_club_draws_wood_only_with_the_bit_set` (a bare Giant
  now draws `PLAIN_WOOD`, not nothing; a tree draws bark and canopy, not the bare handle),
  `two_windups_draw_the_tree_club_in_two_places` (canopy centroid moves 16 px left and up from
  wind-up 0 to 1, and the distinct-colour front arm's own fill rises with the fist), and
  `the_smash_sweeps_the_club_from_overhead_to_the_ground` (canopy crosses the body from
  `attack = 1` to `0.85`, falling 19 px; the bare club's wood does the same).
- `src/battle/field_unit_tests.rs::both_giant_pose_channels_reach_the_paint_pass`: two snapshots
  differing only in one `SnapMotion` row draw different ink for wind-up and for attack; the
  neighbour's row stays zero.

## Still proof, judged at 1x

Three snap states were added because no existing scene pauses a Giant mid-swing:
`giant-swing-rest`, `giant-swing-overhead`, `giant-swing-smash`. One helper
(`demo::scene_giant_swing`) builds a real battle, ticks the brain until the Giant uproots a tree,
engages a heavy victim at club reach, and ticks the real strike; the three states pause at the
strike's first tick, five ticks later, and after the pose ends. All three names are registered in
`SNAP_STATE_TABLE` and Rune's `AppSpec.scenes` (the existing cross-table test covers them).

Captured with `RUNE_OPEN_INACTIVE=1`, `--snap <path>` as a value, `--snap-state=<name> --settle`,
from a debug binary rebuilt after every source edit; each 2560x1440 PNG was downscaled with
`sips -z 720 1280` to exactly 1280x720. Copies:
`docs/research/captures/2026-12-15/giant-club/{rest,overhead,smash}-1x.png` and matching
`*-crop.png` details.

At 1x, on the left (tree-carrying) Giant:

| frame | club canopy in the 1x crop | verdict |
|---|---|---|
| rest | above and right of the head | unchanged rest angle, tree upright against the shoulder |
| overhead | high and behind the left shoulder, trunk over the back | `pose.w` reach is visible; canopy centroid ~60 px left of rest, the audit's 53 px tree-canopy band |
| smash | low and right, between the two Giants | `pose.y` smash is visible; the canopy centroid moves about 98 px diagonally from overhead (86 right, 48 down in the crop), in the audit's 52-104 px band |

The right (bare, stunned) Giant is identical in all three frames and draws a plain wooden club
down-right in every one, so the bare-club branch is visible and the comparison is not a global
sprite shift. No chrome clipping or overlap at 1280x720; the paused pill and counts row are the
usual battle chrome.

## Pin re-records (all with attribution)

Three pre-existing visual pins changed because a bare Giant now draws two new fills:

- `visuals/tests/layers_dragon.rs::the_wing_leaves_one_brush_per_category_unchanged`: Giant extent
  re-recorded from `(..., 404.94, 400.5409)` to `(..., 410.18555, 401.7811)`; the other three
  categories are unmoved.
- `visuals/tests/skeleton.rs::a_living_unit_draws_no_cage`: the cage check is keyed to the grey
  body tint, because the new plain club is a brown four-loop fill, not a rib cage. Same assertion
  strength, no relaxation.
- `visuals/tests/undead.rs::a_risen_giant_draws_rot_and_its_risen_arm_only_when_risen`: the living
  branch gained the club and front arm that the risen branch suppresses, so the fill-count delta
  is re-recorded from +2 to 0. Because that equality would hold through cancellation, the test
  now also pins each side separately: `PLAIN_WOOD` from `giant_club.rs` is present in the living
  draw and absent in the risen one, and a distinct skin tint proves the front arm is likewise
  living-only. The rot colour and the risen-arm reach stay pinned, the latter restricted to
  body-tinted fills so the brown club cannot mask it.

## Budgets and counts

No layer, op, geometry or audio budget constant was touched. The gate's budget tests are green.
`PARITY.md` row 87 was updated in both tables with the published channels and the remaining
shader-only deltas; its three later references were corrected. Script-checked counts before and
after the edit: 146 numbered table rows, exactly two row-87 entries, both still `differs`, and no
row added or removed. The captures directory holds three 1280x720 frames plus three 200x140 crops.

## Gate

`cargo fmt` then `cargo fmt --check`: both exit 0 before each gate. Three gate runs, all unpiped:
the first exposed three visual pin failures (re-recorded with attribution above), the second was
green, and the third was made after the undead test's cancellation assertion was strengthened.
Log paths, exit codes and every `test result:` line are listed below.

| run | log | GATE_EXIT | `test result:` lines |
|---|---|---|---|
| 1 (pin failures) | `/tmp/bd-club-gate.log` (overwritten by run 2) | 101 | `FAILED. 1387 passed; 3 failed; 17 ignored; 0 measured; 0 filtered out; finished in 81.93s` |
| 2 (pins re-recorded) | `/tmp/bd-club-gate.log` | 0 | `ok. 1390 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 102.22s`; `ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 85.17s`; `ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` |
| 3 (undead assertion strengthened) | `/tmp/bd-club-gate2.log` | 0 | `ok. 1390 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 133.64s`; `ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 111.48s`; `ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s` |

The targeted undead test after the strengthening: `ok. 1 passed; 0 failed; 0 ignored; 0 measured;
1406 filtered out; finished in 0.01s`. No commits, no pushes.
