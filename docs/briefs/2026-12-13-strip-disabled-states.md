# 2026-12-13 — a button that does nothing should not look like a button

## Why

`docs/reports/2026-12-13-battle-screens-look.md` item 8: on the battle screen the erase and clear
controls are inert — erasing is a held-round gesture and clear has nothing to clear — but they are
drawn as the same ringed circles as pause and sound, with only the glyph inked a little greyer. A
player taps them and nothing happens, twice, and then stops trusting the strip.

We already solved this shape once: the undo/redo pair greys out, loses its pointer and drops its
press handler when there is nothing to do. The strip should use the same language.

## What to do

In `src/ui/topbar.rs`, make each strip button's dead state legible and honest:

- when a control cannot act on this screen, draw it visibly disabled (fainter ring and glyph) and
  give it no pointer cursor and no press handler — not a live-looking ring with muted ink;
- that covers erase and clear on the battle screen, pause on the drawing screen, and sound when the
  audio device failed (already a distinct state — do not merge it with "disabled");
- the live look on the screens where they work must not change at all.

## Proof

- A test that walks the strip's buttons per screen and asserts, for each, whether it carries a press
  handler, and that the disabled ones are drawn with the disabled ink. Drive the real bar builder.
- A test that the four live states (drawing: erase/clear, battle: pause/sound) keep their handlers.
- No gate: several lanes share this tree. Report the diff and test names; the coordinator gates once.

## Rules

- Files you own: `src/ui/topbar.rs` and its test module (`src/ui/topbar_error_tests.rs` exists — add
  a sibling rather than growing it past 200). Nothing else.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-strip-disabled-states.md`: the state table per screen, the disabled
treatment, the tests, and anything that turned out to need a decision.
