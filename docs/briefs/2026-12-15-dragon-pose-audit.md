# 2026-12-15 — how far off is the Dragon's leap/kick drawn pose?

## Why

`PARITY.md` row 88 records the Dragon's leap and kick pose as differing "by the rule": all five `at()` channels are
drawn from the same values, but the shader's jaw cut and its rebuilt tail/head chain are "approximated by fills and
a bend" (`sim/dragon.rs:34-83`, `dragon_leap.rs:38-115`, `dragon_kick.rs:54-162`, `dragon_landing.rs:37-110`,
`dragon_pose.rs:23-64`, `visuals/dragon.rs:100-133`, `dragon_wing.rs:137-174`, `dragon_jaw.rs:50-114`,
`dragon_warp.rs:21-114`, `dragon_beat.rs:34-60` against `c3:1555-2069`, `:2035-2070`, `:22213`). "Approximated by
fills and a bend" is an adjective, not a measurement — the Giant-club row carried one similar sentence and hid a
52–104 px missing swing. This lane measures the Dragon's approximation the same way.

## What to establish

1. **The bundle's leap/kick pose.** Read the shader's jaw cut, tail rebuild and head chain under the leap/kick
   channels (`c3:1555-2069`, `:2035-2070`, `:22213`): what geometry is clipped, what is rebuilt and from what, the
   chain's segment count and angles, and the jaw cut's plane. Quote constants.
2. **Ours.** Read the cited visual modules and state what our fills and bend actually draw for the same pose.
3. **The difference in pixels.** Pick the pose at its extreme (mid-kick or the leap's top): for a Dragon at its
   field radius, how far apart are the bundle's tail tip, head position and jaw opening from ours? Does any exceed
   1 px, and at which phase does the gap peak?
4. **Verdict.** Either a concrete defect worth fixing (what geometry is wrong, on which channels) or the number that
   shows the approximation is within a pixel or two at 1× — with what a still can and cannot show (motion).

## Rules

- **Read-only.** One report; no source edits, no new captures, **no `cargo` and no build** — a gate is running and a
  PR may be in CI. Existing captures under `docs/research/captures/` may be read.
- Do not edit `PARITY.md`; propose row 88's text in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-dragon-pose-audit.md`: the bundle's cut/rebuild with lines, ours, the pixel gap at the
pose extremes, and the verdict.
