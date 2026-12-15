# 2026-12-15 — what exactly does the water shading differ by, and does any of it show at 1×?

## Why

`PARITY.md` row 56 records water shading and ripples as differing, citing `battle/terrain_water.rs:37-47`,
`terrain_water_taint.rs:39-78`, `sim/water_taint.rs:28-54`, `sim/water_life.rs:1-110`, `sim/terrain_peel.rs:16-32`
and more against `c3:…`. The ice row (57) was audited the same way and turned out to be a shader limit with numbers;
the water row may hold the same kind of answer, or it may hide a real mismatch the way the shadow and preview rows did.

## What to establish

1. **The bundle's water.** Read the water shader and its sim producers: the fill colours and their mix, the ripple
   law (spawn rate, speed, lifetime, fade), the taint/peel rules, and any edge treatment (shore, wave crest). Quote
   constants with lines.
2. **Ours.** Read the cited files and state the same list with our constants.
3. **The comparison.** For each part (base fill, ripple amplitude and cadence, taint colour and decay, peel), say
   match, deliberate simplification, or mismatch. Where a value differs, give both numbers and the pixel size for a
   water cell or ripple at 1280×720.
4. **What shows at 1×.** Read existing water captures under `docs/research/captures/` and say which of the differing
   parts can be seen there, and which are sub-pixel or motion-only.
5. **Verdict.** A concrete fixable mismatch with the exact constants, or the shader-limit reason each difference
   stands, with numbers.

## Rules

- **Read-only.** One report; no source edits, no new captures, **no `cargo` and no build** — a PR is in CI.
- Do not edit `PARITY.md`; propose row 56's text in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-water-shading-audit.md`: bundle constants with lines, ours, the per-part comparison and
pixel sizes, what shows at 1×, and the verdict.
