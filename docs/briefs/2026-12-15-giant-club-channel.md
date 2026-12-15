# 2026-12-15 — the Giant's club holds its rest angle mid-swing: what would publishing `v_pose.w` take?

## Why

`PARITY.md` row 87 records the Giant's attacks as differing on one point: "the club holds its rest [angle] ...
`v_pose.w` is never published, so the club holds its rest angle mid-swing" (bundle `c3:22213`, `:21467-21973`,
`:27863-27888`). Every other part of the attack (stomp, swing, hurl, tree carry/hoist, throw) is recorded as
present. A club that stays at its rest angle while the arm swings is a visible animation defect, and the fix might be
as small as publishing a pose channel we already have plumbing for — or it might be impossible at the shared-motion
layer. This lane finds out which.

## What to establish

1. **The bundle's channel.** Read the shader's `v_pose.w` use for the Giant's club (`c3:22213` around the
   `giant_club` branch and `:21467-21973` / `:27863-27888`): what it drives (angle, which point it rotates about,
   its range), what value the sim writes during swing/throw, and at which ticks it is non-rest. Quote lines.
2. **Our pipeline.** Find where `pose.w` would flow: `sim/giant_attack.rs`, `giant_swing.rs`, `snapshot_motion.rs`,
   `visuals/giant_club.rs`. Is there a `pose` vector on the snapshot with a spare `w` component, or is `w` genuinely
   never published? What code would have to write and read it?
3. **The visible size.** During a swing, what angle does the bundle's club reach at its extremes, and how many
   pixels does the club tip move for a Giant at its field radius? Does it show at 1280×720?
4. **Verdict.** Either the exact channel definition and the files/tests to change (a small, specific plan), or the
   reason publishing it is not possible at the snapshot layer, with lines.

## Rules

- **Read-only.** One report; no source edits, no new captures, **no `cargo` and no build** — two PRs are in CI.
  Existing captures under `docs/research/captures/` may be read.
- Do not edit `PARITY.md`; propose row 87's text in the report.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never wait on a background shell with `sleep`.
  No commits, no pushes.

## Report

`docs/reports/2026-12-15-giant-club-channel.md`: the bundle's `v_pose.w` definition and range with lines, our
pipeline's current shape, the pixel sweep of the club tip, and the verdict as a plan or a forced reason.
