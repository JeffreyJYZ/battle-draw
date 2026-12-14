# Snake raised neck — bundle says it does not raise

## What the bundle does

`c3e6031.pretty.js`, the snake head block (shape 41/42): the head is drawn at the fixed anchor `SNAKE_HEAD_AT = vec2(-1.5, 0.0)` scaled by `SNAKE_HEAD_SCALE = 2.3`, with `hq = (q - SNAKE_HEAD_AT) / SNAKE_HEAD_SCALE`. There is no `pose.y` term on that position, no bend and no scale. The only `pose.y`-driven change is the jaw agape: `upA = SNAKE_GAPE_UP * pose.y` (0.4) and the skull opens at `SNAKE_HINGE` when `v_pose.y > 0.02`. So the strike's "raise" is the jaw opening, not a raised neck.

## What we did

No change to geometry. The port already models exactly the bundle's behaviour via the `agape` pose in `tools/geom/poses.ts` (jaw split at `SNAKE_HINGE`). Row 111 rewritten to state the mechanism. Baseline pinned in `src/visuals/tests/snake_neck.rs`.

## Painted extents (baseline)

- Rest: y-extent [-0.5571, 0.5592]
- Strike (agape): y-extent [-0.5085, 0.5666]

Lower edge rises 0.0486 from the opened jaw; upper edge unchanged within 0.0074. Rest pose is untouched (no leak).

## Budget

No new ops or layers: Snake stays at 4 ops / 2 layers. MAX_OPS 23 / MAX_LAYERS 15 unchanged.

## Test

`snake_strike_does_not_raise_the_neck` in `src/visuals/tests/snake_neck.rs`: asserts the jaw-driven vertical change stays within the pinned margins and pins the exact extents.

## Verdict

The "raised neck" is a shader jaw agape, not a geometric raise, so it cannot be transcribed as a pose layer and need not be. Row 111 stands as an accepted divergence with the mechanism named.