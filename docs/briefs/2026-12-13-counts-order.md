# 2026-12-13 — the counts panel must not reorder itself mid-battle

## Why

`docs/reports/2026-12-13-battle-screens-look.md` item 5: the panel sorts rows by descending count
(`src/battle/hud.rs:61`), so the order is `Soldier`-first at 28/18 and `Sniper`-first at 11/10.
Both numbers are right; the rows **swap places while the battle runs**, and a player watching
their sniper count is now reading the wrong line for a moment.

A readout whose layout moves under the eye is a readout you stop trusting.

## What to do

Give the panel a stable order that does not depend on live counts. Prefer the order the units
entered the drawing (first appearance in the round's strength list), falling back to brush id so
the order is total and deterministic. Do not sort by count at any point.

If the reference sorts by count, say so — this is a case where the playable version wins, and the
divergence gets recorded in the report rather than in `PARITY.md`.

## Proof

- A test that builds a panel where the two counts cross (e.g. 28/18 then 18/28) and asserts the
  row order is identical in both, and that it matches first-appearance order.
- A test that the numbers keep tracking their own brush through that change.

## Rules

- Files you own: `src/battle/hud.rs` and a test module. Nothing else.
- Do **not** run a gate: several lanes share this tree and a gate measures all of them at once.
  Report the diff and the test names; the coordinator gates the combined tree once.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. No commits, no pushes.

## Report

`docs/reports/2026-12-13-counts-order.md`: the order you chose and why, what the reference does, the
tests, and any place the panel still changes shape.
