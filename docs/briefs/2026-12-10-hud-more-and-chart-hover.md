# Brief: the two HUD and report controls the audit found missing

## Why

`docs/reports/2026-12-10-battle-screen-audit.md` found two places where the reference has an interaction and the port has decoration. Neither is exotic: both are reachable in an ordinary round.

**F6, the unit-count panel's `+N more`.** `src/battle/hud.rs:70-77` draws it as text when more than `MAX_ROWS` brush types are alive. In the reference it is a button (`1ba73cf.js` `UnitCounts`): `button.count-more`, `click: expanded = !expanded`, whose text is `expanded ? "Show less" : "+N more"` and whose `listed` returns `expanded ? order : order.slice(0, 7)`. Here it carries no handler, no role and no cursor, so with eight or more brush types on the field a player can never see the rest of the panel, for the whole round.

**F7, the report chart's hover.** The plot lost the reference's crosshair and the per-sample readout that follows it. The data is already there: the samples are what the plot draws from.

## Goal

1. Make `+N more` the toggle it is: same key, a real pressable element with the role and cursor the other controls have, flipping an `expanded` flag that decides between the full list and the first `MAX_ROWS`, and a label that reads `Show less` when expanded. It exists on both surfaces the audit names, the editor's counts pill and the battle HUD, so share the one implementation rather than writing it twice.
2. Give the report chart back its crosshair: the nearest sample under the pointer, a vertical line or marker at it, and the readout the reference shows, following the pointer and leaving when it does. Cite the reference lines you worked from; the audit lists where to start.
3. Both must survive the pointer-handler rule that bit us before: a handler that changes state the view reads must not call `Tx::live_only` (`crates/rune/src/el/tx.rs:415`), or the crosshair will be a frame stale and the toggle will not redraw.

## Proof

- `+N more` with eight brush types: click expands to all eight, the label becomes `Show less`, click again collapses to seven plus the label, and the element is a hit target in the matrix the other controls are tested with.
- The crosshair: drive a pointer move over the plot in the headless runtime and assert the marker lands on the nearest sample's x and that the readout text is that sample's; move away and assert both are gone.
- One niced gate (`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh`), exit code and both `test result:` lines.

## Files

`src/battle/hud.rs`, `src/ui/` (the counts pill, the report chart and their tests). Nothing in `src/sim/`, `src/editor/`, `src/run_keys.rs`, `src/app.rs`, `src/battle/` outside `hud.rs`. Do not touch `PARITY.md`.

## Rules

`rg` never `grep`/`find`. One tree, one `target/`, no worktree. No GUI launch, no capture. Never sleep or poll for a build.