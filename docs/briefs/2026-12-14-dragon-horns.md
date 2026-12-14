# 2026-12-14 — does the reference's field Dragon have horns?

## Why

`PARITY.md` row 110 records the Dragon's horns as an accepted divergence: "the horns exist only in the site's
hand-drawn chip icon, which this repo may not ship, so the rest silhouette has none". That is the last of the four
divergences with a claim that can still be checked against the source, and the bundle's own dragon comment says
something that may contradict it:

```
// The head: a long horned skull, its jaw hinged under it, gaping.
```

If the shader's head *is* a horned skull — the horns part of the head's own shape rather than a separate layer —
then our plainer head is a geometry divergence in the field, not an icon-only one. If the word "horned" describes
nothing more than a tapered skull with no distinct horn geometry, the row stands as written.

## What to establish

Read the `dragonBean` head block (`c3e6031.pretty.js:22213`, the dragon shape function and its constants
`DRAGON_HEAD`, `DRAGON_HINGE`, and the ops around the "horned skull" comment) and answer with lines:

1. **Is there horn geometry** — one or more tapered ops whose points stick out of the skull, or only the skull's own
   taper, which reads as a horned profile when seen small?
2. **What does the chip's icon add** that the field does not have, if anything?
3. **What does our head draw** by comparison (`tools/geom/shapes.ts`, the Dragon's head ops) — and how much of the
   difference is the head shape versus a missing part?

## What to do

- If the bundle has distinct horn ops missing from ours, transcribe them with their constants, and check the
  Dragon's layer and op budgets before and after.
- If the "horns" are only the skull's own taper, **make no geometry change**: rewrite row 110 to say that the field
  head is a horned-profile skull in both, and that the chip's separate horn art is the only difference — citing
  both lines.
- Either way, the row must end with a line a reader can check, the way rows 111, 118 and 119 now do.

## Proof

- The bundle lines, our ops, and a painted-extent comparison of the head between the two if anything changes.
- If geometry changes: a test that the head's painted extent grows in the horn direction, the rest pose's other
  extents unchanged, and the Dragon's budgets unchanged; collateral pins re-recorded with the reason.
- A 1× capture of the bestiary Dragon after a rebuild if the silhouette changes, plus your own verdict on whether
  it now reads as a dragon rather than a lizard.

## Rules

- Files you own: `tools/geom/shapes.ts`, the regenerated `assets/data/unit-geometry.json`, `PARITY.md` row 110, the
  pin files that must be re-recorded, and a test module. Do **not** touch `src/visuals/dragon*` — its wing gates
  are settled — or `src/ui/**`.
- 200-line cap with tests counted. `cargo fmt` then `cargo fmt --check` before finishing.
- One gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-horns-gate.log`. Report `GATE_EXIT` and every
  `test result:` line.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. Pass captures as `--snap <path>`. No commits, no pushes.

## Report

`docs/reports/2026-12-14-dragon-horns.md`: what the bundle's head is, what ours is, whether anything was
transcribed, the budget and extent numbers, and the rewritten row text.
