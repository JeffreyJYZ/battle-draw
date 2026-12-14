# 2026-12-14 — `Show less` should look like the fold it is

## Why

`docs/reports/2026-12-14-hud-pass.md` finding C: the counts panel's expanded state ends with **`Show less` as
plain text**, while every other control in the app is a shape with an ink ring — the history pair in the
palette header, the strip's icons, the stepper's `−`/`+`, the fold's folded state `+N more`.

It works. It does not look pressable, and the folded and expanded states of the same control look like two
different kinds of thing.

## What to do

1. **Check the reference first.** `1ba73cf.js`, the `#counts` rules: if the site's fold is plain text too, then
   matching it is correct and this becomes a recorded divergence *in our favour* only if we prefer the control
   look — decide with the bundle in hand and say which way you went.
2. **If we change it**, give both states the same control language: the folded `+N more` and the expanded
   `Show less` should read as one control in two states, using the ink, ring and cursor the app already uses
   for pressable things. Do not grow the panel's height to do it — row A pinned the worst case.
3. Keep the key (`count-more`), the label text and the toggle behaviour exactly as they are.

## Proof

- A test that the fold's painted ink, ring and cursor are the same in both states and match a known control's
  tokens (compare against `topbar::button_ink`/`button_ring` or the palette's history button rather than
  hard-coding colours), and that pressing it still flips `expanded`.
- A 1× capture of both states (`counts-eight` and `counts-eight-expanded`) after a rebuild, with the binary's
  mtime confirmed newer than your sources.
- A test that the panel's height in both states is unchanged from before your change, so a larger control
  cannot eat the margin finding A pinned.

## Rules

- Files you own: `src/battle/hud/row.rs` (the fold control) and a test module. Do **not** touch
  `src/battle/hud/panel.rs`, `src/battle/hud/teams.rs` or `src/ui/**`.
- 200-line cap with tests counted. `cargo fmt` then `cargo fmt --check` before finishing.
- Judge visuals at 1×; never snap with `target/release/battle-draw` — it hangs instead of writing a file.
- One gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-fold-gate.log`. Report `GATE_EXIT` and every
  `test result:` line. `cargo test` alone is not the gate.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`;
  never wait on a background shell with `sleep`. No commits, no pushes.

## Report

`docs/reports/2026-12-14-fold-control.md`: what the reference does, what you chose, the tokens compared, the
tests, the two 1× crops, and the panel-height check.
