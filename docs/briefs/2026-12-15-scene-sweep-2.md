# 2026-12-15 — second sweep: every scene after the Giant, Dragon and water changes

## Why

The first full sweep (27 states, one binary) was clean, but three visible changes landed after it: the Giant's club
wind-up/smash (`giant-swing-overhead`/`-smash`/`-rest`), the Dragon's tail curl, head chain and jaw cut
(`dragon-kick`/`dragon-bite`), and the water shore becoming static with the rim composited after ripples. The new
scenes have only been judged on their own crops; nothing since shows them beside every other state from one binary,
and the jaw cut in particular changes a silhouette shared with other Dragon renders.

## What to capture and judge

Enumerate `SNAP_STATE_TABLE`; capture each at exactly 1280×720 from one debug binary newer than the three changes
(`src/visuals/giant_club.rs`, `src/visuals/dragon_jaw.rs`, `src/battle/terrain_water.rs`), rebuild if stale.
Downscale every 2560×1440 capture. Save under `docs/research/captures/2026-12-15/sweep2/`.

On each frame:

1. **Anything new and wrong** — clipping, overlap, a field that should have units, a missing panel, a stray dark
   fragment not explainable as field content behind the scrim. Compare with `sweep/` from this day where a state
   repeats.
2. **The three changes in situ** — Giant's club raised on `giant-swing-overhead` and down on `-smash` (rest state
   unchanged); Dragon's tail curled on `dragon-kick`, head turned with the jaw hole showing field on `dragon-bite`,
   and the same jaw cut not breaking any other Dragon state (bestiary); water static (a still cannot show the drift
   ending — say so) with ripple-order not visible in a scene without a ripple.
3. **Proof the scene applied** per state (units, PAUSED badge, card, palette tab).

## Rules

- **Read-only.** Captures and one report; no source edits, no gate, no `cargo` beyond a rebuild if stale.
- Every finding says whether a still can show it.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-scene-sweep-2.md`: state table with verdicts and comparisons to `sweep/`, findings ranked, and
anything the stills cannot settle.
