# 2026-12-13 — the Cavalry's rider has a head and no body

## Why

`docs/research/captures/2026-12-13/crops/field-pass/bestiary-cavalry-left.png` shows the pair as a
pale horse carrying a **yellow helmet and a floating head**, with the lance crossing the face. There is
no torso, no arms and no legs: the transcription of the rider brought the head and the shape-19 headgear
and stopped there, so the figure reads as a hat hovering over a sheep.

The coat fix landed earlier made the horse pale and the contrast real — which is exactly why the missing
body is now visible. The rider's torso also cannot simply inherit the brush's tint at the same value as
the horse's coat, or the two will merge again.

## What to do

Transcribe the rider's body:

- a torso sitting on the horse's back, in the brush's own tint (yellow), with a leg or arm that breaks
  the silhouette enough to read as a mounted figure at unit scale;
- if the reference's cavalry body is a full small figure, transcribe it at the reference's scale
  (0.46) about its anchor rather than inventing a capsule;
- keep the pale coat and the existing lance; do not change any other brush.

Budget awareness: the accent table could not carry the coat earlier without exceeding `MAX_OPS` 23 and
`MAX_LAYERS` 15, so check the layer and op budget after adding the body and report it. If the reference's
body does not fit, say what had to be dropped rather than silently shrinking it.

## Proof

- A test that the Cavalry's painted parts contain the brush's tint above the horse's coat line by a
  stated set of pixels — a mounted figure, not a floating head: ink in the tint exists between the
  horse's back and the head's base.
- A test that the horse's coat and the rider's torso remain distinguishable (the luminance gap the last
  change established must still hold).
- Collateral: every brush not touched hashes byte-identical, and the untouched-set test passes unmodified.
- A capture of `--snap-state=bestiary` after a rebuild with the binary mtime confirmed newer, and your
  own reading of the pair at unit scale.

## Rules

- Files you own: `tools/geom/shapes.ts`, `tools/geom/accents.ts`, the regenerated
  `assets/data/unit-geometry.json` (never hand-edited), and a test module. Do not touch `src/ui/**`,
  `src/demo.rs`, `src/main.rs` or the dragon files.
- 200-line cap with tests counted.
- **Do not run a gate** — another lane is in the tree; report the diff and test names.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-cavalry-rider-body.md`: the ops added, the layer/op budget after, the tests, the
collateral result, and the crop.
