# 2026-12-13 — a team round that is paused can be captured

## Why

`docs/reports/2026-12-13-battle-screens-look.md` ends with a coverage gap it could not close: no
scene produces a **team round that is paused**, so the paused pill's team-mode offset (y=86) has
never been seen on screen, and neither has the combination of pill plus midline plus both team
labels — which is the busiest chrome the battle screen can show.

Every visual defect found this week was found by looking at a capture, and this is the one state
nobody can look at.

## What to do

Add a snap scene (`src/demo.rs`, `SnapState`) that builds a team round, pauses it, and leaves it
at a mid-fight moment with units on both sides of the midline, so one capture shows:

- the dotted midline,
- the Red team and Blue team labels,
- the paused pill (team mode, its own offset),
- the counts panel with both teams' counts,
- units upright on both sides, facing each other.

Keep the existing `team` scene as it is — this is an additional state, named for what it is
(`team-paused`), and it should reuse the same seeded setup rather than inventing a second one.

## Proof

- A test in the demo tests: the scene state has `paused` true, `teams` true, units on both sides
  of the midline, and the view built from it contains the paused pill, the midline and both team
  labels. Drive the real scene builder and the real view function.
- The capture: `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap
  docs/research/captures/2026-12-13/team-paused.png --settle --snap-state=team-paused`, then look
  at it and state in the report what reads right and what does not — including whether the pill
  clears the labels and the midline at 1280x720.

## Rules

- Files you own: `src/demo.rs` and the demo test module. Nothing else — the terrain and unit
  drawing files belong to two other lanes right now.
- 200-line cap with tests counted.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-scene-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line. Never pipe a
  test or gate run, never sleep-wait.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-team-paused-scene.md`: the scene, the test, the capture path, and your own
reading of the picture with any defect it shows.
