# 2026-12-14 — the stats block's number now matches the frame, checked live

## Why

The stats block's `draw` line once reported a figure from a pre-rendered frame: a capture printed `57011` while
its own run said `76075` instances. The fix moved the read to the frame the snapshot draws, with a test that
builds two differing frames — but no capture of the fixed block existed, and the block had not been looked at
since the counts panel, the strip and the result chrome all changed around it.

## What was checked

`target/debug/battle-draw` rebuilt at **16:09:32**, then:

```
RUNE_OPEN_INACTIVE=1 … --snap docs/research/captures/2026-12-14/stats-block.png --settle --snap-state=stats
rune: … 80471 instances
```

The block itself prints:

```
60 fps  tick 0.00 ms
units 46  (soldiers 28  snipers 18)
bullets 0  draw 80471
shots 0  hits 0  charges landed 0
infected 0  turned 0  set alight 0
```

**`draw 80471` against the run's `80471 instances`** — the number the player sees is the number the frame drew,
which is exactly what the earlier defect broke.

## Reading at 1×

- The block sits top-left, clear of the strip at top-right and of the counts panel at bottom-left; nothing
  overlaps and the mono type is legible.
- The unit line agrees with the counts panel: `units 46 (soldiers 28 snipers 18)` against `28 Soldier` /
  `18 Sniper` in the corner.
- `bullets 0`, `shots 0` etc. are correct for a paused scene with no projectile in flight.

No defect found. The debug surface is the last player-reachable screen without a current picture, and it now has
one whose number can be checked against the run that produced it.
