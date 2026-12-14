# 2026-12-14 — is the skeleton's rib cage the bundle's, or our approximation?

## Why

`PARITY.md` row 84 records the skeleton rib cage and eye as a divergence citing `visuals/skeleton.rs:22-25`,
`:86-90`, `:103-125` and `draw.rs:141-146` against the bundle's `SKELETON_*` constants at `:22213`. Five rows of
that shape have now been checked and four were wrong about the reference — the Snake and Dragon were matches, the
katana and contact shadow were worse than recorded, and row 101 was mis-cited outright. Row 84 is the next one whose
justification nobody has re-read.

## What to establish

1. **The bundle's skeleton.** Read the `SKELETON_*` constants and the skeleton branch at `c3e6031.pretty.js:22213`:
   the rib count, the rib taper, the cage's width and height, the eye's shape, its colour and its offset. Quote the
   constants with their lines.
2. **Ours.** Read `src/visuals/skeleton.rs` and `src/visuals/draw.rs:141-146` and state the same numbers.
3. **The comparison.** Same rule expressed twice, a deliberate simplification (state which and why it would read the
   same at 1×), or a mismatch — a different rib count, a cage too wide or too tall, an eye in the wrong place or of
   the wrong colour would all show at unit scale.
4. If a mismatch exists: the constant that moves, by how much, and whether it shows at 1280×720.

## Rules

- **Read-only.** One report; no source edits, no captures, **no `cargo` and no build** — another lane is gating and
  editing the same tree.
- Do not edit `PARITY.md`; propose the row's corrected text in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-14-skeleton-audit.md`: the bundle's constants with lines, ours, the comparison, and a verdict
sentence for row 84 — match, deliberate with numbers, or a fix to make.
