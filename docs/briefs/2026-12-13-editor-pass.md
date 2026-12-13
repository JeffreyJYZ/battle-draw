# 2026-12-13 — look at the editor, with all the controls it just gained

## Why

The editor has accumulated more new controls today than any other surface, and it has not been looked at
since: undo/redo in the palette header, the brush-size stepper beside the Team battle toggle, the red START
pill above the palette, the selected-chip tile, the disabled strip states, and four palette tabs whose
chips have all been redrawn or retinted.

Every look pass so far has found something. The editor is the screen a player spends most of their time on.

## What to look at

Capture and read, at 1280×720:

- `--snap-state=paused` — the empty editor: strip, hint line, palette, unit pill, stepper, toggle
- `--snap-state=drawn` — a drawn army: START visible above the palette, counts pill populated
- `--snap-state=cursor`, `cursor-max`, `cursor-wall` — the brush ring at three sizes, since the stepper now
  claims to show the size the ring draws
- `--snap-state=palette-army`, `palette-animals`, `palette-mythical`, `palette-terrain` — each tab, checking
  the selected-chip tile and that the seven terrain chips read as one set
- `--snap-state=moved-palette` — the palette dragged, since it is draggable and its header now holds buttons
- `--snap-state=team` — the Team battle toggle on, if that scene reaches it

Judge:

1. **Does the brush-size stepper tell the truth?** Its dot and number must match the ring drawn on the
   canvas in the cursor scenes. A stepper that disagrees with the brush is worse than none.
2. **Do the new controls sit in a hierarchy?** START, the stepper, the toggle, the palette header's
   undo/redo: is it obvious what is primary, or does the screen read as five equal things in the corners?
3. **Does the selected chip read on every tab**, including the four terrain chips whose art just changed?
4. **Do the disabled and empty states read?** An empty editor's counts pill, the undo/redo pair with no
   history, the stepper at its limits.
5. **Anything overlapping, clipped or misaligned** — the palette header with six items in it, the START pill
   above the panel, the hint line, the strip.

## Rules

- **Read-only.** Captures and one report. No source edits, no commits, no builds.
- Every capture is `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=<name>`,
  one at a time, and the binary must be newer than the tree's sources — check `stat` before trusting a
  picture, because a stale binary once described a UI that was never on screen.
- Captures in `docs/research/captures/2026-12-13/`, crops under `crops/editor-pass/`.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3.

## Report

`docs/reports/2026-12-13-editor-pass.md`: one section per scene, what reads right, what reads wrong with crop
coordinates, and a ranked defect list — ranked by what a player notices first.
