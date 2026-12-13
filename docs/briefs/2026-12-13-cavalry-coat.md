# 2026-12-13 — the Cavalry's rider and horse are the same colour

## Why

`docs/research/captures/2026-12-13/bestiary.png` is the first field capture with a Cavalry in it, and it
shows the defect the chip could not: **rider and mount are both yellow**, so at unit scale the pair
reads as one blob with a helmet floating on it. The lane that drew the rider said so plainly — "torso
same yellow as horse, merges; helmet and lance carry read".

The reference separates them: `ref-01-landing-army.png` shows a yellow rider on a **pale, near-white
horse**, which is what makes the silhouette read as a mounted figure at all.

Kit accents already exist for exactly this (`tools/geom/accents.ts` names the horse's coat among the
accented parts), so this is a colour relationship, not new geometry.

## What to do

Give the Cavalry's horse a coat that separates from the rider, taking the reference's own pairing:

- keep the rider in the brush's colour (yellow);
- paint the horse's coat distinctly lighter or desaturated enough that the rider's torso reads against
  it at unit scale, matching the reference chip's pairing;
- do not change any other brush's colours, and do not change the rider's own geometry or the lance.

If the accent mechanism cannot express "one part lighter than the body" for this brush, say so with the
code that blocks it rather than introducing a special case in the draw path.

## Proof

- A test that the Cavalry's painted parts contain at least two distinct colour families where one is the
  brush's own colour and the other is lighter by a stated margin — measured from the painted shape, one
  sample in the rider's torso and one on the horse's barrel.
- A test that a neighbouring brush (Soldier) keeps its exact painted colour, so the change is scoped.
- A capture: `--snap-state=bestiary` after a rebuild with the binary mtime confirmed newer, crop the
  Cavalry cluster, and report whether the pair now reads as a mounted figure at unit scale.

## Rules

- Files you own: `tools/geom/accents.ts` and the data it generates (`assets/data/unit-geometry.json`,
  regenerated never hand-edited), plus a test module. Do not touch `src/ui/**`, `src/visuals/dragon*`,
  `src/demo.rs` or `src/main.rs`.
- The collateral rule applies: every brush you do not touch must hash byte-identical, and the existing
  untouched-set test must still pass unchanged.
- 200-line cap with tests counted.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-cavalry-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line. Never pipe a test or
  gate run, never sleep-wait.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-cavalry-coat.md`: the pairing chosen and where it came from, the two-colour test,
the collateral result, and the crop.
