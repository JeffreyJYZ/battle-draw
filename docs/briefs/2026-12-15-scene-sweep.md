# 2026-12-15 — every scene once, after the batch of visual changes

## Why

Six visual/behaviour changes landed in close succession and each was photographed only in its own scene, if at all:
the contact shadow (centre 0.144 → 0.300, spread 0.97 → 0.54), the raise keeping animal bodies (with the milky
undead eye and ribs), the result overlay (last field frame + `rgba(20,18,24,.45)` scrim + card), the editor terrain
preview cap (mines 9.45, barrels 9.0), the katana blade 0.12 → 0.10, and the slime coil-only gait. No single capture
proves they compose, and the slime change had **no capture at all** because no scene fields a Slime.

So this pass photographs **every `--snap-state`** from one debug binary newer than all of the above, at exactly
1280×720, and looks at each frame for anything wrong that is new.

## What to capture

Enumerate the names from the single table (`src/demo.rs` `SNAP_STATE_TABLE`) — the refusal message lists them too.
For each, `RUNE_OPEN_INACTIVE=1 … --snap <path> --settle --snap-state=<name>`, one at a time; output path as the
value of `--snap`. Rebuild the debug binary only if it is older than `src/visuals/frame.rs`, `src/app_view.rs` or
`src/sim/necromancer_raise.rs`. Downscale every 2560×1440 capture to exactly 1280×720. Save under
`docs/research/captures/2026-12-15/sweep/` (or the day folder the captures land under; say which).

## What to judge on each frame

1. **Anything new and wrong** — a clipped control, an overlap, an empty field where units belong, a missing panel, a
   stray dark fragment not explainable as field content behind the scrim. Compare against the same state's earlier
   capture under `docs/research/captures/2026-12-14/` where one exists and say what moved.
2. **The six changes in situ**: shadows under units dark and proportional (not bars, not absent); raised bodies
   keeping their own silhouettes with milky eyes; the result card over a scrimmed field; the editor tool ring the
   size a stamp lands; ninjas with a readable blade; slimes (if any scene shows one).
3. **Any state that failed to render its scene** — the known failure mode is a scene silently not applying, so for
   each capture state what proves the scene applied (units, PAUSED badge, card, palette tab).

## Rules

- **Read-only.** Captures and one report; no source edits, no gate, no `cargo` beyond a rebuild if the binary is
  stale.
- Every finding says whether a still can show it; if a thing needs motion (a swing, a stride), say so.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-scene-sweep.md`: a table of state, capture, proof the scene applied, verdict; then any
findings ranked, and a plainly stated list of any state you could not photograph.
