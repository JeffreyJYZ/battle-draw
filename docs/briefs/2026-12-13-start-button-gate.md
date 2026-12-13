# 2026-12-13 — when is the red START button on screen?

## Why

Two reference screens disagree with our row and with each other, and the answer decides
whether our editor is missing its primary action button:

- `docs/research/screens/06-team-battle.png` — **no units drawn, Team battle toggle off (grey),
  START visible** at the bottom centre.
- `docs/research/screens/05-battle-drawing.png` — **4 Soldiers drawn, Team battle off, no START
  visible** anywhere.

`PARITY.md` row 26 records "Holding gate + red Start pill — match — team mode only", which is
neither of those. A player on the drawing screen cannot see how to begin a battle unless they
know Enter, and the previous report (`docs/reports/2026-12-13-control-inventory.md`) ranked
that as a missing control.

## The question

What exactly gates the start button in the reference? Read the bundle, not the screens:

- `c3e6031.pretty.js` around `:10410-10446` (the gate the row cites) and wherever the button's
  element is created and shown/hidden;
- `1ba73cf.js` for `#start` / `.big-button` and any CSS that hides it (a class, an opacity, a
  `display:none` toggled by a store flag).

Answer precisely:

1. The condition(s) under which the button exists and the conditions under which it is
   visible — unit count, phase, team mode, pointer state, anything else.
2. Why the two screenshots differ; if the bundle cannot explain it, say so plainly rather than
   inventing a reason.
3. What ours does today: where the button is drawn, what gates it, and what a player sees on
   a normal drawing screen with units on it.
4. Whether our behaviour is a defect against the bundle's rule, and if it is, the smallest
   change: which function, which condition, and which test would prove it (driving the real
   view builder, not a re-declared box).

## Rules

- If the bundle's rule is ambiguous, say so and pick nothing — a wrong guess here changes the
  app's primary action.
- **Read-only first.** Write your findings before touching code. If the change is small and
  unambiguous, you may implement it in `src/editor/chrome.rs` and `src/app.rs` only, with a
  test, and say exactly what you changed. Nothing else — not `src/ui/topbar.rs` (another lane
  is editing it), not `src/audio/**`, not `PARITY.md`.
- One gate if you change code, unpiped, to a file: `nice -n 20 env CARGO_BUILD_JOBS=2 bash
  scripts/gate.sh > /tmp/bd-start-gate.log 2>&1`; report `GATE_EXIT` and both `test result:`
  lines. Never pipe a test or gate run, never sleep-wait on a background run.
- Captures: `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle
  --snap-state=drawn` (or a scene you add) — never a plain launch.
- No commits, no pushes.

## Report

`docs/reports/2026-12-13-start-button-gate.md`: the bundle condition with its path and line,
why the screenshots differ, what ours does, what you changed, the test, and the capture.
