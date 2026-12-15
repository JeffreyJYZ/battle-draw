# 2026-12-15 — close the Dragon's leap/kick pose gap (tail 16 px, head 13 px, jaw 9 px)

## Why

The Dragon pose audit measured row 88's "approximated by fills and a bend" and it is not within a pixel or two. At a
Dragon's 19 px field radius, channel-driven at the pose extremes:

1. **Tail sweep (kick, `tail` channel): 16.1 px at mid-kick**, wrong direction. The bundle curls the tip forward/up
   via `(1 - 0.35*T)` shortening and a `-0.9*T*s²` lift; our rigid `-0.5*T` rotation swings it the other way. 0.2 px
   at kick start and end.
2. **Head (leap, `jaws` + `head` channels): up to 13.1 px** at max leap bite. The bundle moves the head chain through
   `n2 = mix((1.45,-2.35),(1.7,-1.95), jaws)` (shader `:1395-1408`) and a `-0.15*jaws` frame rotation plus a head
   translate; our bend omits both. Zero at rest, so all of it is channel-driven.
3. **Jaw corner: 9.0 px** — ours `h = (0.56, 0.02)` against the shader's `(0.9, 0.1)` — plus an opaque fill where
   the shader cuts a see-through hole.

All three are visible in a still because they are channel-driven, not clock-driven. The exact expressions are in
`docs/reports/2026-12-15-dragon-pose-audit.md` sections 1–3.

## What to change

1. Transcribe the bundle's tail curl and the head chain (translate, `n2` mix, `-0.15*jaws` rotation) from the audit
   into whatever draws the pose (`visuals/dragon*.rs`, `dragon_pose.rs`, `snapshot_motion.rs` only if a channel is
   missing). Keep every channel value that already matches.
2. Fix the jaw corner to `(0.9, 0.1)` and cut the jaw with the shader's plane instead of filling it opaque — the hole
   must show the field behind it.
3. Recompute the three gaps after the change; the target is at most a pixel or two at 19 px radius (reproduce the
   audit's measurement in a test, not a hand-computed expectation).
4. A still that shows it: if no scene pauses a Dragon mid-kick or at the leap bite, add the smallest snap scenes that
   do (registered in `SNAP_STATE_TABLE` and `AppSpec.scenes`), and capture at exactly 1280×720 — tail curled forward
   mid-kick, head turned and jaw open at the bite.
5. Rewrite `PARITY` row 88 in both tables with the audit's numbers and what remains (if anything) approximated.

## Proof

- Tests that fail on the old geometry: the mid-kick tail tip within ~2 px of the bundle's curl direction/position,
  the max-bite head within ~2 px, the jaw corner at `(0.9, 0.1)`, and a test that the jaw hole is transparent (an
  even-odd cut or hole in the fill, not an opaque fill over the cut).
- The 1× captures, and the recomputed gap table.
- `cargo fmt` then `cargo fmt --check`; one gate through `scripts/gate.sh`, unpiped, to `/tmp/bd-dragon-pose-gate.log`;
  report `GATE_EXIT` and every `test result:` line. Pins re-recorded only with attribution.

## Rules

- Files you own: `src/visuals/dragon*.rs`, `src/sim/dragon_pose.rs` (or where the pose channels live), their test
  modules, `src/demo.rs`/`src/main.rs` only if scenes are added, and `PARITY.md`. Do **not** touch `src/ui/**`,
  `src/editor/**`, the water modules or `src/app_view.rs`.
- 200-line cap with tests counted.
- `rg` not `grep`, `fd` not `find`, `read` not `sed -n`, no python3. Never pipe a test run through `tail`; never
  wait on a background shell with `sleep`. Captures with `--snap <path>` as a value, downscaled to 1280×720 before
  judging. No commits, no pushes.

## Report

`docs/reports/2026-12-15-dragon-pose-fix.md`: what was transcribed, the gap table before and after, the tests, the
capture verdict, and the updated row.
