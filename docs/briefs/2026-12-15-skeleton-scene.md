# 2026-12-15 — photograph the "Skeleton Boar" result row

## Why

The `Skeleton <base>` naming landed with a unit test on `Report::from_battle`, and the third sweep recorded that
**no snap scene can show it**: `result` and `result-hover` contain only Soldier and Sniper, so a real render of the
new row — its text, width, column fit and order — has never been on screen. A unit test proves the row exists; it does
not prove the card renders `Skeleton Boar` inside its team panel without clipping.

## What to do

1. Add the smallest snap state that ends a round with a risen animal surviving, e.g. Necromancers and Boars on one
   side against something they can beat, ticked with the real sim until the round ends (reuse `run::run_to_result` or
   the `scene_result` pattern), paused on the `Result` screen. Register it in `SNAP_STATE_TABLE` and Rune's
   `AppSpec.scenes` table.
2. A test on that scene: build its report and assert a `Skeleton Boar` row exists (so the scene cannot silently
   stop showing what it is for), and the table/registration tests still pass.
3. Capture `--snap-state=<new>` at exactly 1280×720, crop the team panel(s) at 1×, and judge: does `Skeleton Boar`
   render completely inside its panel, aligned with the other rows, in the right order beside the live `Boar` line (if
   one survives)? Report a defect if the string clips, wraps or sorts wrong; do not fix the report in this lane —
   report it.
4. Update `PARITY` row 22 (or the sweep note) to say the naming is now photographed as well as tested — only if the
   capture reads correctly.

## Proof

- The report test, the capture crops with a verdict, and `cargo fmt` / `cargo fmt --check`.
- One gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-skeleton-scene-gate.log`; report `GATE_EXIT` and every
  `test result:` line.

## Rules

- Files you own: `src/demo.rs`, `src/main.rs`, their test modules, `PARITY.md` row 22 if the capture reads right. Do
  **not** touch `src/ui/result*`, `src/sim/**`, `src/audio/**` or the visuals.
- 200-line cap with tests counted. No commits, no pushes. `rg` not `grep`, `fd` not `find`, `read` not `sed -n`,
  no python3. Never pipe a test run through `tail`; never wait on a background shell with `sleep`. Captures with
  `--snap <path>` as a value, downscaled to 1280×720 before judging.

## Report

`docs/reports/2026-12-15-skeleton-scene.md`: the scene, the test, the crop verdict and the row edit.
