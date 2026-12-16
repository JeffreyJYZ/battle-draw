# 2026-12-16 — rows 31–57: battle chrome, unit visuals, effects and terrain shading against the bundle

## Why

Rows 66–78 and 58–63 audits found mismatches, stale citations and overclaims hidden in short "match"
sentences. Rows 31–57 are the battle visual and presentation claims not yet read line by line this session:
midline/team labels/paused pill, silhouettes, eyes, risen extras, legs, sway, chomp, eye dart, ear/gut,
draw scale, body colour, wounded size, corpse, ghost, colours, puffs, spawn dust, hit flash, shake/frost,
terrain solids/friction, tree perch, canopy cutaway, wall shading and the two terrain shading rows.

## Scope: PARITY rows 31 through 57

Read each row in `PARITY.md`, its cited bundle range (`c3:22213` etc.), screens (`docs/research/screens/` if
the claim is visual) and our cited files, compare every claim:

- 31 Midline, team labels, paused pill
- 32 29 distinct SDF silhouettes
- 33 Pose silhouettes
- 34 Beast and undead eyes
- 35 Risen body extras (accepted divergence — confirm the recorded claim)
- 36 Walking legs
- 37 Sway spring
- 38 Giant chomp
- 39 Giant eye dart
- 40 Ear flop and gut jiggle
- 41 Draw scale from radius
- 42 Body colour per unit
- 43 Wounded units keep size
- 44 Falling corpse 0-1.1 s
- 45 Death ghost sprite
- 46 Corpse and ghost colour
- 47 Puff sub-quad geometry
- 48 Puff primitive (Smoke sprite)
- 49 No spawn dust
- 50 Hit flash
- 51 No shake/frost/impact marks
- 52 Terrain solids and friction gate
- 53 Tree sniper perch
- 54 Perch canopy cutaway
- 55 Wall shading
- 56 Water shading and ripples (differs, accepted by rule — confirm the claim)
- 57 Ice shading (differs, accepted by rule — confirm the claim)

For each row quote the bundle/ours evidence with lines, then judge **match**, **documented divergence**
(confirm the record is accurate), **unrecorded mismatch** (both values, reachable branch, behavioural size),
or **stale citation / overclaim**. Do not edit code.

## Rules

- Read-only. One report; no source edits, no captures, no `cargo`, no build, no commits/pushes.
- Do not edit `PARITY.md`; put proposed replacement text and any failing assertions in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with
  `sleep`.

## Report

`docs/reports/2026-12-16-visuals-chrome-audit.md`: per row bundle/ours lines, comparison, reachability and
behavioural size, verdict and proposed text.
