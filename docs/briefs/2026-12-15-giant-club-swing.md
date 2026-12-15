# 2026-12-15 — publish the Giant's club swing: windup and smash

## Why

The Giant's club holds its rest angle through the whole swing because `v_pose.w` and the smash arc are not
published — a 52–104 px sweep of the club tip for a 19 px Giant at 1280×720, 7–14% of screen height, and currently
frozen. The audit (`docs/reports/2026-12-15-giant-club-channel.md`) gives the exact channel plan and the bundle
lines:

- wind-up: `clamp01(1 - cooldown/0.6)` in Engage with no active attack, smoothed at 10/s, drives the club from
  rest (`-1.05` tree, `0.5` bare) to `-2.6` overhead;
- smash: `pose.y` (`stance.attack`) drives it from `-2.6` to `0.55`, about the fist `(0.62,-0.8)` → `(0.45,-2.02)`;
- a bare Giant draws no club at all today (`giant_club.rs:129`), which the plan also covers.

`pose.w` alone cannot fix it: the bundle zeroes `w` when the attack starts, so it carries the wind-up only and `y`
carries the smash.

## What to do

1. Implement the plan in the report's section 4: the 0.6 s stance time and `Anim::windup`, the two `SnapMotion`
   fields, the snapshot rebuild, `Motion`, and `giant_club`'s angle/fist/arm plus the bare-club branch.
2. Write the five test targets the report lists: wind-up zero while attacking and rising in the last 0.6 s of
   Engage, stance reaches 0, the animation rows stay index-parallel, the tree club at windup 0 vs 1 and smash
   extremes, and the field copies both channels into `SnapMotion`. Tests drive the production paths, not constants
   copied from them.
3. **A still that shows the swing.** If no existing scene pauses a Giant mid-swing, add the smallest snap scene that
   does (one Giant with a tree in reach, ticked into the swing and paused), register it in both `SNAP_STATE_TABLE`
   and Rune's `AppSpec.scenes` table, and capture it at exactly 1280×720. If an existing scene already shows it,
   use that; if you add one, capture rest vs overhead vs smash so the arc is visible in stills.
4. Update `PARITY` row 87 (both tables) with the audit's text and what is now published; counts script-checked if
   any row changes.

## Proof

- The tests above, the capture verdict at 1× (club overhead and smashed visible, rest unchanged), and the budgets
  untouched.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-club-gate.log`;
  report `GATE_EXIT` and every `test result:` line.

## Rules

- Files you own: the six the report names (`sim/giant_attack.rs`, `giant_swing.rs`/stance, `snapshot_motion.rs`,
  `snapshot_rebuild.rs`, `visuals/giant_club.rs`, `visuals/motion.rs` or wherever `Motion` lives), their test
  modules, `src/demo.rs`/`src/main.rs` only if a scene is added, and `PARITY.md`. Do **not** touch `src/ui/**`,
  `src/editor/**`, terrain code or `src/app_view.rs`.
- 200-line cap with tests counted. Pins re-recorded only with attribution; never relax an assertion.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. Captures with `--snap <path>` as a value, downscaled to 1280×720 before
  judging. No commits, no pushes.

## Report

`docs/reports/2026-12-15-giant-club-swing.md`: the channels implemented, the six files, the tests, the capture
verdict at 1×, budgets and counts.
