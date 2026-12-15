# 2026-12-15 — third sweep: every scene after the rim, naming and sound changes

## Why

Since the second sweep (`docs/reports/2026-12-15-scene-sweep-2.md`), several visible changes landed: the **ice rim**
(four-band smoothstep, row 57), the **water rim and drop** (banded smoothstep, row 56) and the result-screen
**`Skeleton <base>` naming** (text; no snap scene has a risen unit on a result card, say so if still true). The rims
touch terrain layers drawn in every scene with terrain; nothing since has photographed every state from one binary.

## What to capture and judge

Enumerate `SNAP_STATE_TABLE`; capture each at exactly 1280×720 from one debug binary newer than
`src/battle/terrain_ice_rim.rs`, `src/battle/terrain_water_rim.rs` and `src/ui/result_state.rs` (rebuild if stale).
Downscale every 2560×1440 capture. Save under `docs/research/captures/2026-12-15/sweep3/`.

On each frame compare with `sweep2/`:

1. **Anything new and wrong** — clipping, overlap, missing/empty content, a stray fragment not explained by field
   content behind the scrim.
2. **Ice and water rims in situ** — in `terrain-field`/`terrain-editor` and any scene with ice or water: does the rim
   read as a soft edge instead of a hard dark line, with no seams at corners (the banded stroke is inset by the inner
   bisector; a miter bug would show as spikes or gaps)?
3. **Nothing else moved** — states without terrain should be identical or explain a difference.
4. **Proof each scene applied** per state.

## Rules

- **Read-only.** Captures and one report; no source edits, no gate, no `cargo` beyond a rebuild if stale.
- Every finding says whether a still can show it.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-scene-sweep-3.md`: state table with verdicts and comparisons to `sweep2/`, findings ranked,
and anything stills cannot settle.
