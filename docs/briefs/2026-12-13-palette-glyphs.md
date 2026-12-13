# 2026-12-13 — look at every brush glyph, not just Army

## Why

The look pass so far has only seen the Army tab. The reference has four categories with 29 brushes
(8 army, 8 animals, 6 mythical, 7 terrain), and our chips are drawn from generated silhouettes, so
the other three tabs have never been compared against `docs/research/screens/02-animals.png`,
`03-mythical.png` and `04-terrain.png`. A blob or a missing glyph on a brush nobody checked is
invisible to every test and to anyone who has not opened that tab.

## What to do

1. Check which snap scenes exist per palette tab (`src/demo.rs`, `SnapState`). If a tab has no
   scene, add one in the same style as `team-paused` — seeded, non-activating, named for the tab —
   so each category can be captured. Say which you added.
2. Capture all four tabs at 1280×720 and read each chip against the reference screenshot for that
   category: the silhouette should read as the same animal/thing, the tint should sit in the same
   value band, and no chip should be empty, doubled or clipped.
3. Where a brush has no reference counterpart (ours has brushes the site does not, or vice versa),
   judge it on whether a player can tell what it is from the chip.
4. Report every mismatch with the crop, the brush name, and what is wrong — empty silhouette,
   silhouette of the wrong creature, wrong tint, clipped inside its chip.

## Rules

- You may add snap scenes in `src/demo.rs` (and their registration in `src/main.rs`) and write your
  report. **No drawing changes** — this lane looks, it does not redraw glyphs.
- Rebuild before capturing and confirm the binary's mtime is newer than your changed files; a
  capture proves only the binary that was built.
- Every capture is `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle
  --snap-state=<name>`, one at a time, never a plain launch.
- Files you own: `src/demo.rs`, `src/main.rs`, a demo test module if you add scenes. Do not touch
  `src/battle/terrain_layer*.rs` (another lane is splitting it), `src/ui/**` or `src/audio/**`.
- One gate if you add scenes, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash
  scripts/gate.sh > /tmp/bd-glyphs-gate.log 2>&1`; report `GATE_EXIT` and every `test result:` line.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-palette-glyphs.md`: the scenes used or added, one section per category with
its capture path, the chips that read right, the ones that do not and why, and a ranked list of
defects for the next lanes.
