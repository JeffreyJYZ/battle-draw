# 2026-12-13 — strip disabled states

## What was wrong

On the battle screen, erase and clear were already inert in behaviour (no press handler, no
pointer) and their glyphs already drew in the muted grey, but their rings drew at full strength,
identical to the live pause and sound rings beside them. The one legible difference was glyph
ink, which a player reads as decoration, not state.

## State table

| Screen | Control | State | Ring | Glyph ink | Cursor | Press |
|---|---|---|---|---|---|---|
| Drawing | erase | live | hairline, full | `icon` | Pointer | toggles erase |
| Drawing | clear | live | hairline, full | `icon` | Pointer | clears |
| Drawing | bars | disabled | hairline at half alpha | `ink_muted` | Default | none |
| Drawing | sound | live | hairline, full | `icon` | Pointer | toggles mute |
| Battle | erase | disabled | hairline at half alpha | `ink_muted` | Default | none |
| Battle | clear | disabled | hairline at half alpha | `ink_muted` | Default | none |
| Battle | pause | live | hairline, full | `icon` | Pointer | toggles pause |
| Battle | sound | live | hairline, full | `icon` | Pointer | toggles mute |
| Either | sound, audio device failed | failed (distinct, not disabled) | hairline, full | `icon`, crossed glyph | Pointer | toggles mute |

The live drawing on screens where a control works is unchanged: same ring colour, same ink, same
fill, same glyph. Only the disabled ring changed.

## Treatment

New `topbar::button_ring(mode, key)` beside the existing `button_ink`: live controls keep
`palette.hairline`; inert ones keep the same hairline at `DISABLED_RING_ALPHA` (0.5), so over the
white fill the dead rings sit visibly paler than the live rings in the same strip. Ring and glyph
now fade together, the undo/redo pair's language (muted ink, no pointer, no press handler; those
three already held for the strip and are unchanged).

The alpha is derived in `topbar.rs` from the hairline token rather than added to the palette,
because this lane owns only `topbar.rs` and its test module. If a future lane wants a named
disabled-ring token, `DISABLED_RING_ALPHA` is the one line to move.

A failed audio device is not merged into "disabled": `is_live` still returns true for sound, so
the speaker keeps its full ring, pointer and press, and its failure state stays the crossed glyph
plus the reason bubble below it.

## Tests

New module `src/ui/topbar_disabled_tests.rs` (199 lines), driven through the real headless
runtime (`crate::app::view`), not the pure helpers alone:

- `each_strip_button_draws_and_points_by_its_live_state`: walks all four buttons on both screens;
  asserts the built element's border colour equals `button_ring`, the ring and ink match the
  live/disabled expectation, and the runtime cursor at the button centre is Pointer when live and
  Default when dead.
- `only_live_strip_buttons_take_a_press`: clicks every button on both screens from a fresh
  runtime; asserts the (erase, strokes, muted, paused) snapshot changes by exactly that control's
  one action when live and not at all when dead. This covers the four live states the brief names
  (drawing erase/clear, battle pause/sound) plus the dead ones.
- `a_failed_audio_device_does_not_disable_the_speaker`: with `audio_error` set on both screens,
  asserts the reason bubble is present, sound keeps the full hairline ring, the Pointer cursor
  and a working mute press, and battle erase stays disabled.

No gate was run, per the brief: four lanes share this tree and the coordinator gates the combined
tree once. Both files pass `rustfmt --check`; test bodies follow the proven helpers in
`palette_history_tests.rs` and `hit_tests/controls.rs`.

## Decisions

- Disabled ring alpha 0.5, chosen so the dead rings read as present-but-pal against the live ones
  in the same strip rather than vanishing: the glyph carries the second cue, so the ring only has
  to differ clearly from its neighbour, not disappear.
- `role="button"` stays on inert controls, matching the undo/redo pair; changing the accessibility
  role was out of scope for this lane.
