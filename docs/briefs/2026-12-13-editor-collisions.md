# 2026-12-13 — two chrome collisions on the editor

## Why

`docs/reports/2026-12-13-editor-pass.md` items 3 and 4, both visible in captures:

1. **START orphans when the palette moves.** The red START pill is anchored to the viewport's bottom centre,
   while the palette panel floats and can be dragged. Drag the panel to the top-right and START sits alone at
   the bottom of an empty screen, pointing at nothing — it belongs to the palette's world, not the window's.
2. **The PAUSED pill covers the hint line.** In the paused editor the pill sits over the hint text, which
   reads `Tab for m[PAUSED]ce to pause` — one surface eating another.

Neither is a crash; both make the screen look assembled rather than designed.

## What to do

1. **Anchor START to the palette**: it begins above the panel and travels with it, clamped inside the viewport
   the way the panel itself is. If that makes it collide with the panel at some positions, say which and what
   you chose — the earlier clearance test (pill bottom clear of panel top by 4 pt) must keep passing.
2. **Stop the pill and the hint fighting**: either the hint yields while the paused pill is shown, or the pill
   moves clear of it. Check what the reference does with both visible before choosing.
3. Do not restyle either control; this is position and precedence only.

## Proof

- A test that with the palette moved to each corner, START's rect stays within a stated distance above the
  panel's top edge and inside the viewport — driven by the real chrome builder at the moved position.
- A test that the paused pill's rect and the hint's rect do not intersect on the editor screen, at 1280×720
  and at the narrowest size the sweep covers.
- Captures of `--snap-state=moved-palette` and `--snap-state=paused-editor` after a rebuild with the binary
  mtime confirmed newer, crops of both collisions, and your own reading.

## Rules

- Files you own: `src/editor/chrome.rs`, `src/ui/layout.rs` if the anchoring helper lives there, and their
  tests. Do not touch `src/ui/pills.rs` or `src/ui/palette/**` — other lanes are in those — nor
  `tools/geom/**`, the terrain modules or `src/demo.rs`.
- 200-line cap with tests counted. Format before finishing (`cargo fmt`, then `cargo fmt --check`).
- **Do not run a gate** — other lanes are in the tree; report the diff and test names.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`. No
  commits, no pushes.

## Report

`docs/reports/2026-12-13-editor-collisions.md`: where START anchors now, what the pill and hint do, the two
rect tests, and the crops.
