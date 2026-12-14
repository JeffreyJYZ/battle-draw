# 2026-12-14 — the trees sit about five points off the team panel

## Why

`docs/reports/2026-12-14-hud-pass.md` finding B, from `1x-team-paused.png`: the bottom-left decorative trees'
nearest trunk ends about **5 pt** above the team counts panel's rounded top corner. Nothing overlaps at
1280×720, but the team panel is taller than the merged one, and the gap is one row away from closing.

The counts panel is bottom-pinned at `PANEL_INSET` 14 pt (row A's findings, already pinned by tests), and the
trees are canvas content drawn by the terrain layer. So this is a margin question between two things that do
not know about each other.

## What to do

1. **State the relationship, then make it true.** Either the panel reserves the corner and the terrain layer
   does not paint there, or the trees' bottom-left extent is guaranteed to stop a stated distance above the
   panel's top edge. Prefer the smaller change; say which you chose and why.
2. If the honest answer is that canvas terrain may always pass under the panel — the panel is opaque and
   drawn over it — then the finding is not a defect and the deliverable is a test that pins the *current*
   relationship (the panel is drawn after the terrain, and no tree is painted over a panel row), not a change.
   Decide with evidence, not preference.

## Proof

- A test at 1280×720 and at the narrowest swept width that either (a) the terrain's painted bottom-left
  extent and the team panel's rect keep a stated margin, or (b) every painted tree pixel outside the panel is
  outside its rect while the panel's own rows are never overdrawn — whichever relationship you chose.
- Drive real builders: the actual terrain layer extents and the actual team panel rect, not constants copied
  into the test.
- A 1× capture of the team-paused scene after a rebuild, with the binary's mtime confirmed newer than your
  sources.

## Rules

- Files you own: the terrain layer's bottom-left extent path (`src/battle/terrain_layer*.rs` for the trees'
  rect, `src/battle/hud/teams.rs` for the panel rect) and a test module. Do **not** touch
  `src/battle/hud/panel.rs` (its worst case is pinned by tests now) or `src/ui/**`.
- 200-line cap with tests counted. `cargo fmt` then `cargo fmt --check` before finishing.
- Judge visuals at 1×; never snap with `target/release/battle-draw` — it hangs instead of writing a file.
- One gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-trees-panel-gate.log`. Report `GATE_EXIT` and
  every `test result:` line. `cargo test` alone is not the gate.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`;
  never wait on a background shell with `sleep`. No commits, no pushes.

## Report

`docs/reports/2026-12-14-trees-panel.md`: the relationship chosen, the extent and rect numbers, the test, the
capture, and whether the five-point gap was a defect or an opaque panel doing its job.
