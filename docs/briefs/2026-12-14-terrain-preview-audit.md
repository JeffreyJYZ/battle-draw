# 2026-12-14 — is the editor's terrain preview the reference's rule?

## Why

`PARITY.md` row 101 records the editor terrain preview as a divergence: our brush size "follows the field's rule
(stroke width…)" against the bundle's `c3:9427`, `:9539`, `:9704-9712`. That is a row whose justification is a
sentence about our own code plus three bundle line numbers nobody has re-read — the same shape as the Snake, katana,
boots and contact-shadow rows, every one of which turned out to be wrong about the reference when checked.

## What to establish

1. **The bundle's rule.** Read `c3e6031.pretty.js` at `:9427`, `:9539` and `:9704-9712` and state, in constants:
   what size the editor's terrain preview draws relative to the brush size, the stroke spacing and the sample step
   it uses. Quote the lines.
2. **Our rule.** Read `src/editor/canvas.rs:120-190` (the row's citation) and state the same three numbers.
3. **The comparison.** Are they the same rule expressed twice, a deliberate simplification, or a mismatch that
   would show at 1× — e.g. a preview stamp larger than the stroke that lands, so what you see before drawing is not
   what you get?
4. If a mismatch exists, say exactly which constant moves and by how much, and whether the difference is visible in
   the editor at 1280×720 (a preview stamp is a large, clickable object; this one is not subtle).

## Rules

- **Read-only.** One report; no source edits, no captures, **no `cargo` and no build** — another lane is capturing
  from the same tree and a rebuild would change the binary under it.
- Do not edit `PARITY.md`; propose the row's new text in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-14-terrain-preview-audit.md`: the bundle's constants with lines, ours, the comparison, and a
verdict sentence for row 101 — match, deliberate with numbers, or a fix to make.
