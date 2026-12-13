# 2026-12-13 — a bullet should not look like a stray pixel

## Why

`docs/reports/2026-12-13-team-paused-scene.md` and the look pass both flag it: projectiles are drawn
as a flat 4×4 square (`src/battle/field.rs:70`), one orange, one purple. On a 1280×720 field that is
four pixels of colour with no direction and no size meaning, so a volley of rifle fire reads as
dirt on the glass rather than as shots crossing the field.

The struct has everything needed to draw them properly: `pos`, `vel`, `blast`, `damage`.

## What to do

Draw each projectile as something that reads as a shot:

- a **short streak along its velocity** with a rounded tip, length and width by kind — a rifle round
  is a thin dash, a grenade or plasma bolt is a larger rounded lump, a mine or thrown object is its
  own size from `blast`/`damage`;
- keep the existing team/kind colour scheme unless it is what makes them read as noise, and if you
  change it, say why in the report;
- no projectile may be a square. If a still frame cannot show direction for a zero-velocity
  projectile, fall back to a circle.

Use the reference for the actual shapes if the bundle draws them (`c3e6031.pretty.js`, the projectile
pass) and say which you followed.

## Proof

- A test that paints one projectile moving right and one moving down and asserts the painted extent
  is longer **along** the velocity than across it, for both directions — measured from the painted
  shape, not from the intended rectangle.
- A test that a grenade-class projectile is visibly larger than a rifle round.
- A capture of a live volley: `--snap-state=running-battle`, plus a crop of the same region the look
  pass used, and your own reading of it at 1280×720.

## Rules

- Files you own: `src/battle/field.rs` and a test module. Nothing else — `src/battle/chrome.rs`,
  `src/ui/**`, the terrain modules and `src/demo.rs` belong to other lanes.
- No gate: the coordinator gates the combined tree once. Report the diff and test names.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never a plain GUI launch. No
  commits, no pushes.

## Report

`docs/reports/2026-12-13-projectiles.md`: the shapes per kind, the tests, the capture and crop paths,
and what you could not judge from a still.
