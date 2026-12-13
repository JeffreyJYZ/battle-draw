# 2026-12-13 — the Cavalry's rider body

## What the reference actually draws

`cavalryBean` (`c3e6031.pretty.js:22213`) paints, after the horse: a saddle cloth in the unit tint
(`sdBox(g-(-0.18,-1.76),(0.42,0.24))-0.08`, inked), a boot ellipse down the flank
(`sdEllipse(g-(0.02,-1.5),(0.15,0.11))` in `MANE*0.6`), then the rider as a full bean at scale 0.46
about `(-0.18,-2.2)`. The bean was already transcribed; the cloth and the boot were the dropped
pieces, and they are exactly the parts that seat the figure on the horse.

## Change

- `tools/geom/shapes.ts`: saddle cloth op (`B([-0.18,-1.76],[0.42,0.24],0.08)`, tag `saddle`) and
  boot op (`E([0.02,-1.5],[0.15,0.11])`, tag `rider.boot`, ink 0) ahead of the rider bean op.
- `tools/geom/accents.ts`: `MANE` palette row (`:20375`) and a `rider.boot` accent
  (`MANE` at mul 0.6, stage 3 so it paints over the cloth).
- `assets/data/unit-geometry.json`: regenerated with `bun tools/geom/gen.ts`.
- The pale coat and the lance are untouched.

Dropped for budget, stated rather than shrunk silently: the cloth's own 0.06 rim and its darker
inner band (`base*0.72`), and the boot's 0.05 rim. The cloth instead rides in the existing body
layer with the rider bean (same tint, same paint stage in the shader's order), so it costs no
extra layer, and the boot is a paint-only fill.

## Budget after

Cavalry: **14 layers, 23 ops** against `MAX_LAYERS` 15 and `MAX_OPS` 23 — at the op cap exactly
(was 13 layers, 22 ops). Ops added: boot fill +1; cloth +0 (one union loop in the body layer).

## Tests (added, not run — no gate per brief)

New module `src/visuals/tests/cavalry_rider.rs`, registered in `src/visuals/tests/layers.rs`:

- `saddle_cloth_and_boot_carry_the_rider`: tint at the torso sample `[0.15,-1.95]`, tint at the
  saddle corner `[-0.6,-1.85]` (outside bean and horse: only the cloth reaches it), tint over coat
  at `[-0.55,-1.6]`, and `MANE*0.6` at the boot `[0.02,-1.5]`.
- `coat_still_reads_lighter_than_the_rider`: coat at `[-0.9,-1.45]` still lighter than the rider
  tint by at least 0.08 luminance.
- `cavalry_rider_body_stays_in_budget`: ops and layers within `MAX_OPS` / `MAX_LAYERS`.

One existing sample moved: `cavalry_coat.rs` barrel point `[-0.55,-1.45]` → `[-0.9,-1.45]`, because
the reference's cloth covers the old point. `kit_untouched.rs` is unmodified; a JSON comparison
against HEAD shows only the Cavalry brush object changed and the walk table identical, so the 23
untouched brushes hash byte-identical by construction. Sample points were also checked directly
against the layer SDFs with a bun script (topmost layer at each point as asserted).

## Capture

Rebuilt first: `target/debug/battle-draw` mtime 19:49:11 SGT, newer than `shapes.ts` (19:48:08),
`accents.ts` (19:48:14) and the geometry (19:48:35). Snap:
`docs/research/captures/2026-12-13/cavalry-rider-body.png` (`--snap-state=bestiary`), crop
`cavalry-rider-body-crop.png` beside it.

Reading of the crop at unit scale: the yellow no longer stops at the horse's back line. The bean
and cloth merge into one yellow seat block that reaches down the pale flank, with the dark boot
mark at the lance grip — the figure reads as seated on the horse rather than hovering over it.
The block's squared bottom is the cloth showing through the union; the reference separates it
with the cloth rim and inner band that the op budget would not carry.

No gate run, per brief (another lane is in the tree). `bun fmt --check` flags both edited geom
files, as it did at HEAD before this change; left unformatted to avoid a whole-file reformat diff.
