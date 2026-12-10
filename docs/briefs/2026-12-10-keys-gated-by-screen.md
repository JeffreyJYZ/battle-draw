# Brief: keys act on a screen the player cannot see

## Why

The audit at `docs/reports/2026-12-10-battle-screen-audit.md` found that the keyboard runs the full editor chain while a battle is on screen, and one of those keys is destructive.

`C` on the battle screen and on the result card clears `editor.drawing`, which is hidden behind the field. Nothing visible happens, so the player has no reason to stop pressing it. The next Rematch then builds a battle from an empty drawing, which can never be won or lost: both sides field nothing, `check_win` needs a side to have fielded (`battle_watch.rs:44`), so the round never ends. It is the stall bug reached through the back door, and the player caused it without seeing a thing.

The reference gates the chain on the round's own state: with a report open, only Escape does anything (`1ba73cf.js`, the `this.report` check around the key handler). Everything else is inert until the player leaves the card.

## Goal

1. Every key that edits the drawing is gated on the editor being the screen the player is looking at, and on no battle and no result card being in front of it. `C`, undo/redo, brush change, tab change, erase toggle: if the player cannot see the canvas, the canvas must not change. Say what each key does now and after, in the report.
2. The result card gates the whole chain except Escape, as the bundle does. Name the reference line you used.
3. A paused battle must not leak the `PAUSED` pill onto the editor after the player leaves it (`docs/reports/2026-12-10-battle-screen-audit.md` names the state).
4. The held-field eraser shows no ring: the cursor exists and is written, but the held field draws no ring from it. Either draw it there or drop the state so the next reader is not misled. You choose, and say why.

## Proof

- A test per gate: the key pressed in the screen it is not for leaves the drawing and the battle unchanged, and the same key in the editor still acts. Drive it through the same `dev` harness the key tests use, not by calling the handler directly.
- A test that presses `C` during a battle and on the result card, then rematches, and asserts the round can end.
- `battles_terminate` unchanged, and one niced gate: `nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh`, exit code plus both `test result:` lines.

## Files

`src/run_keys.rs`, `src/run.rs`, `src/app.rs`, `src/battle/`, `src/editor/`, your own test files. Leave `src/sim/` alone: another lane holds uncommitted work there. Do not touch `PARITY.md`.

## Rules

`rg` never `grep`/`find`. One tree, one `target/`, no worktree. No GUI launch. Never sleep or poll for a build.