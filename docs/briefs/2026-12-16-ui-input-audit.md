# 2026-12-16 — rows 66–78: result animation, input keys, cursor, fonts and determinism claims

## Why

Rows 1–30 audited this session found mismatches hidden in short "match" sentences. Rows 66–78 cover the UI
and input claims not yet read line by line: result-in animation, speed controls, Period step, digit slots/
Backquote, mute persistence, save/load, undo/redo, draw/erase/wheel/C/Tab bindings, erase field sweep,
brush cursor ring, Start pill style, fonts/theme and determinism claims.

## Scope: PARITY rows 66 through 78

Read each row in `PARITY.md`, its cited bundle ranges (`1b`, `c3`, `REPORT.md`) and our cited files,
compare per claim:

- 66 Result-in animation
- 67 Speed controls
- 68 Period steps one tick
- 69 Digit slots and Backquote
- 70 Mute persisted
- 71 Save/load drawing
- 72 Undo/redo strokes (invented, kept by user — confirm the recorded claim is accurate)
- 73 Draw/erase/wheel/C/Tab
- 74 Erase as field sweep
- 75 Brush cursor ring
- 76 Start pill style
- 77 Fonts and theme
- 78 Determinism and 5000x600 (claim says code read, not run — check the test actually reads as claimed)

For each quote the bundle/ours evidence with lines and judge match / documented divergence / unrecorded
mismatch / stale claim. For any mismatch give both values, reachability and behavioural size; for stale
citations or overclaims (e.g. tests that do not assert what the row says) call them out with the exact
line.

## Rules

- Read-only. One report; no source edits, no captures, no cargo/build, no commits/pushes.
- Do not edit PARITY.md; put proposed replacement text and failing assertions in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with
  `sleep`.

## Report

`docs/reports/2026-12-16-ui-input-audit.md`: per row bundle/ours lines, comparison, reachability and
behavioural size for mismatches, verdict and proposed text.
