# 2026-12-13 — the undo button is always painted disabled

## Why

`docs/research/captures/2026-12-13/crops/editor-pass/` and the editor pass's item 2: with history non-empty,
the undo button still paints the **disabled** ink — `#8c8c8c`, luminance 140, not one pixel below 120 —
identical to its disabled redo neighbour. Meanwhile `#3f4247`, the enabled ink, appears elsewhere in the same
capture and never in the history buttons.

So the enabled state is invisible: a player with something to undo cannot tell the button will work, and a
player with nothing to undo sees the same thing. The whole point of the pair was that enabled and disabled
look different.

## What to do

1. Find why the enabled ink is not applied: the button's enabled flag, the ink choice, or the layer order
   (a disabled-looking fill painted over the glyph).
2. Make the three states visibly distinct: **enabled** (full ink), **disabled** (the muted ink the redo button
   already uses), and **hover/pressed** if the app has those states elsewhere — the strip's buttons show what
   the app's language is.
3. Do not change the button's position, size or glyph.

## Proof

- A test that with history non-empty the undo button's painted ink is darker than the disabled redo's by a
  stated margin, and that with history empty both are the muted ink — measured from the painted shape, not
  from a flag.
- A test that the disabled appearance the strip uses and the history pair's disabled appearance agree in hue
  and value, so the palette does not invent a second "disabled".
- A capture of `--snap-state=drawn` after a rebuild with the binary mtime confirmed newer, a crop of the
  palette header, and your own reading: can you tell undo is live?

## Rules

- Files you own: `src/ui/palette/history.rs`, the palette header wiring in `src/ui/palette.rs`, and their
  tests. Do not touch `src/ui/pills.rs` (another lane is there), `tools/geom/**`, the terrain modules or
  `src/demo.rs`.
- 200-line cap with tests counted. Format before finishing (`cargo fmt`, then `cargo fmt --check`).
- **Do not run a gate** — another lane is in the tree; report the diff and test names.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`. No
  commits, no pushes.

## Report

`docs/reports/2026-12-13-undo-enabled-ink.md`: why the enabled ink never painted, the three-state rule, the
tests, and the crop.
