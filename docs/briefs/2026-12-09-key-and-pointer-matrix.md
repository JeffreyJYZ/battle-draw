# Brief: every key and pointer gesture on every screen

## Goal

Prove the input surface does exactly what the UI claims, screen by screen, with no window.

## Keys

For each screen (Editor, Battle, Result), fire every documented key and assert it does its own thing and nothing else:

- `Space` pause and resume, `Period` a single tick while paused, `M` mute with exactly one preference write, `C` clear, `` ` `` stats, `Escape` back, `Enter` start or release, digits 1-9 brush selection, `Tab` panel cycling, `R` rematch where it applies.
- A key that is not routed on a screen must change nothing: no state, no screen, no preference write.

## Pointer

- Left drag draws, right drag erases, scroll resizes the brush, and each asserts the stroke or brush change it should.
- A press that never moves draws a single unit; a drag with a zero-length move draws one stamp, not none.
- Scroll clamped at both ends of the brush size range.
- Releasing outside the canvas ends the stroke cleanly, with no stroke left in flight.

## Constraints

- Drive the real handlers (`run::on_key`, the pointer path), not the state directly, through the headless runtime helpers that already exist in `src/dev/e2e_support.rs`. Read them, do not edit them.
- Files: `src/run.rs` and a new `src/run_keys_tests.rs` wired from it. Nothing else; `src/dev/`, `src/main.rs`, `src/demo*.rs`, `src/ui/`, `src/sim/`, `src/audio/` belong to other lanes.

## Report

The matrix covered, every key or gesture that did something it should not, with before and after, and final test counts.