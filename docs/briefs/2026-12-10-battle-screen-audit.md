# Brief: audit the battle screen for controls that cannot act

## Why

Two player-visible defects found in the first real session had the same shape, and both were invisible to every existing test: the top bar's pause and sound buttons were drawn live but had no handler at all, and every pointer handler marked the screen stale so the brush ring never rendered. A test asserted the buttons existed and that clicks reached them; nothing asserted that the click did anything a player can see.

That class is worth hunting deliberately across the rest of the app.

## Goal

Audit the battle screen and its chrome the same way, and report what cannot actually act:

1. Every control on the battle screen (HUD, pause pill and its buttons, stats block, team toggles, result card actions, debug panel) — trace its `on_press`/`on_drag`/key handler to the state it changes, then to the element or text the view builds from that state. Name any control whose handler is empty, whose state nothing reads, or whose element is never reachable because a sibling covers it or a `pointer_events` gate excludes it.
2. Every key in `run_keys.rs` against the screen it is claimed for: does the screen check the state that makes the action meaningful (a step key while held, pause while running, escape while a dialog is open)? A key that fires in the wrong state is the same defect wearing a different hat.
3. Any handler that changes state the view reads while calling `Tx::live_only`, which leaves the screen stale (`crates/rune/src/el/tx.rs:415`). Report each with its line.

For each finding give the control or key, its file and line, what a player does, what should happen instead, the bundle line where the reference has the behaviour, and whether it is reachable in normal play.

## Output

One report at `docs/reports/2026-12-10-battle-screen-audit.md`, findings ordered by how a player hits them. No code changes: this is a report, so no test run and no gate are needed. If a finding needs a code change to confirm, say so and stop rather than making it.

## Files

Read anything. Write only that one report file. Two other lanes are editing `src/sim/` and `src/editor/`/`src/ui/` right now; do not touch any source file, `PARITY.md` or `docs/briefs/`.

## Rules

`rg` never `grep`/`find`. No worktree. No GUI launch, no capture. Do not run the test suite or the gate; the tree is being edited by other lanes and a run would be stale by the time it finishes.