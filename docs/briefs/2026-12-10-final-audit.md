# Brief: final audit at the merged tip

## Why

`PARITY.md` was rewritten once at `fe25f4d` and has been overtaken: the editor now draws layered units along strokes, carries the counts pill and the pause pill, and the palette gains a hover tooltip and the ring a fill. The document must describe the code that exists, and the previous audit PR was closed for being based on an older tree rather than resolved.

## Goal

Read-only rewrite of `PARITY.md` at the current `origin/main` tip. Start by recording the SHA and how it was verified (`git fetch origin main`, `git rev-parse origin/main`).

- Re-score every row against current code, carrying a citation forward only where the code is byte-identical to the last audit.
- Add or update rows for what changed since `fe25f4d`:
  - the editor canvas stamps the units the spawner would make, with the sprite count per stroke equal to the spawned count and a cached geometry path that keeps a 4000-stroke frame inside budget;
  - the editor counts pill, hidden when empty, one row per brush, matching what the battle spawns;
  - the paused pill on the editor at the reference's `top:52px`;
  - the chip hover tooltip, name plus the digit for slots 1..9, with the reference's `tool-tip` styling and arrow;
  - the brush ring's fill, 7% of the brush colour while drawing and 6% eraser red while erasing, at 0.8 opacity.
- Bucket every non-match as accepted divergence, accepted by the feature-complete rule, or open; keep the vocabulary and table shape.
- State the counts at the top, and print the open list explicitly even when it is empty.

## Evidence standard

A row is `match` only when the code does what the bundle does, with a `file:line` on both sides. A test existing is not evidence; the assertion is. Where a behaviour was proven by a capture or a bench, cite the code that produced the number.

## Files

`PARITY.md` only.

## Rules

`rg` never `grep`/`find`. No build, no run, no GUI. Report the counts, the open list, and every changed row with the line that drove it.