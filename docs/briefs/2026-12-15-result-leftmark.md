# 2026-12-15 — a dark glyph fragment just left of the result card at 1440×900

## Why

The result-overlay size pass found exactly one defect and it is a still-visible one: at **1440×900 only**, a small
dark glyph-shaped fragment sits just outside the card's left edge at about **x 424–431, y 242–258** (logical
coordinates). It is absent at 1024×640 and at 1280×720. Crops:
`docs/research/captures/2026-12-15/result-sizes/crop-1440-leftmark.png` (120×120 at 360,220) and
`crop-1440-leftmark-wide.png` (80×60 at 400,225). It does not overlap the card; it is a stray mark on the scrim at the
height of the card's heading.

## What to establish

1. **What element paints it.** At 1440×900, dump the result view's elements (rects, keys, text) or bisect by hiding
   parts, and name the element whose rect or glyph lands at x 424–431, y 242–258. A stray glyph outside its container
   is usually a text element whose box is positioned or sized for the 1280 layout and overflowed at 1440, or an
   absolutely positioned child of the card whose offset is computed from the wrong origin.
2. **Why only 1440.** State what is different at 1440×900 (card centred at a wider margin, a parent width, a
   transform) that makes the same code land inside the card or off-screen at the other sizes.

## What to change

- Fix the stray mark at its cause; do **not** cover it with a mask, a clip on the whole card or a scrim tweak.
- Keep the overlay composition (field, `rgba(20,18,24,.45)` scrim, card) and the bundle's scrim colour untouched.
- If the mark turns out to be the frozen battlefield (a unit or prop drawn through the scrim rather than a UI
  element), say so plainly and report instead of editing: a dimmed unit behind the scrim is expected, a sharp dark
  glyph on the scrim is not.

## Proof

- The element identified with its key/rect, or the measurement showing it is field content.
- A 1× capture of `result` at 1440×900, 1280×720 and 1024×640 after the fix, downscaled to logical size, cropped to
  the card's left edge at each: the fragment is gone at 1440 and nothing else moved.
- A test that pins the cause (for example the offending element's rect lies inside the card at 1440×900), on the
  element tree the app builds.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-leftmark-gate.log`; report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `src/ui/result*.rs`, `src/app_view.rs`, `src/app_view_tests.rs` and one test module. Do **not** touch
  `src/editor/**`, `src/battle/ground.rs`, `tools/geom/**` or the overlay scrim value.
- 200-line cap with tests counted; one window one state type.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. Captures with `--snap <path>` as a value and `--size WxH`, downscaled to
  logical size before judging. No commits, no pushes.

## Report

`docs/reports/2026-12-15-result-leftmark.md`: the offending element and why only 1440, the fix, before/after crops at
all three sizes, the test, and the gate.
