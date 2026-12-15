# 2026-12-15 — the slime's squash: one inverse pair versus the bundle's pulse and coil

## Why

`PARITY.md` row 85 records the slime's leap and squash as a divergence with a concrete algebraic claim: "ours folds
pulse and coil into one inverse pair (`y = 1/(1 + vt)`) where the bundle scales both axes by the pulse and coils y by
`(1 - 0.5vt)`" (bundle `c3:18747-18924`, `:24102-24108`, `:26205-26227`). That is a formula-level difference in a
visible animation — a slime that squashes by a different law than the reference's — and unlike the ice sheen it may
be a simple constant-level transcription error rather than a shader limit.

## What to establish

1. **The bundle's deformation.** Read `:24102-24108` and `:26205-26227` (and the leap block at `:18747-18924`): the
   exact expressions for the pulse on x and y, the coil on y, and what drives each (`vt`, hop phase, landing).
   Quote them.
2. **Ours.** Read `effects/squash.rs:27-48`, `visuals/frame.rs:58-89` and `draw.rs:90-91`: the same expressions and
   what feeds them.
3. **The size of the difference.** Evaluate both at 3–4 values of the drive (rest, mid-hop, landing, jelly wobble):
   the x and y scale factors from each formula, and in pixels for a slime at its field radius. Does the difference
   exceed 1 px on either axis, and at which moment?
4. **Verdict.** Either the exact expressions to transcribe (and the files that would change), or the reason ours is
   the same at 1× within measurement (give the pixel deltas). Do not change code in this lane.

## Rules

- **Read-only.** One report; no source edits, no new captures, **no `cargo` and no build** — a PR is in CI. You may
  read existing captures under `docs/research/captures/` and `docs/research/screens/`.
- Do not edit `PARITY.md`; propose row 85's corrected text in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-slime-squash-audit.md`: the bundle's expressions with lines, ours, the evaluated table of
scale factors and pixel deltas, and the verdict with the exact change or the measured reason it does not show.
