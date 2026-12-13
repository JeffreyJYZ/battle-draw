# 2026-12-13 — unit icons in the result team rows

## Why

`docs/reports/2026-12-13-result-team-icons.md` established that the reference's result team
row draws a per-unit icon before the name (`Et.h(brush, Et.a)`), and that ours does not:

```
.report-unit { align-items:center; display:flex; gap:8px; }
.report-unit .unit-icon { flex:none; height:22px; margin:-2px -4px; width:28px; }
```

The icon is the same sprite the in-battle count chips use, so no new asset and no new draw
path is involved. This is the last known visual absence on the screen a battle ends on.

## What to do

In `src/ui/result_teams.rs::unit_row`, before the name child, add the icon slot:

- a `28x22` slot keyed `report-unit-icon-<side>-<index>`, laid out with `flex:none`
  semantics (fixed size, no growth);
- inside it, when the row has a brush, the painter the report names:
  `chip::sprite_shape(&brush, 20.0)` drawn on a canvas positioned to centre the glyph in
  the 28x22 box (the report recommends a 20x20 canvas at `(4, 2)`; use your judgement and
  say which you chose);
- resolve the brush with `data::brush_by_id(BrushId(unit.brush))`;
- a Total row (`unit.brush == u32::MAX`) keeps the slot and draws nothing in it, matching the
  reference's empty `<span class="unit-icon"></span>`.

Keep the name's `.grow(1.0)` and the counts pinned right, and keep the gap at 8. The report
measured that 28 + 8 + ~56 leaves ~139 px for the name at 1280x720, so nothing should be
pushed out; if the numbers do not fit at that width, report it rather than shrinking the
icon silently.

## Proof

- A test that frames the standard report and asserts the icon slot's rect is 28x22 for a
  brush row and that a brush row has a canvas child inside it — driving `report_teams::rows`
  (or whatever builds the rows) and reading the produced elements, not a re-declared box.
- A test that the Total row's slot exists and has no canvas child.
- A direct check that `chip::sprite_shape(&brush, 20.0)` is non-empty for at least one real
  brush, so the fallback path is not what is being drawn.
- A capture: `RUNE_OPEN_INACTIVE=1 target/release/battle-draw --snap <path> --settle
  --snap-state=result --no-audio`, saved under `docs/research/captures/2026-12-13/result.png`.
  Report the path even if you cannot view it; the coordinator reads it.

## Rules

- One writer: you have the tree. Keep it compiling; no worktrees, no second `target/`.
- Files you own: `src/ui/result_teams.rs`, plus a new test module if `result_teams_tests.rs`
  or the layout tests would otherwise exceed 200 lines. Nothing else — in particular not
  `src/ui/chart*.rs`, `src/audio/**`, `PARITY.md` or any report.
- Gate once, unpiped, to a file:
  `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-icons-gate.log 2>&1`
  and report `GATE_EXIT` plus both `test result:` lines. Never pipe a test or gate run.
- Do not commit, do not push.

## Report

Append your outcome to `docs/reports/2026-12-13-result-team-icons.md` under a
`## Implemented` heading: the box you chose, the test names, the capture path, and any
place the measurement above proved wrong.
