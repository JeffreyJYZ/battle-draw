# 2026-12-14 — look at the result screen, which nobody has photographed since it changed

## Why

The result screen changed more than any other surface after its last look: the counts in the team rows push
to the panel edge, each row gained the unit's icon, the chart's value scale was pinned, the card's gaps were
trimmed to keep every tile inside, PARITY grew rows for all of it — and the two captures that exist
(`docs/research/captures/2026-12-13/result.png`, `result-hover.png`) predate the icon and edge changes.

Every look pass so far has found something. This is the screen a battle ends on, and it is the last major
surface with no current picture.

## What to look at

Capture and read at exactly 1280×720:

- `--snap-state=result` — the full card: banner, chart, both team panels, highlight tiles, NEW BATTLE / CLOSE
- `--snap-state=result-hover` — the same with the chart's pointer readout open

Judge:

1. **Do the unit icons read at the row's size?** They are derived from our SDFs at a 20×20 canvas in a 28×22
   slot — do the two rows' icons look like the brushes they name, at 1×, beside the text?
2. **Do the counts sit flush with the panel edge on both sides**, and do the two columns' numbers align into a
   readable pair of columns rather than a ragged edge?
3. **Does the winner panel read as the winner** — dot, badge, white ink — and the loser's as the loser,
   without reading the numbers?
4. **Does the chart's hover readout** sit on its sample, agree with the series, and stay inside the card?
5. **Do the highlight tiles' icons match their labels** — MVP's brush, Bloodiest Moment's, First Blood's?
6. **Anything clipped, overlapping or washed out** at 1× — the card's own bottom edge, the banner's shadow, the
   buttons under the card.

## Rules

- **Read-only.** Captures and one report. No source edits, no builds, no commits.
- Every capture is `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`,
  one at a time. **Never `target/release/battle-draw`**: it hangs instead of writing the file. Confirm the
  debug binary's mtime is newer than the tree's sources; if it is not, say so and stop rather than photograph
  an older build.
- Downscale to exactly 1280×720 before cropping, and judge at 1× — 3× is where every part this week looked
  convincing and invisible.
- Captures in `docs/research/captures/2026-12-14/`, crops under `crops/result-pass/`.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3.

## Report

`docs/reports/2026-12-14-result-pass.md`: one section per scene, what reads right, what reads wrong with crop
coordinates, and a ranked defect list ordered by what a player notices first. Say explicitly which findings are
*provable* from a still and which need a cursor, a press or a z-order to settle — the last pass produced three
findings that dissolved for exactly that reason.
