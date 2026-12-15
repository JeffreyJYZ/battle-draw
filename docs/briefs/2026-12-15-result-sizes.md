# 2026-12-15 — the result overlay at three window sizes

## Why

The result screen was just recomposed: last field frame, full-viewport `rgba(20,18,24,.45)` scrim, then the card.
That was captured and tested at 1280×720 only. `PARITY` row 95 records its own size rule ("the plot is capped at 160
where the reference takes 180 at this width") and the earlier size pass (1024×640, 1440×900) was taken **before**
the overlay existed. A fixed absolute-positioned scrim and card are exactly the layout that passes at one size and
clips at another.

## What to capture and judge

From a debug binary newer than its sources (rebuild if older), one at a time,
`RUNE_OPEN_INACTIVE=1 … --snap <path> --settle --snap-state=result --size <W>x<H>` (output path as the value of
`--snap`; the app renders at 2× device pixels, so **downscale each capture to its logical `W×H`** before judging):

- `result` at **1024×640**
- `result` at **1440×900**
- `result-hover` at **1024×640** (the hover readout is the most crowded state of the chart)

Crops under `docs/research/captures/2026-12-14/result-sizes/` (or `2026-12-15/` if you prefer the new day; say
which).

## Questions

1. **Scrim** — does it cover the whole viewport at each size, edge to edge, with no unpainted strip or offset?
2. **Card** — does it fit fully inside the window at 1024×640 (including banner, card, NEW BATTLE and CLOSE
   buttons), with nothing clipped or pushed below the bottom edge? At 1440×900 is it centred?
3. **Chart** — is the plot legible at 1024×640, and does the hover readout stay inside the card at that size?
4. **Behind the card** — is the frozen battlefield visible through the scrim at all three sizes, and does anything
   behind it draw over the card or the scrim?

## Rules

- **Read-only.** Captures and one report; no source edits, no gate, no `cargo` beyond a rebuild if the binary is
  older than its sources.
- Every finding states whether a still can show it; clipping and layout are exactly what stills show.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-result-sizes.md`: one section per size and state, crop coordinates, the four answers, and a
ranked list of defects or a plainly stated negative result.
