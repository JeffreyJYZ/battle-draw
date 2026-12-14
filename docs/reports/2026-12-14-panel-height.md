# 2026-12-14 — counts panel maximum height

## Maximum chosen

Expressed in rows, via `MAX_ROWS` (7) and `panel_height(rows)` capping at `MAX_ROWS`. A row count is the unit the
fold counts in, and both type size and padding stay untouched, so a point cap would only split a row. The panel's
height is therefore `min(rows, MAX_ROWS) * 20 + 12`.

## Worst case

- Merged panel: all 8 brushes of the largest category (Army/Animals).
- Team panel: union of both teams, all 29 brushes with a count on at least one side.

Both keep the panel's top edge inside the viewport with a stated margin of `PANEL_INSET` (14 pt) at 1280x720; the
narrowest swept viewport (1024x640) is covered for the merged case. Every row rect sits inside the panel and the fold
(`count-more`) is present.

## Tests

- `the_expanded_panel_fits_with_margin_for_the_largest_category`
- `the_expanded_team_panel_fits_with_margin_for_the_union_of_both_teams`

## Fold behaviour

Unchanged: folded shows `MAX_ROWS`, expanded shows all rows, `+N more` / `Show less` toggles. No type or padding
changed.

## Capture

To be taken at 1x after rebuild with `tools/capture.sh`.