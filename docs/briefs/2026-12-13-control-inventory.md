# 2026-12-13 — every action the player can take needs a visible control

## Why

The rule is now: any action a player can trigger gets a visible button, and a hotkey is an
extra rather than the only way in. Identifying every such action in this app is the first
step, because a control that is missing is invisible in a way a broken one is not — nobody
files a bug for a button that was never drawn.

This lane answers "what can the player do, and how do they find it" and writes it down.
**Read-only: no source edits.**

## What to enumerate

1. **Every key the app handles**, from the key handler (`src/run*`, `src/keys*`,
   `src/app*.rs`, the editor and battle modules). For each: the action, the screen it is live
   on, and whether a visible control can do the same thing today.
2. **Every mouse action** the canvas and chrome support that a key also does, and any that no
   control exposes.
3. For each action with no visible control, say what the reference site does, because an
   action the reference does not have is one of ours (undo/redo are invented per `PARITY.md`
   row 72) and its control is a deliberate addition rather than a parity fix.
4. Group the findings by screen — editor, drawing, running battle, result — and rank each
   missing control by how likely a player is to need it without being told the key.

## Deliverable

`docs/reports/2026-12-13-control-inventory.md`: a table of action / key / screen / visible
control today / reference behaviour, then a ranked list of what is missing, and for the top
few a sketch of where the control could live without breaking the reference's layout (the
top-right icon strip already holds pen, eraser, pause and speaker; the bottom-right holds the
Team battle toggle).

Name the files each control would touch, and any place a control would need a new scene name
so it can be captured.

## Rules

- **Read-only.** No edits, no commits, no builds, no GUI.
- Do not touch `PARITY.md`, `src/ui/topbar.rs` (another lane is editing it) or any other
  report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3.
