# 2026-12-13 — in a team battle the counts should say which team

## Why

`docs/reports/2026-12-13-battle-screens-look.md` item 6: on a team round the counts panel adds both
teams together, so `28 Soldier / 18 Sniper` is a number for nobody — a player watching the red half
lose cannot tell whether the red soldiers are dying or the blue ones are. The screen already says
which side is which (Red team, Blue team, a midline), so the readout is the one part that does not.

## What to do

In team mode, split the panel by team:

- group the rows under the two teams, in the order the team labels appear (`team-red` left,
  `team-blue` right), with the same red and blue dots the labels use, and the per-team count beside
  each brush;
- keep the single merged panel in a normal (non-team) round exactly as it is now, including the
  first-appearance order the last change established;
- a team with no units left should still be present with zeroes rather than vanishing, so the panel
  does not change height when a side is wiped out;
- the panel must not grow past the space the merged one occupies at 1280x720, or it will collide
  with the palette and the START pill — measure it and say what it costs.

## Proof

- A test that builds a team panel with different counts per side and asserts each brush appears
  under both teams with its own number, the dots are the team colours, and a wiped-out side still
  shows zero rows.
- A test that the normal round's panel is unchanged: same rows, same order, same rect.
- A test that the team panel's rect at 1280x720 does not overlap the palette panel or the START
  pill.
- A capture of `--snap-state=team-paused` after a rebuild (binary mtime newer than your file), and
  your own reading of it.

## Rules

- Files you own: `src/battle/hud.rs` and a test module. Nothing else — the terrain modules have
  another lane in them right now.
- 200-line cap with tests counted.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-teamcounts-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line. Never pipe a
  test or gate run, never sleep-wait.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-team-counts.md`: the panel layout with its rects, what it cost in height,
the tests, and the capture.
