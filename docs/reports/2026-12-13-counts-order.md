# 2026-12-13 — counts panel stable order

## The change

`src/battle/hud.rs`: `counts()` no longer sorts by descending count. Rows now appear in
first-appearance order — the order each brush's units first occur in the snapshot's unit list,
which is spawn order, i.e. the order the strokes were drawn. Brush id is the tie-break, so the
order is total and deterministic. Nothing in `hud.rs` sorts by count any more.

Rank is taken from a brush's first unit in the list whether that unit is alive or not. Dead
units stay in the snapshot list, so a brush whose earliest unit dies keeps its row position
instead of dropping behind the next brush; ranking by first *alive* appearance would still let
two rows swap in that case (brushes drawn A, B, A, with the first A block wiped out).

## What the reference does

The reference does sort by count. Its `UnitCounts.update()` (`docs/research/assets/1ba73cf.js`)
rebuilds the order from the currently shown counts:

```js
l.sort(function(a, b) {
  return t.shown[b] - t.shown[a]
      || (previous order of a) - (previous order of b)
      || a - b;
});
```

So the reference panel also swaps rows when two counts cross, breaking ties by the previous
order, then brush id. This port deliberately diverges: a readout that moves under the eye is
worse than a sorted one, so the playable behaviour wins here. Recorded here per the brief, not
in `PARITY.md`.

## Tests

All in `src/battle/hud.rs` (`mod tests`). Not run by this lane (coordinator gates the combined
tree); the gate should run them by name:

- `counts_keep_first_appearance_order_when_the_counts_cross` — hand-built snapshot, brush 2
  drawn before brush 0: `[(2, 28), (0, 18)]`, then ten brush-2 units die and the counts read
  `[(2, 18), (0, 28)]`. Asserts the brush order is identical both times and each number stays
  with its own brush.
- `counts_rank_comes_from_first_appearance_even_when_that_unit_is_dead` — brush 2's first unit
  is dead and its living unit sits after brush 0's; the row order is still `[2, 0]`.
- `the_panel_rows_do_not_swap_when_the_counts_cross` — renders the actual panel from a live
  battle (`AppState` strokes, `start_battle`, snapshot rebuild) before and after killing enough
  of the leading brush to cross the counts. Asserts `count-2` stays above `count-0` in the
  rendered element order, and that the underlying counts start uncrossed and end crossed.

## Where the panel still changes shape

- A brush whose last unit dies loses its row, and every row below it shifts up one place.
  Unavoidable: there is no count left to show.
- A brush type that first appears mid-battle (spawned units, a second army in team mode)
  appends a new row at the bottom.
- Past seven brush types the panel folds the rest behind `+N more`; that number changes as
  types enter or leave, and expanding/collapsing is a user toggle.
- The editor panel is unchanged and still heaviest-first: it is fed by
  `drawing_unit_counts` in `src/editor/count.rs`, which this lane did not own. So while
  drawing, the editor preview can still reorder as stroke counts change. The editor test
  `editor_counts_match_spawned_counts_brush_by_brush` still passes by coincidence of its
  fixture (both brushes spawn the same count, so heaviest-first-with-id-tie-break equals
  first-appearance), but making the editor use the same first-appearance order is the obvious
  follow-up and would make that test pass for the right reason.
