# 2026-12-13 — brush size needs a visible control

## Why

`docs/reports/2026-12-13-control-inventory.md` ranked this second of the missing controls: the
brush size changes only with the **scroll wheel**, and it is the one drawing control with no
keyboard-less path at all — on a trackpad a scroll is a swipe nobody associates with a brush,
and there is no readout of the current size anywhere on screen.

## What to do

Add a visible brush-size control to the drawing screen, in the bottom-right corner **left of the
Team battle toggle**, which is otherwise empty:

- a compact stepper: the current radius shown as a filled dot at its real size (clamped to the
  control so a huge brush does not blow the layout), a `−` and a `+` that each step the size by
  one, and the current radius in points beside the dot so the number is readable.
- the dot must track the real brush radius, because the whole point is that a player can see how
  big the brush is before drawing with it.
- the wheel keeps working exactly as it does now; the stepper calls the same
  `on_wheel`/size-change path rather than a second implementation.
- disable a stepper at the minimum or maximum rather than letting it stop silently at the end.
- it must not collide with the Team battle toggle at 1280x720 or at the narrowest size your
  sweep covers, and must not overlap the palette panel or the START pill.

## Proof

- A test that drives the real chrome builder: the stepper is present on the drawing screen and
  absent on the battle screen, its rect clears the Team battle toggle and the palette panel, the
  dot's radius tracks the brush radius, and each press moves the size by exactly one step through
  the same function the wheel uses.
- A test that the toggles/keys still work: wheel and the stepper produce the same size values,
  and the size clamps at both ends.
- A capture: `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap
  docs/research/captures/2026-12-13/brush-size.png --settle --snap-state=drawn`.

## Rules

- Files you own: `src/ui/pills.rs` and one new test module. **Do not touch `src/ui/palette.rs`,
  `src/ui/theme.rs`, `src/editor/chrome.rs`, `src/editor/history.rs` or `src/demo.rs`** — an open
  PR owns them right now. If you need a constant, define it in your own module.
- 200-line cap with tests counted; the new test module keeps `pills.rs` under it.
- The reference does not have this control; it is ours, so it is judged by whether it reads
  clearly and does not clutter the corner. Say in the report what you rejected and why.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-brushsize-gate.log 2>&1`. Report `GATE_EXIT` and both `test result:` lines. Never pipe
  a test or gate run, never sleep-wait on a background run.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-brush-size-control.md`: the control's rects, how the dot is scaled, what
you rejected, the tests, and the capture path.
