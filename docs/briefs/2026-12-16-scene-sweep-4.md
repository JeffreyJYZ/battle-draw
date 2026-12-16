# 2026-12-16 — fourth scene sweep after the AI, motion, core-stats, specials, visuals fixes

## Why

The third sweep (`docs/reports/2026-12-15-scene-sweep-3.md`) predates the large behavioural and visual
changes landed and queued since: AI sight/reaction/reach, motion mass/turn, mode-gated results, result-card
scroll/180 plot, core stats/projectiles/mortality, Grenadier/Zombie/Slime/band rules, wall FOOT_DARK ramp,
Giant eye Y hash, corpse meat fade/raised gate, tooltip arrow, cursor ring colours, UI input changes and
the `skeleton-boar` scene. Nothing has photographed the current debug build across every state.

## What to capture and judge

Enumerate `SNAP_STATE_TABLE`; rebuild `target/debug/battle-draw` if stale relative to any `src/` file;
capture each state at 2560×1440 from one debug binary newer than every source file with
`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>` (flag value
`--snap <path>`), downscale to exactly 1280×720 (2×), save under
`docs/research/captures/2026-12-16/sweep4/` (1x copies under `sweep4/1x/`). Compare against sweep3.

On each frame look for anything new and wrong: clipping, overlap, missing/empty content, stray debris,
wrong panels, text cutoff/wrap, colour ramps banding or seams. Specifically:

- `terrain-field` / any scene with walls: the new face `FOOT_DARK 0.82` ramp should read as a subtle
  vertical gradient from head to foot, no hard seam at the top edge or where the gradient meets chips/ends.
- `terrain-field` / `terrain-editor`: ice/water rims still soft, no miter spikes, no clip changes.
- Giant scenes (if any state shows a Giant's eyes): the eye pupil dart position may have changed; note
  whether any still can attribute the Y dart (do not claim a specific Y destination from a still).
- `result`/`result-hover`/`skeleton-boar`: result card still shows the 180 plot with card scrolling at
  1280×720, team panels/icons aligned, `Skeleton Boar` row visible and not clipped; card bottom clip is the
  expected viewport, actions fully visible.
- Editor states: cursor ring if visible (black 7% disc/black ring, erase red), counters pill order unchanged
  (stable first-appearance), no overlapping tooltip/hint changes; `skeleton-boar` scene.
- Every state: proof the scene applied (units, labels/data) and a clean byte-compare where the scene is
  expected unchanged. Report states whose capture changed and why if the change is a known fix vs new defect.

## Rules

- Read-only on tracked source: captures + one report only; no source edits, no gate, no commits/pushes.
  Writing captures under the gitignored `docs/research/captures/` and the report file is allowed. Use
  `RUNE_OPEN_INACTIVE=1`; never launch a GUI app without it; no `tools/capture.sh` (user opt-in).
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with
  `sleep`. Do not pipe test/build output through `tail`.

## Report

`docs/reports/2026-12-16-scene-sweep-4.md`: binary mtime vs latest source, state table with verdicts and
comparison to sweep3, findings ranked, what a still can and cannot settle.
