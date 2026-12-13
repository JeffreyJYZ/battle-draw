# 2026-12-13 — do our silhouettes include the kit, and what can a chip honestly be?

## Why

`docs/reports/2026-12-13-palette-glyphs.md` items 2, 3 and 5 say Cavalry shows no horse or rider,
Dragon no horns or wings, Snake/Alligator/Zombie lost their posture, and six brushes lost the prop
that identifies them (Grenadier's bomb, Ninja's swords, Mage's staff, Giant's club, Necromancer's skull
staff, Barrel's hazard diamond).

Before anyone redraws anything, one mechanical fact decides most of it: **the reference's palette
chips are not silhouettes of its 3D units — they are a separate hand-drawn icon sheet**
(`/battle-draw/icons/count@*.webp`, sliced by `Et.h(brush, Et.a)`), which this repo may not ship
because it holds no original assets. Our chips are derived from the transcribed SDF geometry instead,
so a chip can only ever be as legible as the unit's own silhouette at 30 px.

That difference decides which of those three items is a defect and which is a limitation to record.

## What to investigate (read-only)

1. **Does the chip's silhouette include the kit?** `src/visuals/geo_shapes.rs` carries `kit: Vec<String>`
   per brush and `src/visuals/desc.rs` exposes loops. Trace `visuals::silhouette` → the chip painter
   and say whether the kit parts (sword, staff, club, skull staff, bomb, hazard diamond) are in the
   loops the chip draws, or dropped on the way. If the data holds them and the silhouette drops them,
   that is the defect and it is mechanical.
2. **Is a missing posture a transcription gap or the unit's real shape?** For Snake (raised neck),
   Alligator (crocodile profile) and Zombie (forward arms), compare the SDF ops in
   `tools/geom/shapes.ts` against the shapes as they appear in our own field rendering and in the
   reference's battle screenshots. Say for each whether the geometry has the feature and the silhouette
   loses it, or the geometry never had it.
3. **Cavalry and Dragon**: does the SDF define the horse, rider, lance, horns and wings, and does our
   silhouette show them? If the silhouette matches the unit the field draws, then the chip is as good
   as derived art gets and the item becomes a recorded divergence rather than a fix.

## Deliverable

`docs/reports/2026-12-13-silhouette-audit.md`: for each of the eight brushes in those items, one line —
defect (data has it, silhouette loses it), transcription gap (geometry never had it), or accepted
divergence (silhouette matches the unit; the reference's chip is separate art we cannot ship) — with
the file and line you read to decide. End with what a follow-up lane should actually change, in order,
and what should be written down as a divergence instead.

## Rules

- **Read-only.** No edits, no commits, no builds, no GUI.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3.
