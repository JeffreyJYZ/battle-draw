# 2026-12-13 result chart: axis, marks, team rows

## Item 1 — y gridlines

Bundle evidence: `c3e6031.pretty.js:9977` `sy(v) = t + (1 - v / top) * (h - t - b)`; `:9970-9980` `Lt()` sizes `top = ceil(peak/dv)*dv`. Our `chart::Layout::y_at` (`src/ui/chart.rs:61-64`) and `layout` (`src/ui/chart.rs:118`) reproduce it exactly: linear in `v/top`.

What ours does: linear mapping. Test `the_value_to_pixel_mapping_is_linear` in `src/ui/chart_tests.rs` builds a series whose peak 28 rounds `top` to 30 and asserts the 0/10/20/30 gaps are equal (all 1/3 of the plot height). They are, so the screenshot's uneven gaps are not a mapping bug — they are the card's screen offset plus the 10-pt top padding, not the plot's own coordinates.

Changed: no. Divergence kept: none.

## Item 2 — per-sample marks

Bundle evidence: `1ba73cf.js` module 2201 renders only end markers, `circle r=4 fill=team stroke=#fff stroke-width=2` for both series (`:10012-10013` in the pretty render), plus hover dots. No per-sample markers anywhere in the chart render. The legend swatches (`.report-key i`, 3x14 rectangles) and the tip-row swatches are the only rectangles, and they are legend/tip elements, not vertex marks.

What ours does: `chart::draw` paints an end dot for both series (`src/ui/chart.rs:198-203`), matching the reference. There are no per-sample markers, which matches. The "hollow squares" in the crop are the legend/tip swatches or rendering artefacts, not a series marker.

Changed: no. Divergence kept: none. Note: ours uses a 16-segment filled circle with a 2-pt ring (`dot`, `src/ui/chart.rs:228-237`), matching the reference's circle r=4.

Endpoint readouts: `EndMark.x = sx(t_end)` (`src/ui/chart.rs:170`) is the last sample's x (t_end = last time), and the label sits at `x+9, label_y` (`src/ui/result_card.rs:340-353`). They ride on the sample, not the axis. Hover readout uses `sample_at` snapped to the nearest sample and prints both counts (`src/ui/chart.rs:79-91`, `src/ui/result_card.rs:208-235`), agreeing with its series.

## Item 3 — ragged team rows

Bundle evidence: `.report-unit{display:flex;gap:8px}` and `.report-unit-counts{margin-left:auto;white-space:nowrap}` with `b{min-width:2ch;text-align:right}` (`1ba73cf.js` module 2201 CSS). Counts are pushed to the panel's right edge, but their start x varies with the rendered width of the count string, and the reference has no fixed-width column or grid. So the ragged starts are reference behaviour.

What ours did: counts immediately followed the name with no push, so starts tracked name length rather than the panel edge.

Changed: `src/ui/result_teams.rs` unit_row now gives the name `.grow(1.0)`, pushing the counts to the panel's right edge to match `margin-left:auto`. The starts remain ragged per the reference (varying count-string width), which is kept and documented.

## Not mentioned in the brief

- The reference's team rows also carry a per-unit icon span (`innerHTML` of the brush icon) before the name; ours omits it. Not touched here — it is a separate visual-parity item and would need brush-icon plumbing. Recorded so it is not lost.