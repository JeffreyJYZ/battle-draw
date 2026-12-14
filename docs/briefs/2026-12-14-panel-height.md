# 2026-12-14 — the expanded counts panel has fifteen points and no more

## Why

`docs/reports/2026-12-14-hud-pass.md` finding A, read at 1× from
`docs/research/captures/2026-12-14/1x-counts-eight-expanded.png`: with eight rows and `Show less` the panel's
bottom edge lands about **15 pt from the viewport bottom**. It fits at 1280×720 with nothing to spare, so one
more brush per side — or a longer localisation — clips it.

The panel is bottom-pinned, so the failure mode is gradual: today it fits, tomorrow a ninth row disappears
below the edge and nothing in the app says so.

## What to do

1. **Give the panel a stated maximum height** and make the fold carry the rows that exceed it, using the fold
   that already exists rather than a second mechanism. `MAX_ROWS` is the current lever; decide whether the
   maximum is expressed in rows, in points, or in both, and say which and why.
2. **Prove the worst case fits**: the largest row count the app can actually reach — every brush in the
   largest category, and the union of both teams in team mode — must keep the panel's top edge inside the
   viewport with a stated minimum margin, and no row may be clipped.
3. Do not shrink type, padding or row height to make it fit; the panel's legibility at 1× is the thing this
   is protecting.

## Proof

- A test that builds the panel with the largest reachable row count at 1280×720 and asserts: top edge ≥ a
  stated margin from the viewport top, bottom edge ≥ a stated margin from the bottom, every row's rect inside
  the panel, and the fold present. Drive the real builder.
- A second case at the narrowest viewport width the layout sweeps cover, since height and width interact
  through the fold's own width.
- A capture at 1× of the expanded worst case after a rebuild, with the binary's mtime confirmed newer than
  your sources.

## Rules

- Files you own: `src/battle/hud/panel.rs`, `src/battle/hud/row.rs` if the fold's accounting lives there, and
  their tests. Do **not** touch `src/battle/hud/teams.rs` (finding B's lane needs it) or `src/ui/**`.
- 200-line cap with tests counted. `cargo fmt` then `cargo fmt --check` before you finish.
- Judge visuals at 1×, and never snap with `target/release/battle-draw` — it hangs instead of writing a file.
- One gate, unpiped, to `/tmp/bd-panel-height-gate.log`. Report `GATE_EXIT` and every `test result:` line.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`;
  never wait on a background shell with `sleep`. No commits, no pushes.

## Report

`docs/reports/2026-12-14-panel-height.md`: the maximum you chose and how it is expressed, the worst-case
counts it must hold, both tests, the capture, and whether anything about the fold's behaviour changed.
