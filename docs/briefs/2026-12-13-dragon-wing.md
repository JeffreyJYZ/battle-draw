# 2026-12-13 — the Dragon has wings it never draws

## Why

`docs/reports/2026-12-13-silhouette-audit.md`: the Dragon's wing art already exists in this port —
`src/visuals/dragon_wing.rs:75-133` — but the draw path skips it at `src/visuals/dragon.rs:108,125`, so
the wing is never painted at rest. On the field and in the chip the Dragon reads as a lizard with a
tail, not as a dragon, and the cause is a gate rather than missing geometry.

The audit also found the spine set is 1 of the reference's 17; that is a transcription job and not this
lane.

## What to do

1. Draw the folded wing at rest for the Dragon: relax the skip at `dragon.rs:108,125` in a way that
   keeps whatever the gate was protecting (read what it guards first — a wing drawn in a pose it does
   not belong in would be worse than a missing one), and paint `dragon_wing` in the resting silhouette
   and in the field draw path so the chip and the field agree.
2. Do not add the remaining 16 spines; if relaxing the gate also exposes a spine layer that looks wrong
   alone, say so and keep the wing folded-only.
3. If the wing only makes sense while the Dragon is airborne or flapping, say so with the bundle
   behaviour that shows it, and draw the folded wing only in the states where the reference does.

## Proof

- A test that the Dragon's painted silhouette at rest contains ink outside the body-and-tail extent —
  the wing must widen the silhouette, measured from the painted shape at unit scale, not from the
  presence of a layer name.
- A test that the wing does not change any other brush: one brush per category, painted extents
  identical to before.
- A capture: `--snap-state=running-battle` with a Dragon drawn (after a rebuild with the binary mtime
  confirmed newer than your files), plus the Mythical tab chip, and your own reading of both.
- **Do not run a gate** — another lane is mid-work in the same tree. Report the diff and test names; the
  coordinator gates the combined tree once.

## Rules

- Files you own: `src/visuals/dragon.rs`, `src/visuals/dragon_wing.rs` and their tests. Do **not** touch
  `tools/geom/**`, `assets/data/unit-geometry.json`, `src/ui/**`, `src/demo.rs` or `src/main.rs` — other
  lanes own those.
- 200-line cap with tests counted.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-dragon-wing.md`: what the gate was guarding, what you relaxed, the wing's
painted extent before and after, the tests, and the captures.
