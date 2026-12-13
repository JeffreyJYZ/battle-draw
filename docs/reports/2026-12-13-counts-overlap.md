# 2026-12-13 — counts when the field cannot be counted

## Verdict

**Inherent divergence, no defect.** At the captured scene tick the panel, `counts()`, `team_counts()` and an independent tally of the simulation's own unit list agree to the unit, in both the merged bestiary panel and the per-team panel. The eye-count failure is real but it is a property of the field, not of the numbers: opposing and friendly centres come within a few pixels of each other, so silhouettes merge while every body is still alive and counted. The panel is the only reliable count in a crowded field, which is what it is for. No code changed.

## Method

A temporary probe test (removed after the run, no code diff remains) built the two `demo` scenes exactly as captured, `snap_state(Bestiary)` and `snap_state(TeamPaused)`, each held at 180 ticks (`src/demo.rs:670-682` and `:767-802`), tallied `world.units` independently (alive, non-prop, grouped by `def`, then by team), rebuilt a `Snapshot` from the world (`Snapshot::rebuild`, `src/sim/snapshot_rebuild.rs:54-71`, brush equals `def`), called `counts()` and `team_counts()` (`src/battle/hud/counts.rs:11-66`), and read the rendered panel rows back through the view dump. The tally never calls the counts code, so agreement is not circular.

## Sim against panel, at one tick

Bestiary, tick 180, nothing dead: world tally by brush is Dragon (20) 4, Cavalry (6) 6, Alligator (12) 4, Zombie (16) 12, Soldier (0) 12, total 38 alive of 38 in the world list, 0 props alive, no team outside 0/1. `counts()` returns `[(20, 4), (6, 6), (12, 4), (16, 12), (0, 12)]` and `team_counts()` returns `[(20, 2, 2), (6, 3, 3), (12, 2, 2), (16, 6, 6), (0, 6, 6)]`, and the rendered rows read `count-20` 4 Dragon, `count-6` 6 Cavalry, `count-12` 4 Alligator, `count-16` 12 Zombie, `count-0` 12 Soldier. The panel numbers in the field pass, 4 Alligator / 12 Zombie / 12 Soldier, are exactly these.

Team-paused, tick 180: world tally is Soldier (0) 19 (team 0: 10, team 1: 9) and Sniper (2) 18 (9 and 9), with 9 dead correctly excluded, 46 world units, 37 alive in the snapshot, `left_alive` 19 and `right_alive` 18. `counts()` returns `[(0, 19), (2, 18)]`, `team_counts()` returns `[(0, 10, 9), (2, 9, 9)]`, and the rendered rows read Red Soldier 10, Red Sniper 9, Blue Soldier 9, Blue Sniper 9. Every route to the number lands on the same number.

## Why the eye loses the count anyway

The centres are the proof. In the bestiary the closest Alligator pair is an opposing pair at 4.9 px centre distance (team 0 at (645.3, 374.4), team 1 at (640.4, 374.6)) with radius 15.0 each, so two bodies occupy one body outline, which is the two-eye-stalk silhouette in the field pass crop. In team-paused the closest Sniper pair is 2.6 px apart and the closest Soldier pair 3.9 px apart (radius 8.63 each); 5 Sniper pairs and 2 Soldier pairs have centres closer than the sum of their radii. Collision discs are already the smaller measure: a unit's drawn quad spans 6 times its radius across (`src/sim/snapshot.rs:41-44`), so bodies merge visually well before their centres touch, which is why the Zombies, whose closest centres are 22.7 px apart, still read as merged heads at field scale. Nothing in the counts path drops, merges or double-counts a body; the drawing simply paints two bodies on top of each other.

## What the reference does with an overlapping field

The reference counts slots, not silhouettes. Its `countByType` (`docs/research/assets/c3e6031.pretty.js:7050-7058`) zeroes an array and increments it for every unit slot with `alive == 1`, by type, with no distance, visibility or overlap term, so a merged pair contributes 2 exactly as ours does. Its panel (`UnitCounts` in `docs/research/assets/1ba73cf.js`) polls that count every 150 ms and renders one row per type holding only an icon, the number and the name, folding past seven rows behind `+N more`; the panel carries `pointer-events:none` except for that button. There is no per-unit marker, highlight or hover anywhere in the extracted template or CSS, so the reference offers a player in a crowded field nothing more than the number. The one real difference is row order: the reference sorts by descending count (previous order, then brush id, breaks ties), where this port keeps first-appearance order so rows cannot swap mid-battle, already recorded in `docs/reports/2026-12-13-counts-order.md`.

## Cheap honest improvement, and why there is none in scope

The spawn-order row order the brief suggests already exists in `counts()` and `team_counts()` (first appearance, dead-or-alive, `src/battle/hud/counts.rs:5-10`), so the eye can follow one brush's row without it moving. A vertical offset for overlapping same-brush units is not a counts change: it belongs to spawn placement or movement in the sim and to the drawing, both outside the files this lane owns, it would change positions and fights rather than legibility alone, and the reference has no such offset. Per-unit markers or a highlight would be a new surface in the drawing and chrome. Both are the art-or-new-surface case the brief says to stop at.

## Disposition

Recorded as an inherent divergence: the counts panel is correct against the simulation's unit list at the tick, by direct tally, in both panel forms. Field-pass item 7 closes as a field-legibility property of crowded, converging units, shared with the reference, not as a defect in `src/battle/hud/**`. No test was added and no counts code was touched, per the brief's divergence branch; the probe's numbers above are the evidence, and the existing `counts_tests` and `teams_tests` suites remain the guards on the counts path.
