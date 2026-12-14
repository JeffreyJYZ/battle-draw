# 2026-12-14 — the trees pass under the panel, and now a test says so

**Provenance:** the lane found the answer and gated it green, but stopped before writing its report; this file is
the coordinator's summary of its change and gate.

## The finding dissolves

`docs/reports/2026-12-14-hud-pass.md` finding B read a five-point gap between the bottom-left trees and the team
panel's top corner as a margin one row away from colliding. It is not: the panel is opaque and drawn after the
canvas, so terrain behind it is covered by design. A tree that ended *below* the panel's top edge would be hidden
by the panel's fill, not drawn over it.

## What the lane changed

Nothing in the app. Its production diff is two lines — the `#[cfg(test)]` registration of a new test module in
`src/battle/hud/teams.rs`. The test, `trees_stop_above_the_team_panel_or_pass_under_it`, builds a real terrain
layer with a tree prop at `(200, 600)` in a 1280×720 field, renders the real team panel, and asserts the painted
tree's bottom extent is at or above the panel's top edge within one point — pinning today's relationship so a
future change that pushed a tree through the panel fails a test instead of only looking slightly odd in a capture.

Both numbers come from the builders: `terrain_tree_extent` reads the painted terrain shape, and the panel rect is
read from the real element tree by its `counts` key.

## Gate

```
GATE_EXIT=0
test result: ok. 1346 passed; 0 failed; 17 ignored
test result: ok.   39 passed; 0 failed; 0 ignored
test result: ok.    0 passed; 0 failed; 0 ignored
```

## What this says about the HUD pass

Three of its four findings (A, B, C) dissolved on inspection: the panel's "15-point shortage" is its documented
inset, the trees' "near collision" is an opaque panel doing its job, and "`Show less` reads as text" is the
reference's own borderless button with a pointer cursor and a press handler.

A coordinator reading stills cannot see a cursor, a press handler, or which layer is on top. That is a real limit
of that pass's method, and it is why the one remaining finding — D, that no scene folds a team panel — is worth
doing: it is the only one that asks for a picture the app cannot currently produce.
