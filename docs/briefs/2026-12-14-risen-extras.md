# 2026-12-14 — do a raised body's ribs, rot and arm match the bundle now that it keeps its body?

## Why

`PARITY.md` row 35 records the risen body's extras — ribs, rot, the risen arm — as a divergence citing
`tools/geom/undead.ts:38-120` and `visuals/draw.rs:112-115` against the bundle's `undead` blocks at `:22213`. That row
was written when every raised corpse became a Zombie body. The raise now keeps eleven kinds' own bodies
(`c3:5741-5786`), and units carry their own `undead` flag, so the question the row was answering has changed under it:
do the extras key off what the bundle keys them off, and do they look right on a body that is not a Zombie?

## What to establish

1. **The bundle's extras.** Read the `undead` blocks at `c3e6031.pretty.js:22213` and list every extra a risen body
   gets — rib cage overlay, rot marks, the raised arm — with the condition each is drawn under (`undead`, `skeleton`,
   the brush, a pose value) and its geometry constants.
2. **Ours.** Read `tools/geom/undead.ts:38-120` and `src/visuals/draw.rs:112-115` and state the same list and the
   conditions, now that `u.undead` exists separately from the brush.
3. **The comparison.** Same rule, a simplification, or a mismatch — in particular: does any extra get applied to the
   wrong bodies after the raise fix (a live Zombie? a kept Boar? a risen humanoid?), and does a kept animal body draw
   the extras the bundle gives a risen animal, no more and no less?
4. If a mismatch exists, name the constant or condition that moves and whether it shows at 1280×720.

## Rules

- **Read-only.** One report; no source edits, no captures, **no `cargo` and no build** — a gate is running in the same
  tree.
- Do not edit `PARITY.md`; propose the row's corrected text in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-14-risen-extras.md`: the bundle's extras and conditions with lines, ours, the comparison, and a
verdict sentence for row 35 — match, deliberate with numbers, or a fix to make.
