# 2026-12-13 — the audio error's box now holds its sentence

## Before

`docs/research/captures/2026-12-13/audio-error.png`, the first capture of the broken-device
state: the bubble's right edge ended at about x=1751 and the text
`no output device named "__none__"` ran to about x=1870, so the sentence left its own box and
came within 130 points of the window edge. Nothing wrapped, so a longer reason such as
`the default output config failed: …` would have run off the canvas entirely.

## What changed

`src/ui/topbar.rs` sizes the bubble from the measured sentence instead of a fixed box:

- `rune::text::measure(err, &[], style, None)` gives the unwrapped width, used only to decide
  the cap;
- the box is `content + 2*pad` clamped to `[96, 260]`;
- it is right-aligned to the speaker and clamped to `viewport.0 - 8`;
- the height is re-measured with `Some(box_w - 2*pad)` so the wrapped text fits, with a
  24-point floor.

## After

`docs/research/captures/2026-12-13/audio-error-fixed.png`: the bubble contains the whole
sentence on one line, its right edge flush with the speaker's, and it stays inside the window.
A longer sentence wraps rather than overflowing, which the test covers.

## Tests

`src/ui/topbar_error_tests.rs` drives the real bar builder: a long sentence must keep the box's
right edge inside the viewport and grow its height with the wrap, and a short sentence must not
collapse below a legible width. Both run against the builder that draws it, not a re-declared
box.

## Gate

`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh`: 1226 lib, 1266 bin, 0 failed, release
build finished with no errors.
