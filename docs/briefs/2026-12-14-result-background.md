# 2026-12-14 — does the reference draw the battlefield behind its result card?

## Why

The shadow-scenes pass could not answer one question because the `result` scene has no units: `app_view.rs:22`
renders `Screen::Result` as the result view alone, with nothing behind it. No result-screen screenshot exists in
`docs/research/screens/`, so whether the reference replaces the battlefield or lays the card over the frozen fight
has never been established. If it overlays, every result screen in this port is missing its background; if it
replaces, ours is right and one line of the row should say so.

## What to establish from the bundle

1. **The screen the result is painted on.** Find the result/card code in `c3e6031.pretty.js` (the card is around
   `:9972` per `PARITY` row 95; the screen state machine and the draw loop are elsewhere) and say whether the unit
   draw pass still runs while the card is up, or is skipped, cleared or covered.
2. **What is cleared when the round ends.** Does the code clear `units`, stop drawing them, or keep drawing the
   frozen world? Quote the lines that decide it.
3. **The card's own background.** If the card is opaque over a full-screen scrim, an overlay and a replacement look
   the same at 1× and the distinction does not matter — say so if that is the case, with the card's rect and any
   scrim alpha.

## What to report

- A verdict sentence: **overlay** (we are missing the battlefield behind the card and should draw it), **replacement**
  (ours matches, and row 95 or 101 should record the bundle line), or **indistinguishable** (the card covers the
  screen, so no change and no row edit needed) — with the lines that prove it.
- If it is an overlay, the smallest change that would show it: which screen state should keep drawing the battle,
  and whether the battle must be frozen at its last frame. Do **not** implement it in this lane.

## Rules

- **Read-only.** One report; no source edits, no captures, **no `cargo` and no build** — another lane may be reading
  or building from the same tree.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-14-result-background.md`: the bundle's lines, the verdict, and (if overlay) the smallest
change as a proposal for a later lane.
