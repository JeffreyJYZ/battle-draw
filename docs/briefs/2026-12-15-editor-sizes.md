# 2026-12-15 — the deliberate UI rows at two more window sizes

## Why

Rows 109 (editor Start pill), 112 (barrel hazard diamond in the chip) and 91 (titlebar keeps the window controls)
are deliberate additions or desktop adaptations that have only been judged at 1280×720. The earlier size pass
(1024×640, 1440×900) covered the battle and result screens, not the editor chrome: a Start pill pinned near the palette
and a busy chip row are exactly what a narrower window can pinch, and the window-control strip is fixed-size chrome
in a window that can be small.

## What to capture and judge

From a debug binary newer than its sources (rebuild if stale), one at a time,
`RUNE_OPEN_INACTIVE=1 … --snap <path> --settle --snap-state=<name> --size <W>x<H>` (path as the value of `--snap`),
downscale each 2× capture to its logical size before judging:

- `paused-editor` (or the closest editor state with the Start pill and palette) at **1024×640** and **1440×900**
- `palette-army` at **1024×640** (the densest chip row: eight chips, two tabs arrows, the Start pill)
- `terrain-editor` at **1024×640** (the barrel chip and its hazard mark)

## Questions

1. **Start pill** — does it sit clear of the palette and the tabs at both sizes, or does it overlap/crowd the chip row
   at 1024? Is it still reachable and legible?
2. **Palette** — do eight chips plus tab arrows and the pill fit 1024 without clipping or a chip sliding under
   another control? At 1440 is the row still centred and sane?
3. **Barrel chip** — is the hazard diamond legible inside the chip at 1024, or does it read as noise?
4. **Titlebar** — are the window controls and the title row intact at both sizes, nothing clipped or overlapping the
   palette?

## Rules

- **Read-only.** Captures and one report; no source edits, no gate, no `cargo` beyond a rebuild if the binary is stale.
- Every finding says whether a still can show it; overlap and clipping are still-provable.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-editor-sizes.md`: one section per state and size, crop coordinates, the four answers, and a
ranked list of defects or a plainly stated negative result.
