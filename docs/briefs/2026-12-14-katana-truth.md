# 2026-12-14 — is the katana's weight divergence real, or was it unmeasured?

## Why

`PARITY.md` row 118 records the katana as heavier than the reference: "steel core 0.60 px, guard 3.37 px across" for
the bundle, against ours at 0.12 half-width (1.60 px painted) and a 4.40 px guard, taken deliberately so the sword
reads at 1280×720. The Snake row carried the same shape of claim until it was checked and turned out to be wrong
about the reference's own behaviour — so this one is due the same treatment before it stays in the table.

## What to establish from the bundle

Read the katana's shape branch in `c3e6031.pretty.js` — the weapon painted for the Ninja (the `beanWeapon` shape 46
region; `NINJA_GRIP` is its grip colour) — and answer with lines:

1. **What is the blade's half-width in body radii** in the bundle's own geometry, and what does that become in
   pixels at a Ninja's unit radius (8.63 px)?
2. **What is the guard's extent across the blade** in the bundle, in radii and in pixels?
3. Are either of those terms driven by a pose or a scale that changes what a resting unit shows?

## What to decide

- If the bundle's blade really is sub-pixel at unit scale, row 118's number is correct and the divergence stands —
  but rewrite it with the exact constant and line rather than the phrase "0.60 px steel core", so the next reader
  can check it in one look.
- If our painted width is **not** heavier — or the reference is not as thin as recorded — correct the row and say
  what the real comparison is.
- Do not change the geometry in this lane. This is a measurement and a correction to the record.

## Proof

- The bundle's constants with their lines, converted to pixels at the Ninja's radius, and our painted widths
  measured from the built shape (a test that prints or asserts them is fine, and may stay as a pin).
- A verdict sentence for row 118: keep the divergence with better numbers, or replace it with the truth.

## Rules

- Files you own: `PARITY.md` row 118's text, and a test that pins the measured widths if you add one. Do **not**
  touch `tools/geom/**` or any drawing code.
- `cargo fmt` then `cargo fmt --check` before finishing if you touch Rust.
- One gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-katana-truth-gate.log`, only if you change Rust. Report
  `GATE_EXIT` and every `test result:` line.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. No commits, no pushes.

## Report

`docs/reports/2026-12-14-katana-truth.md`: the bundle's constants and lines, the pixel conversions, our measured
widths, and the verdict on row 118.
