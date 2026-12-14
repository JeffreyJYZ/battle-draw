# 2026-12-14 — the result card is an overlay, and ours replaces the screen

## Why

The bundle says the result is an **overlay**, proved from its own code:

- `c3:8717-8738` calls `draw` every RAF frame; `paused` halts the tick, never the draw; `c3:10228-10252` calls
  `this.renderer.render(this.sim, t)` unconditionally at `:10235`.
- `watchRound()` (`c3:10443-10461`) only records the result and emits it — no `sim.clear()`, no loop stop.
- The card sits on a full-screen scrim: `.report` is `background:rgba(20,18,24,.45)` over the whole viewport, with a
  white `.report-card` (max-width 580px) on top.

Our `app_view.rs:22` renders `Screen::Result` as the result view alone, so the battlefield is simply gone — a
roughly 700 px-wide band of content the reference keeps visible at 1280×720.

## What to change

1. `Screen::Result` composes, back to front: **the last battle frame**, a **full-viewport scrim `rgba(20,18,24,0.45)`**,
   then the existing result view. The battlefield is the fight's own drawing — ground, terrain, units — not the battle
   chrome: the reference's HUD is DOM and is gone at result, so no pause button, strip or counts panel behind the
   scrim.
2. **Freeze at the last frame.** The bundle keeps stepping the sim behind the card, but that is motion nobody has
   asked for and a whole state machine to keep alive; a frozen last frame is the accepted divergence and must be said
   so in the row. Do not start ticking the battle from the result screen.
3. Do not restyle the card, its scrim colour or its layout: the scrim is the bundle's exact `rgba(20,18,24,.45)`.

## Proof

- A test on the result view's element tree: it contains the battlefield's drawn elements **and** a full-viewport
  rectangle with alpha 0.45 and colour (20,18,24), and does **not** contain the battle chrome (pause control, strip).
- A second test that the composed view changes when the battle's last frame changes (so the background is live data,
  not a placeholder).
- A 1× `--snap-state=result` capture before and after, judged at 1280×720: units visible through the scrim behind the
  card, card still legible, scrim edge to edge.
- `PARITY.md` row 95 (result card) or a new row records the overlay with the bundle lines and the frozen-frame
  divergence; keep the counts in the summary table truthful (script-check them if a row is added).
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-result-overlay-gate.log`; report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: `src/app_view.rs`, the smallest split needed in `src/battle/view.rs` to render the field without its
  chrome, `src/ui/result*` only if the composition needs a wrapper, `PARITY.md`, and one test module. Do **not**
  touch `src/editor/**`, `tools/geom/**`, `src/battle/ground.rs` or `src/battle/field.rs`'s drawing.
- 200-line cap with tests counted; one window one state type — compose elements, never retype.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. Captures with `--snap <path>` as a value, downscaled to 1280×720 before
  judging. No commits, no pushes.

## Report

`docs/reports/2026-12-14-result-overlay.md`: the composition, the two tests, the before/after captures' verdict, the
row text, and one line on why the frozen frame is the accepted divergence rather than a missing feature.
