# 2026-12-13 — undo enabled ink: root cause, three-state rule, tests

## Why the enabled ink never painted in the capture

The ink choice and the layer order in `src/ui/palette/history.rs` were correct. The flag was
false. There are two builders for the drawn scene and they diverged:

- `snap_state(SnapState::Drawn)` in `src/demo.rs:388` records each stroke through
  `e.history.push(...)`, with a comment saying the drawn scene's undo button should read live.
  Only tests call it (`snap_state_from_str`, `capture_state`, `state_for_snap`).
- `scene_drawn` in `src/demo.rs:621`, registered as the rune `--scene drawn` handler in
  `src/main.rs:23`, pushes strokes straight into `s.editor.drawing.strokes` and never touches
  history. The capture path is `--snap-state=drawn`, which `main.rs` relaunches as
  `--scene drawn`, so every `--snap-state=drawn` capture runs with an empty history stack,
  `can_undo()` false, and the muted ink correctly painted for a disabled button.

Measured before any change: `drawn-before.png`, PNG box x1415–1545, y1235–1325 (the pair),
darkest pixel luminance 140, rgb (140,140,140), zero pixels below 120. That is the disabled
ink for a button whose flag is false, not ink lost between branch and rasteriser.

In live play the flag is true: a drag commit records through history at
`src/editor/pointer.rs:48` (`e.history.push`), and the button-press test
(`presses_drive_the_same_history_the_keys_drive`) proves the enabled button undoes. So a real
player who has drawn does get the full ink; the defect was capture-only, plus the pair's
disabled look not matching the strip (below).

Fixing the capture itself needs `scene_drawn` to record through history the way
`snap_state(Drawn)` already does. That file was outside this lane's ownership, so it is left
for the coordinator: one change in `src/demo.rs:621`, replacing the direct
`drawing.strokes.push` with `s.editor.history.push(&mut s.editor.drawing, ...)`.

## The three-state rule now painted

The app has no hover or pressed paint state anywhere, so the pair has exactly two looks,
taken from the buttons the strip already uses:

| state | glyph ink | ring | fill | cursor |
|---|---|---|---|---|
| enabled | `p.icon` #3f4247 | hairline, full strength | `p.chip_selected` #e6f0ff (the stepper's enabled fill) | pointer |
| disabled | `p.ink_muted` #8c8c8c | hairline at 0.5 alpha (the top strip's inert ring) | white | default |

Before this change a disabled history button kept the full-strength ring, unlike every inert
top-strip control, so it half-read as live. Now ring and glyph fade together on both strips,
and a live history button reads live from its pale disc alone.

## Changes

- `src/ui/palette/history.rs`: `history_ring(enabled)` and `history_fill(enabled)` added;
  `history_button` paints from them. Position, size and glyph unchanged.
- `src/ui/palette.rs`: re-exports the two new helpers; registers the new test module.
- `src/ui/palette_history_ink_tests.rs` (new, 142 lines): the tests below.

## Tests (targeted run, no gate per brief)

`cargo test palette_history`: 5 passed.

- `painted_glyph_ink_is_full_when_history_is_live_and_muted_when_it_is_empty`: every stroke
  colour in the painted glyph shape is `p.icon` when live and `p.ink_muted` when disabled,
  for both arrows, with the enabled ink at least 40 luminance bytes darker (tokens sit 74
  apart). Through the real view, a recorded stroke presents undo with the pale fill and full
  ring and redo disabled; empty history presents both disabled.
- `history_disabled_matches_the_strip_disabled_ring_and_ink`: history's disabled ink and ring
  equal `topbar::button_ink`/`button_ring` for the inert editor control, its live ring equals
  the strip's live ring, and presented in one frame the disabled history ring and the inert
  strip button's ring are the identical colour.
- The three pre-existing `palette_history_tests` still pass unchanged.

`cargo fmt` then `cargo fmt --check`: both clean.

## Capture

Rebuilt first: `target/debug/battle-draw` 22:33:30, newer than `history.rs` and `palette.rs`
(22:33:08 / 22:32:03). Captures in `docs/research/captures/2026-12-13/undo-enabled-ink/`:
`drawn-before.png`, `drawn-after.png`, `paused-editor-after.png`, crop
`palette-header-after.png`.

Measured darkest pixel in the pair box: 140, rgb (140,140,140), zero pixels below 120, before
and after. My own reading of the crop: no, undo does not read live in this capture, and it
cannot until `scene_drawn` records history, because in that scene the flag is genuinely
false and the button now paints the strip's disabled look exactly (pale ring, muted arrow).
The before/after pair therefore confirms the disabled presentation, not the enabled one. The
enabled presentation is proven at the presented-element level by the tests above; the visual
proof needs the one-line `scene_drawn` fix, then a recapture of `--snap-state=drawn` should
show undo with the pale-blue disc, full ring and #3f4247 arrow beside a muted redo.
