# 2026-12-13 — team counts split by team

Brief: `docs/briefs/2026-12-13-team-counts.md`, from item 6 of
`docs/reports/2026-12-13-battle-screens-look.md`.

## What changed

`src/battle/hud.rs`:

- `team_counts(snap)` returns `(brush, red, blue)` per brush in the same
  first-appearance order `counts` establishes (rank from each brush's first
  unit in the snapshot list, dead or alive; brush id breaks ties). A brush
  whose units are all dead drops out, exactly as in `counts`. The split sums
  back to `counts` for the same snapshot (pinned by test).
- `counts_panel_teams(rows, viewport)` draws the two teams side by side in
  the one bottom-left panel: red column first, then blue (the order the
  `team-red`/`team-blue` labels appear), each headed by the same coloured dot
  (`t::TEAM_RED`/`t::TEAM_BLUE`, the colours the labels use) and the words
  "Red team"/"Blue team". Every brush in the union of both teams lists under
  both columns with that team's own count beside its sprite, zero included,
  so a wiped-out side stays present and the panel does not change height.
  Rows beyond `MAX_ROWS` fold into the same `+N more`/`Show less` control the
  merged panel uses (extracted as `more_button`, output unchanged).
- `counts_panel_snapshot(snap, teams, viewport)` dispatches: team rounds get
  the split panel, normal rounds delegate to `counts_panel_with` untouched.
- `counts_panel_with` is byte-identical in output: same keys, same order,
  same rect, no team chrome (pinned by test against its pre-change rect).

`src/battle/view.rs` (wiring only, three lines of logic): `render_snapshot`
already receives `teams`; it now asks `hud::team_counts` in a team round and
draws `counts_panel_teams`, and keeps the old merged path otherwise. The
editor's panel (`src/editor/chrome.rs`, drawing counts, not a round) and the
unit-less-round rule are untouched. This file was not in the brief's owned
list; the split cannot reach the screen without it, since `view.rs` was the
sole caller passing merged counts into the panel. No other lane was in it.

## Layout cost at 1280x720 (measured, two brushes)

| panel | rect [x, y, w, h] |
|---|---|
| merged (normal) | [14, 656, 97.1, 50] |
| team split | [14, 639, 192.0, 67] |

The split costs +94.9 pt of width and +17 pt of height (one header row);
the top edge rises from 656 to 639, the bottom stays at the 14 pt inset.
Measured rects against the fixed chrome at 1280x720:

- palette panel `layout::panel_rect` = [362.4, 615.8, 406, 83]: the team
  panel's right edge (206.0) clears its left edge by 156.4 pt.
- START pill = [573.5, 556, 133, 44]: clears by 367.5 pt horizontally.

So the wider panel still clears both, with room to spare. Two columns were
chosen over stacking the teams vertically precisely to keep the height
growth to one header row instead of doubling the row count.

## Tests (in `src/battle/hud.rs` `mod tests`, the one existing test module)

- `team_counts_split_each_brush_by_team_in_first_appearance_order`: brush 2
  entered first, so it leads 3 red / 1 blue over brush 0's 0 red / 2 blue,
  and the split sums to `counts`.
- `the_team_panel_lists_each_brush_under_both_teams_with_its_own_number`:
  rows appear as `count-red-2`, `count-red-0`, `count-blue-2`,
  `count-blue-0` in paint order, each `count-n` reads its own team's number
  (3/1 and the red zero), both header dots fill with `TEAM_RED`/`TEAM_BLUE`,
  and the headers read "Red team"/"Blue team".
- `a_wiped_out_team_still_shows_zero_rows_and_the_panel_keeps_its_height`:
  with blue at zero on every brush, both blue rows still draw `0` and the
  panel rect matches the alive-blue rect.
- `the_normal_panel_is_unchanged_by_the_team_split`: merged rows stay
  `count-2` (28) over `count-0` (18), no `count-team*` keys, left edge at
  the 14 pt inset and bottom at 720-14.
- `the_team_panel_at_1280x720_clears_the_palette_and_the_start_pill`: rect
  overlap test against `layout::panel_rect` and the START pill constants.
- `the_snapshot_panel_splits_only_when_teams_is_set`: the dispatch path
  draws both team rows for a two-team snapshot.

## Capture

`RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap
docs/research/captures/2026-12-13/team-paused-counts.png --settle
--snap-state=team-paused` after a rebuild (binary mtime 16:13:13 newer than
`src/battle/hud.rs` 16:13:01; no `battle-draw` process left running).

Reading it myself: the bottom-left panel now reads, left column under a red
dot "Red team": 9 Soldier, 8 Sniper; right column under a blue dot
"Blue team": 9 Soldier, 9 Sniper. The dot colours match the Red/Blue team
label pills at the top of the same screen, sprite and name sit beside each
number, both columns align, and the four trees above the panel clear it.
The paused scene has no START pill (holding is false), so the START
clearance rests on the rect test above.

## Gate

`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
/tmp/bd-teamcounts-gate.log 2>&1` — `GATE_EXIT:0` (fmt check, clippy,
tests, release build all clean). Every `test result:` line:

```
test result: ok. 1271 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 205.24s
test result: ok. 39 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 126.60s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

## Notes

- `src/battle/hud.rs` was 497 lines at base (its inline test module alone
  is most of that) and is 850 after this lane; the 200-line cap was already
  exceeded before this change. Splitting the file was left alone to keep
  the diff to the panel and its tests, but the cap breach is real and
  pre-existing, widened here.
