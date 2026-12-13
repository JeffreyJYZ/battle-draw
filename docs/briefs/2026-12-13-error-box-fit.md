# 2026-12-13 — the audio error's box does not hold its own sentence

## Why

`docs/research/captures/2026-12-13/audio-error.png` is the first look at the broken-device
state, and it shows a defect the tests could not:

- the message sits in a white rounded box whose **right edge is at about x=1751** while the
  text `no output device named "__none__"` runs to **about x=1870**, so the sentence spills
  out of its own bubble and almost reaches the window edge;
- nothing wraps: a longer sentence (e.g. `the default output config failed: …`) would run
  clean off the canvas.

The state itself is right — the sentence is the real `Err` from `audio::device::open`, and the
speaker marks the broken state distinctly from mute.

## What to do

In `src/ui/topbar.rs`, the message the bar draws under the speaker:

1. Give the box a maximum width and let the sentence wrap inside it, so the bubble always
   contains its text at any length.
2. Clamp the box to the viewport: it hangs from a control near the right edge, so a wide box
   must not cross the window edge. Decide between right-aligning the box to the speaker's
   right edge and clamping to `viewport.0 - margin`, and say which in the report.
3. Keep it readable at the default 1280x720 and at the narrowest size your sweep covers.

Measure the text width the same way the rest of the file does (do not hard-code 1870); the
numbers above are from the capture and are evidence, not constants.

## Proof

- A test that draws the bar with a long error sentence and asserts the box's right edge is
  inside the viewport and that the box's height grows with the wrapped text — driven by the
  real builder function, not a re-declared box.
- A second case with a short sentence, asserting the box does not shrink below something
  legible and still sits inside the viewport.
- A capture after the fix: `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap
  docs/research/captures/2026-12-13/audio-error-fixed.png --settle --snap-state=audio-error`
  and report the path.

## Rules

- Files you own: `src/ui/topbar.rs` and a test module for it. Nothing else — in particular not
  `src/audio/**`, `src/demo.rs`, `PARITY.md` or any report except your own.
- 200-line cap with tests counted; put tests in their own module if the file would exceed it.
- One gate, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh >
  /tmp/bd-errbox-gate.log 2>&1`. Report `GATE_EXIT` and both `test result:` lines. Never pipe a
  test or gate run and never wait on a background run with `sleep`.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-error-box-fit.md`: the measured text width and box width before and
after, the clamp rule you chose, the test names, and the capture path.
