# 2026-12-13 — two Dragons in one frame wear two different wings: diagnosis

## Verdict

The difference is legitimate, and the brief's premise needs one correction: the four Dragons are
not two pairs of resting units. Per side, the leading Dragon is in a leap (pose wings 1, flap 1)
and the trailing Dragon is in the folded-wing pose (wings 0, flap 0). The small patch is the
folded resting wing. The large diamond is the spread wing part-way through its downstroke, swept
down and back below the shoulder, exactly as the reference shader sweeps it
(`dragonBean`: "from raised high over its back to swept down and back below it"). No production
change to `src/visuals/dragon.rs` or `src/visuals/dragon_wing.rs` was needed; the change is the
two-unit tests the brief asked for, plus this report.

## Evidence

A temporary diagnostic print in dragon_wing's draw (env-gated, removed after use; the file is
clean in the final diff) ran on the bestiary snap frame. One line per wing, field coordinates:

| Dragon | pose (wings, flap) | spread | beat | near-wing bbox | on screen |
| --- | --- | --- | --- | --- | --- |
| left, trailing | 0, 0 | 0 | 0 | 271,189 – 297,205 (25.7 × 15.2) | small folded patch |
| left, leading | 1, 1 | 1 | −0.910 | 345,175 – 391,214 (46 × 39) | large diamond |
| right, leading | 1, 1 | 1 | −1.192 | 925,197 – 969,235 (44 × 38) | large diamond |
| right, trailing | 0, 0 | 0 | 0 | 999,159 – 1025,174 (25.6 × 15.2) | small folded patch |

(Far wings tracked the same pose at spread × 0.95 in every case: no near/far swap, no spread
term applied twice. A fifth pair of lines at bbox ≈ (6,10) is the editor's small preview Dragon,
also at rest.)

Ruled out by the same lines: orientation and mirroring (each facing carries one folded and one
diamond wing; the two resting bboxes are the same size under opposite mirrors), and any
time/seed effect at rest (open 0 and flap 0 force spread 0 and beat 0 regardless of clock or
seed, in `Leap::new`).

## Cause chain, from the code that is not mine to change

- `src/sim/dragon_pose.rs:36-44`: wings is 1 exactly through a leap phase, flap 1 with it;
  otherwise both 0. So the pose weight the brief suspected is real, and it is the sim's leap
  state, not a draw-side variance.
- `src/sim/dragon_leap.rs:43,71-85`: the leap needs an acquired target; beyond 260 px (or a
  blocked/wet line) the trigger fires. The leading Dragon of each pair is the one closer to the
  enemy line, so it sights an enemy first and leaps; the trailing Dragon has no target yet, the
  trigger returns false, and it walks with wings folded. The pair is a leap-in-progress next to
  a folded-wing walker, caught mid-transient by the paused frame.
- `src/visuals/dragon_beat.rs:55-57`: with flap 1, beat runs from DRAGON_WING_UP (0.3) to
  DRAGON_WING_DOWN (−1.5) over the downstroke; the two leaping Dragons sit at −0.91 and −1.19,
  spread 1 (rising is 0 on the downstroke, so no fold). Rotating the open fan by that angle
  about the shoulder puts its tips below the belly line — the diamond. It is the shader's own
  downstroke extreme, not a folded wing misdrawn.

## What changed

No production code. `src/visuals/dragon.rs` and `src/visuals/dragon_wing.rs` have no diff (the
diagnostic print was removed). The diff is tests:

- `src/visuals/tests/layers_dragon_pair.rs` (new, 160 lines): draws two resting Dragons into
  one shape, opposite facings, different clock, dart seed and stride phase, and reads both near
  membranes back out of the shared shape.
  - `two_resting_dragons_in_one_frame_draw_equal_wings`: canonical (unmirrored, feet-relative)
    wing extents of the two units agree within 0.01 body radii on every edge.
  - `the_resting_wing_lies_over_the_back_not_the_torso`: grid-samples the near membrane; the
    back band is y ≤ −1.35 radii (torso centre at −1.2), and at least 95% of the painted wing
    area must lie inside it. The folded polygon's lowest point is its root at −1.37, so the
    measured fraction is 1.0, with nothing below the torso's centre line. (Contrast, computed
    on the same grid: a spread wing at beat −1.0 keeps only ≈42% of its area in the band.)
- `src/visuals/tests/layers.rs`: two registration lines (mine sit beside the cavalry lane's).

Both tests pass under a targeted run (`cargo test dragon_pair`: 2 passed). Per the brief, no
full gate was run; another lane's files are mid-edit in this tree.

## Capture

Rebuilt first: `target/debug/battle-draw` at 19:53:36 SGT, newer than
`src/visuals/dragon_wing.rs` (19:51:30) and the new test file (19:53:00). Snap:
`docs/research/captures/2026-12-13/crops/dragon-wing-fix/bestiary.png`, with
`dragons-pair.png` as the side-by-side crop (left pair left, right pair right, mirrored).

My reading of the crop: each pair reads trailing-folded, leading-diamond, the diamond's tips
swept down past the belly on the downstroke. The legs still end above their shadows on all four;
that is the geometry file's foot placement (brief line 13), not wing-related, and outside this
lane's files, so it is unchanged.

## Decision recorded

Resting Dragons always draw the folded wing over the back, identically, at either facing. A
leaping Dragon part-way down its stroke draws the large swept-down wing, also identically at
either facing. The paused bestiary frame mixes the two states because the leading Dragon leaps
first; that is the sim's leap trigger working per unit, so the wing draw keeps the shader's
shape for both states and the tests now hold the resting half of that contract against a
two-unit frame.
