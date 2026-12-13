# 2026-12-13 — the Sniper is two different creatures in one frame

## Why

`docs/research/captures/2026-12-13/crops/field-pass/team-centre.png` and `running-centre.png`: in a
single paused frame some Snipers are upright figures and others are flat capsules lying on the ground,
and every flat one carries a **detached ball behind it**. Two renderings of one brush in one frame means
something varies that should not — the same class of defect as the Dragon's two wings.

The detached ball is the more suspicious of the two: a rear appendage that follows the body but is not
joined to it reads as a dropped object.

`docs/reports/2026-12-13-battle-screens-look.md` also flagged that the prone figure reads as *fallen*
at unit scale, which matters because a player cannot tell a Sniper gone to ground from a casualty.

## What to do

1. Find why some Snipers render prone and some upright in the same frame. Prone is a real state
   (`stance.prone`, driven by `proneWant`), so the defect is not "prone exists" — it is that the two
   forms do not read as the same unit, or that a resting unit is prone when it should be standing.
2. Join or remove the detached ball: if it is part of the prone body (a backpack, a heel, a stock), draw
   it as one silhouette; if it is a stray layer, find what emits it.
3. Do not remove the prone behaviour — a Sniper going to ground is real. Make the prone form read as a
   Sniper lying down rather than as debris.

## Proof

- A test that the same brush in the same state paints one silhouette: prone Snipers in one frame have
  equal painted ink bounds within a stated tolerance, and upright ones likewise — the failure is a
  difference between units that share a state.
- A test that the whole prone silhouette is one connected ink body (4-neighbour), which is what "the ball
  is detached" violates.
- A capture of `--snap-state=team-paused` after a rebuild with the binary mtime confirmed newer, a crop of
  the Sniper cluster, and your own reading: can you tell a prone Sniper from a dead one?

## Rules

- Files you own: the Sniper's pose and layer code (`src/sim/stance*`, `src/visuals/*` for the prone mix)
  and a test module. If the fix needs `tools/geom/shapes.ts`, say so and coordinate — the cavalry lane
  has just finished there.
- Do not change any other brush's silhouette; pin one per category unchanged.
- 200-line cap with tests counted.
- **Do not run a gate** — other lanes are in the tree; report the diff and test names.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-sniper-posture.md`: why the two forms differ, what the ball was, the tests, the
crop, and whether a prone Sniper now reads as prone rather than dead.
