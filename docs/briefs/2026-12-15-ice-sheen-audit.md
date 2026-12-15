# 2026-12-15 — is the ice sheen's 3-alpha banding a choice or a shortcut we can drop?

## Why

`PARITY.md` row 57 records ice shading as a divergence: "sheen banded to 3 alphas at 8 px, separate lake tint, rim not
`smoothstep`", citing `battle/terrain_ice.rs:43-109` and `terrain_ice_sheen.rs:14-72` against the bundle's
`c3:22224` and `:24629-24727`. Banding a smooth shader gradient into three flat alphas and replacing a smoothstep
rim with a hard edge are the kind of approximation that was needed before the renderer had gradients — and this
renderer has `FillGradient`, used elsewhere.

The row is a measurement, not a proof that the approximation is unavoidable. This lane asks whether the gap can be
closed, at least for the parts that show at 1×.

## What to establish

1. **The bundle's ice.** Read `c3:22224` and `:24629-24727`: the sheen's gradient direction and stops, its alpha
   range, its width; the rim's `smoothstep` edges and colour; the lake tint and how it is keyed. Quote the constants
   and lines.
2. **Ours.** Read `terrain_ice.rs` and `terrain_ice_sheen.rs` and state the same three things; note what the
   renderer already supports for gradients (`FillGradient` / `Op::FillGradient` — cite a file that uses it).
3. **What shows at 1×.** A terrain ice patch is a large object; does a 3-step alpha ramp read as bands at 1280×720,
   and does the hard rim differ from a smoothstep edge at that size? If it shows, say where on a capture.
4. **Verdict and smallest change.** Either the exact constants needed to draw the sheen as one gradient and the rim
   with the bundle's smoothstep (how many stops/ops the renderer needs), or the reason the banding is forced (no
   gradient along that axis, gradient quantised, shader-only blend) with the numbers.

## Rules

- **Read-only.** One report; no source edits, no new captures, **no `cargo` and no build** — two PRs are in CI and a
  gate may start beside you. You may read existing captures under `docs/research/captures/` to judge at 1×.
- Do not edit `PARITY.md`; propose row 57's text in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-ice-sheen-audit.md`: the bundle's sheen/rim/tint with lines, ours, what shows at 1×, and the
verdict with the exact change or the forced reason.
