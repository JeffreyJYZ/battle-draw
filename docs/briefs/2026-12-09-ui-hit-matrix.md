# Brief: UI hit-test matrix

## Goal

Prove every clickable element hits what it looks like it hits. Work in `src/ui/` only: build the view tree at 1280x720 and test hit testing and click handling element by element, with no window.

## Matrix

- Every palette chip: clicking each of the 29 selects that exact unit type; the area outside the strip hits nothing; the selected ring follows the selection.
- Tabs: each tab click switches to its own panel, the active underline matches, and clicking the active tab is a no-op.
- Team toggle: both directions, with the drawing cleared on the transition the app expects.
- Controls: pause, step, mute, stats, back and close, plus any button found while reading: each click performs its action exactly once.
- Empty space: a click on the canvas background neither draws nor toggles anything.
- Overlap: a click on a control floating over the canvas reaches the control, not the canvas beneath.
- Resize: the same elements hit at 1024x640 and 1600x900, and a click near a boundary does not land on its neighbour.

## Constraints

- Use the existing element list, bounds and hit-test helpers; do not build a parallel path.
- Fix real hit-target defects: bounds that differ from the drawn box, a chip selecting its neighbour, an overlay eating canvas clicks. Report a design choice rather than changing it.
- Files: `src/ui/hit_tests.rs`, wired from `src/ui/mod.rs`, both owned by this lane.

## Report

The matrix covered, every defect with before and after, and final test counts.