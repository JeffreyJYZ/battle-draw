# 2026-12-13 — re-record the untouched-silhouette hashes the feet change moved

## Why

`src/visuals/tests/kit_untouched.rs` pins a painted-loop hash per brush, recorded when the kit
transcription landed, as a guard against regenerating geometry and quietly changing a brush nobody meant
to touch. It is currently red, and for a legitimate reason: two later changes altered silhouettes it
pins —

- the prone Sniper's boots (one `min()`-tagged feet op split into `foot.0`/`foot.1`),
- the standing feet fix, which added a leg taper into the `foot.0`/`foot.1` layer of ten bean brushes
  (Soldier, Flamethrower, Sniper, Roman and its pose layers, Grenadier, Archer, Ninja, Zombie and its
  jaw poses, Mage, Necromancer).

Its own failure message proves it works: `Soldier painted loops changed under regeneration: 0x93fae975`
against a recorded `0x44729c0a`.

## What to do

1. Re-record the hashes that changed **because of those two changes**, and only those. For every entry
   you change, say in the commit-worthy report which change moved it — a hash updated without a reason
   is how this guard stops guarding.
2. Keep the assertion that the set cannot silently shrink, and keep one entry per category that
   genuinely did not move as a control — if a brush that should be untouched changed, do **not**
   re-record it: report it as a regression instead.
3. Update the test's doc comment to say what the table now pins: brushes whose silhouette is unchanged
   by the kit transcription and the feet work together, so a later regeneration that moves one of them
   fails here.

## Proof

- The test passes, and a deliberately wrong value fails it (change one hash locally, see it fail, put it
  back — say so in the report; do not commit the wrong value).
- Collateral: `git diff` of `assets/data/unit-geometry.json` against HEAD shows only the brushes listed
  in this brief plus the kit and cavalry work already in the tree; nothing else moved.
- **Do not run a gate** — the tree carries several lanes' uncommitted work; report the diff and the test
  names.

## Rules

- Files you own: `src/visuals/tests/kit_untouched.rs` and your report. Do not touch geometry, other
  tests, or any source file.
- 200-line cap with tests counted.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through
  `tail`. No commits, no pushes.

## Report

`docs/reports/2026-12-13-untouched-hashes.md`: which hashes moved and which change moved each, which
entries stayed as controls, the failing-value check, and the geometry diff summary.
