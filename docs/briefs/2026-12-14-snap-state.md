# 2026-12-14 — an unknown snap state must fail loudly

## Why

A katana-capture lane passed `--snap-state=kitfield`. The app accepted it, exited 0, and rendered the default
editor, so three photographs labelled "KitField scene" contained no unit at all — and a legibility verdict was
made from them before anyone noticed. The typo is ordinary; the silent success is the defect, because a capture
harness whose wrong input produces a plausible picture manufactures false evidence instead of refusing.

## What to change

- Find where `--snap-state` is parsed (`src/demo.rs` owns the name table, `src/main.rs` the argument) and make an
  unrecognised name **fail before any window opens**: a message naming the bad value and listing the valid names,
  and a non-zero exit. Valid names must behave exactly as they do now.
- The same refusal applies to an empty value, and to a name that only differs by case or punctuation — do not add
  fuzzy matching; the point is a loud refusal, not a guess.
- Keep the change additive: `SnapState::parse` may return `Option`/`Result` as it already does; do not restructure
  the demo scenes or the headless path.

## Proof

- A unit test that every valid name still parses to its state, and that `kitfield`, `""`, and `KitField` are
  refused.
- A test of the refusal path that does not open a window: drive the argument parser (or a small extracted
  function) and assert the error text names the offending value and the exit is non-zero. If the parser is not
  separable from `main`, extract the smallest function that decides, and say so.
- One real command showing the refusal: `target/debug/battle-draw --snap <tmp path> --snap-state=kitfield` must
  print the message and exit non-zero, and must not write the PNG. Quote the exit status and the message.
- Confirm a valid state still captures: `--snap-state=kit-field` writes a 2560×1440 PNG showing units and the
  PAUSED badge.

## Rules

- Files you own: `src/demo.rs` (and its test module), `src/main.rs`, and the new test module. Do **not** touch
  `tools/geom/**`, `PARITY.md`, `src/ui/**`, `src/visuals/**`.
- `cargo fmt` then `cargo fmt --check`. One gate through `scripts/gate.sh`, unpiped, to
  `/tmp/bd-snap-state-gate.log`; report `GATE_EXIT` and every `test result:` line.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. Pass captures with `--snap <path>` as a value. No commits, no pushes.

## Report

`docs/reports/2026-12-14-snap-state.md`: where the name was silently dropped, what the refusal is, the exit status
and message from the real command, the valid-name test, and one line on why a silent default is worse than a crash
in a capture harness.
