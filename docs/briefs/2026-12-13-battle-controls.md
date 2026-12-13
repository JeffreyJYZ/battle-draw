# 2026-12-13 — the battle screen's two missing controls

## Why

`docs/reports/2026-12-13-control-inventory.md` leaves two battle-screen actions with no visible
control, and both are ordinary player moves rather than dev tools:

- **Back to the editor** — `Escape` only. A running round has no way out that a player can find,
  and the only other exit is to wait for it to finish.
- **Step one tick while paused** — `.` only. It is the one way to watch a fight closely, and
  nothing on screen suggests a paused round can be advanced.

The reference has neither button (it reaches both by key), so these are ours, judged by whether
they read clearly and stay out of the way.

## What to do

In `src/battle/chrome.rs`:

1. **A back control.** A small, quiet affordance in the top-right strip area or beside the paused
   pill — decide which and say why. It must call the same path `Escape` does, and it must not sit
   under the existing four strip icons or shift them (their count and flush-right geometry are
   tested).
2. **A step control** that appears only when the round is paused, next to the paused pill: one
   tick per press, through the same function the `.` key calls. When the round is not paused it
   must not exist at all rather than sit there disabled — a paused-only action needs to be visible
   exactly when it is meaningful.
3. Both need their behaviour on the touch/pointer side: no press may leak through to the canvas
   and start a stroke, and neither may disturb the drawn units underneath.

## Proof

- A test that drives the real chrome builder: back exists on a running round and on a held one;
  step exists only while paused; each dispatches the same operation the key does (assert the
  state after the press, not that a handler exists).
- A test that a press on either control does not reach the canvas.
- Captures: `--snap-state=running-battle` for back, `--snap-state=paused` for both, into
  `docs/research/captures/2026-12-13/`.

## Rules

- Files you own: `src/battle/chrome.rs` and a test module for it. Do not touch `src/ui/topbar.rs`,
  `src/ui/pills.rs`, `src/editor/**`, `src/demo.rs` or any report but your own.
- 200-line cap with tests counted; new tests go in their own module.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-battle-controls-gate.log 2>&1`. Report `GATE_EXIT` and every `test result:` line. Never
  pipe a test or gate run, never sleep-wait on a background run.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-battle-controls.md`: where each control sits with its rect, what it does
not overlap, the tests, and the capture paths.
