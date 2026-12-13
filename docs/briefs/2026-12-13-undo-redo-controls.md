# 2026-12-13 — undo and redo need buttons

## Why

`docs/reports/2026-12-13-control-inventory.md` ranked this first of the missing controls: undo
is `U`/`Cmd-Z` and redo is `R`/`Cmd-Y`/`Shift-Cmd-Z`, and neither has any visible control. Both
are ours (the reference has no undo), so nobody arriving at this app can discover them — the
most common editor action is also the most hidden one.

## What to do

Add a visible undo and redo control to the drawing screen.

- They belong where the player is drawing, not in the top-right icon strip: that strip is the
  reference's four icons, its count and flush-right geometry are tested, and Oracle-wrapping a
  pair of history controls into it would disturb `t::ICON_BTN_COUNT`,
  `layout::icon_rects` and the tests that pin them.
- The palette panel is the natural home — the inventory measured room in its header row for a
  small pair that does not change the panel's outer rect. Use the same icon language as the
  rest of the app (`chip`/`unit` drawing or a simple vector path), not a glyph font.
- Both must show their state: a disabled look when there is nothing to undo or redo, because a
  button that silently does nothing is worse than a key that does nothing.
- They must not steal the brush selection or drag behaviour of the palette (the panel is
  draggable and its chips select on press; `ui/palette_move_tests.rs` and the chip press tests
  pin that).
- Keyboard stays: the keys keep working exactly as they do now.

## Proof

- A test that drives the real chrome builder and asserts the two controls exist only where
  they should, that their enabled state follows the history (`can_undo` / `can_redo`), and that
  pressing them calls the same history operations the keys do.
- A test that the palette's outer rect is unchanged by their presence at 1280x720.
- A capture: `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap
  docs/research/captures/2026-12-13/undo-redo.png --settle --snap-state=drawn` and, if a stroke
  is part of the scene, one with history non-empty so the buttons read as live.

## Rules

- Files you own: `src/editor/chrome.rs`, `src/ui/palette.rs`, `src/ui/theme.rs` (new size
  constants only), and test modules for them. Nothing else — not `src/ui/topbar.rs`, not
  `src/audio/**`, not `PARITY.md`.
- 200-line cap with tests counted; new tests go in their own module rather than growing a file
  past it.
- The reference is not a spec: if a control makes the drawing screen worse, say so and choose
  the version that plays better, recording the reason.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-undo-gate.log 2>&1`. Report `GATE_EXIT` and both `test result:` lines. Never pipe a
  test or gate run, never sleep-wait on a background run.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-undo-redo-controls.md`: where the controls sit with their rects, the
icon approach, the disabled-state rule, the tests, and the capture path.
