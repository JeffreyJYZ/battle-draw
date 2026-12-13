# 2026-12-13 — two Dragons in one frame wear two different wings

## Why

`docs/research/captures/2026-12-13/crops/field-pass/bestiary-dragons-left.png` and its right twin show
four Dragons in a single paused frame, and their wings disagree: two carry the folded wing as a small
dark patch over the back, two carry it as a **large diamond covering the torso**. Same brush, same pose,
same frame — so the wing draw depends on something that should not vary between two resting units.

The last change added the folded wing at rest and proved it with a painted-extent test on one fixture.
That test cannot see this: it measures one Dragon.

Its legs also hover above their shadows with no feet, which the same crop shows.

## What to do

1. Find what makes the wing differ between two resting Dragons — orientation, mirroring, a pose weight
   that is non-zero on one and zero on the other, a spread term that is being applied twice, or a wing
   drawn for the near side on one and the far side on the other. Fix the cause, not the symptom.
2. Keep the folded wing over the back as the resting shape; a torso-covering diamond is not a folded
   wing.
3. If the difference is legitimate — a leap-in-progress unit next to a resting one — say which state each
   Dragon is in and why the wing is right for both. If it is not legitimate, prove the fix with a test
   over two units in one frame.

## Proof

- A test that renders two resting Dragons in one view (as the scene does) and asserts their painted wing
  extents are equal within a stated tolerance — the failure mode this fixes is a difference between two
  units, so the test has to hold two of them.
- A test that the resting wing's painted area sits over the back rather than across the torso: state the
  band and the fraction of wing ink allowed inside it.
- A capture of `--snap-state=bestiary` after a rebuild with the binary mtime confirmed newer, with a crop
  of both Dragons side by side, and your own reading.

## Rules

- Files you own: `src/visuals/dragon.rs`, `src/visuals/dragon_wing.rs` and their tests. Do not touch
  `tools/geom/**`, `assets/data/unit-geometry.json`, the cavalry files, `src/demo.rs` or `src/ui/**`.
- 200-line cap with tests counted.
- **Do not run a gate** — another lane is in the tree; report the diff and test names.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-dragon-wing-consistency.md`: what made the two wings differ, what you changed,
the two-Dragon test, and the crop.
