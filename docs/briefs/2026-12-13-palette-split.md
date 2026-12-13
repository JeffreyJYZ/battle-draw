# 2026-12-13 — split `src/ui/palette.rs` back under the line cap

## Why

`src/ui/palette.rs` is 505 lines against this repo's 200-line cap, and it was already 412 before
this week added the undo/redo controls. A file that size is where the next change goes wrong: the
panel, the tab row, the chip grid, the drag handling and now the history buttons all live in one
place, and a test for one of them has to read the whole file to know its neighbours.

## What to do

Split it by responsibility, not by line count, and keep every behaviour identical:

- the **panel shell** (outer rect, fill, radius, shadow, layout of the rows),
- the **tab row** (the four category tabs and their selected state),
- the **chip grid** (the brushes for the selected tab, their pressed state, the item layout),
- the **history pair** the last lane added,
- **drag/move** handling for the panel as a whole.

Put them in sibling modules under `src/ui/palette/` (or whichever split reads cleanest against the
existing module layout — `rg 'mod ' src/ui/*.rs` shows the pattern this crate uses), with the
existing public entry point (`palette::panel(...)`) still the one thing callers see.

## Rules

- **Pure refactor.** No behaviour change, no restyle, no renamed key, no moved rect. If you find
  something that looks wrong while moving it, report it — do not fix it here.
- Every existing test keeps passing **unmodified**. If a test needs changing to compile, that is a
  sign the split cut across the wrong seam: move the seam, not the test. Report any test you had to
  touch and why.
- Each new file under the 200-line cap with tests counted.
- Files you own: `src/ui/palette.rs` and anything under `src/ui/palette/`. Do **not** touch
  `src/ui/pills.rs`, `src/audio/**`, `src/editor/**`, `src/demo.rs`, `src/ui/theme.rs` — other lanes
  are in those right now.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-palette-split-gate.log 2>&1`. Report `GATE_EXIT` and both `test result:` lines. Never pipe
  a test or gate run, never sleep-wait on a background run.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-palette-split.md`: the before/after line counts per file, the seam you
chose and why, every test that had to move with its new module, and the gate numbers.
