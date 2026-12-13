# 2026-12-13 — the Necromancer's skull is a white egg

## Why

`docs/research/captures/2026-12-13/crops/kit-field/necromancer-left.png` shows the staff raised correctly
and topped with a **featureless white ovoid** — no eye sockets, no jaw, no hollows. It reads as a lollipop,
which is worse than the staff having been missing, because the transcribed part is now prominent and wrong.

The field pass's verdict on the other three: the Mage's staff and orb read best; the Grenadier's bomb reads
with a weak fuse; the Ninja's katana reads in a crop and is marginal on the field, with no visible guard or
hand.

## What to do

1. Give the skull the cues that make it a skull at unit scale — two sockets, a jaw or teeth line, a darker
   hollow — transcribed from the reference's `staff.skull` shape rather than invented. At this size two
   dark sockets are probably the whole read.
2. If the reference's skull is a smooth blob at this scale too, say so with the bundle evidence and record a
   divergence instead of decorating it.
3. Do not change the staff, its height or the Necromancer's body; the placement is right.

## Proof

- A test that the skull's painted ink contains at least two darker regions inside its upper half (the
  sockets), measured from the painted shape, and that they survive at unit scale rather than only in the
  chip.
- A capture of `--snap-state=kit-field` after a rebuild with the binary mtime confirmed newer, crop of the
  Necromancer cluster, and your own reading: is it a skull?
- Collateral: every brush this does not touch hashes byte-identical, and the untouched-set test may only be
  re-recorded for Necromancer, with the reason stated.

## Rules

- Files you own: `tools/geom/shapes.ts`, `tools/geom/accents.ts` if the skull's ink lives there, the
  regenerated `assets/data/unit-geometry.json` (never hand-edited), and a test module. Do not touch
  `src/ui/**`, `src/demo.rs`, `src/main.rs`, the terrain modules or the dragon files.
- The tree carries another lane's wall work; regenerate from the current `tools/geom` state and say which
  brushes differ against HEAD besides your own.
- 200-line cap with tests counted.
- **Do not run a gate** — another lane is in the tree; report the diff and test names.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-necromancer-skull.md`: what the reference draws, what you added, the socket test,
the collateral result, and the crop.
