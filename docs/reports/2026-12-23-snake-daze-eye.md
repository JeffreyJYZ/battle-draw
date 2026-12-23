# Snake daze eye branch

Branch `fix/snake-daze-eye`, HEAD `829547a` (current main content plus sync-order followups), one tree, no worktree. Bundle source `docs/research/assets/c3e6031.pretty.js`.

## Outcome

Implemented the reachable live Snake daze eye branch: at `Motion.daze > 0.2` the Snake keeps its white `eye.disc`, suppresses `eye.pupil` and `eye.glint`, and draws the shader's spinning ink ring and dot at the exact layer coordinates. The `v_pose.z > 0.5` shut line is the dead-snake branch, not daze > 0.5, and this port has no dead-snake renderer, so it is not wired to daze. The brief's daze > 0.5 shut-line premise and the prior report's signature-channel claim are factual errors, recorded below.

## Bundle verification

All shader quotes are on line `:22213` (the DRAW_UNITS fragment shader is one string on that line).

Constants:

- `SNAKE_HEAD_SCALE = 2.3`, `SNAKE_HEAD_AT = vec2(-1.5, 0.0)`, `SNAKE_EYE = 0.27`, `SNAKE_EYE_AT = vec2(0.22, -0.2)`, `SNAKE_SLIM = 0.551`.
- Snake head frame: `float R = max(v_more.y, 1.0); vec2 q = v_local * v_spring.zw / R; vec2 hq = (q - SNAKE_HEAD_AT) / SNAKE_HEAD_SCALE;`, `float dazed = v_pose.w;`.

Eye branch:

```glsl
vec2 e = pu - SNAKE_EYE_AT;
if (v_pose.z > 0.5) {
  paint(hd, sdSegment(e, vec2(-0.22, 0.02), vec2(0.22, 0.02)) - 0.05, INK, aq);
} else {
  inked(hd, sdCircle(e, SNAKE_EYE), vec3(0.98, 0.97, 0.93), inkW * 0.6, aq);
  float white = sdCircle(e, SNAKE_EYE) + inkW * 0.6;
  if (dazed > 0.2) {
    vec2 sq = rot(e, u_time * 6.0);
    paint(hd, max(abs(length(sq) - SNAKE_EYE * 0.5) - 0.04, white), INK, aq);
    paint(hd, max(sdCircle(sq - vec2(SNAKE_EYE * 0.2, 0.0), 0.05), white), INK, aq);
  } else { ... pupil and glint ... }
  ... lid ...
}
```

`dazed > 0.2` occurs exactly twice in the shader (`rg -o 'dazed > 0\.2'` = 2), both in this Snake block: the eye rings and `moodMarks`.

Snake pose texel (`writeSnakeBody`, `:27510-27592`):

- `writeSnake` computes daze `k = Math.max(0, Math.min(1, (u.stun[i] - 0.15) / 0.35))` at `:27316` and calls `writeSnakeBody` with `!1` at `:27334`.
- `writeSnakeBody` zeroes offsets 8..23 (`:27584`), then writes `k[R + 9] = m` (agape, `v_pose.y`), `k[R + 10] = w ? 1 : 0` (dead flag, `v_pose.z`), `k[R + 11] = y` (daze, `v_pose.w`) at `:27586-27588`.
- Live `writeSnake` passes `w = !1` (`:27334`), so live Snake has `v_pose.z = 0` and `v_pose.w = daze`.
- `writeDeadSnakes` passes `w = !0` (`:27505`) and daze `0`, so dead Snake has `v_pose.z = 1` (shut line) and `v_pose.w = 0` (no rings).
- The general unit writer at `:26291-26292` writes `Y[he + 10] = Qt` (daze, `v_pose.z`) and `Y[he + 11] = z.signature` (`v_pose.w`), but Snake returns early at `:25989-25990` before that writer, so `z.signature` is not the Snake head's `v_pose.w`.

`St` for Snake:

- `let St = 0;` at `:24056`; the per-brush chain `:24057-24175` covers Boar, `M`, Roman, Mage, Necromancer, Slime/Frog, Cheetah, Ninja, Archer, Grenadier, Giant, Cavalry, Barrel and Sniper, with no Snake branch. `M` (`:23874-23880`) is Zombie or undead non-Boar/Slime/Alligator/Cheetah; Snake is not in it and cannot be raised (port `raiseable` excludes Snake). So `St` stays 0 for Snake.
- That fact does not block the rings: Snake writes its own pose row with daze in `v_pose.w`, bypassing `z.signature`.

Daze channel in the port:

- `src/sim/snapshot_motion.rs:139-141`: `daze(stun) = clamp((stun - 0.15) / 0.35, 0, 1)`.
- `src/sim/snapshot_rebuild.rs:86`: `daze: super::motion_rows::daze(u.stun)` for every unit.
- `src/visuals/motion_from.rs:52`: `daze: s.daze`; `Motion::daze_turn` uses `daze` at `:28-30`.

Mapping to the production drawn Snake layer space:

- `assets/data/unit-geometry.json` Snake brush 14 layers: `eye.disc` bbox x `[-1.5488, -1.0112]`, y `[-0.4688, 0.0688]`, centre `(-1.28, -0.2)`, radius `0.27`; `eye.pupil` centre `(-1.18, -0.19)`; `eye.glint` centre `(-1.14, -0.27)`.
- `tools/geom/eyes.ts:61-67` records the port draws the head in the shader's `hq` units shifted by `SNAKE_HEAD_AT (-1.5, 0)`: `(-1.28, -0.2) = SNAKE_EYE_AT (0.22, -0.2) + (-1.5, 0)`, `(-1.18, -0.19) = SNAKE_EYE_AT + (0.1, 0.01) + (-1.5, 0)`, `(-1.14, -0.27) = SNAKE_EYE_AT + (0.14, -0.07) + (-1.5, 0)`. The mapping is exact translation by `SNAKE_HEAD_AT`, not a guess.
- Ring: `abs(length(sq) - SNAKE_EYE * 0.5) - 0.04`, so radii `0.095..0.175`, clipped to `white = SNAKE_EYE - inkW * 0.6` (port rim width `eye.disc.ink * ink_weight(body_radius)`).
- Dot: `sq = rot(e, u_time * 6.0)` with `rot(p, a) = (c*x + s*y, -s*x + c*y)`; dot centre in `sq` space is `(SNAKE_EYE * 0.2, 0) = (0.054, 0)`, so in `e` space it is `0.054 * (cos(6t), sin(6t))`, radius `0.05`.
- Shut line exact layer-space geometry, recorded but unreachable: endpoints `EYE_AT + (-0.22, 0.02) = (-1.50, -0.18)` and `EYE_AT + (0.22, 0.02) = (-1.06, -0.18)`, capsule radius `0.05` (full thickness `0.10` body radii), colour `INK (0.114, 0.102, 0.133)`.

## Factual errors flagged

1. Brief, `float dazed = v_pose.w;` is the signature channel: false for the Snake head. For Snake `writeSnakeBody` writes `v_pose.w = daze` (`k[R + 11] = y`, `:27588`, `y = k` from `:27316`); the general writer's `v_pose.w = z.signature` (`:26292`) is bypassed by Snake's `continue` at `:25990`.
2. Brief, "When `Motion.daze > 0.5` for Snake, suppress/replace its normal eye layers ... draw the exact closed ink segment": false. `v_pose.z > 0.5` is the dead flag, set only by `writeDeadSnakes` (`!0` at `:27505`); live `writeSnake` passes `!1` (`:27334`), so live daze never shuts the eye, including daze > 0.5.
3. Brief, "if St stays 0 for Snake, the `dazed > 0.2` ring branch is unreachable in the bundle and only the daze > 0.5 shut-line branch is reachable": `St` does stay 0 for Snake, but the conclusion is wrong. The rings use `v_pose.w`, which Snake sets to daze directly, so the `dazed > 0.2` ring branch is reachable and the shut line is dead-only.
4. Prior report `docs/reports/2026-12-23-remaining-visual-march.md:70-87` claimed the shut line tests published daze `Qt`, the rings test `z.signature`, and the segment "cannot be placed exactly from the layer geometry": all wrong for the Snake head for the reasons above; the layer mapping is exact translation by `SNAKE_HEAD_AT`.

## Production changes and skips

- New `src/visuals/snake_eye.rs` (109 lines): constants `SNAKE_EYE 0.27`, `SNAKE_EYE_AT (0.22, -0.2)`, `SNAKE_HEAD_AT (-1.5, 0)`, `EYE_AT (-1.28, -0.2)`, `RING_R 0.135`, `RING_HALF 0.04`, `DOT_R 0.05`, `DOT_ORBIT 0.054`, `SPIN_RATE 6.0`; `active(brush, m)` is `brush.0 == 14 && m.daze > DAZE_AT (0.2)`; `replaces(tag)` covers `eye.pupil` and `eye.glint`; `draw_eye` draws the ink annulus (outer radius clamped to white, 40-point circles, even-odd hole) and the ink dot at `EYE_AT + DOT_ORBIT * (cos(6t), sin(6t))`, both through `Frame::at` so facing, daze turn and feet transform them with the rest of the unit.
- `src/visuals/draw.rs` (191 lines, +7): computes `snake_dazed`, skips replaced pupil/glint layers, and calls `draw_eye` after the `eye.disc` fill. Calm Snake and all other brushes take no new branch; `eye.disc` itself is unchanged.
- `src/visuals/mod.rs` (+1): registers `mod snake_eye;`.
- `src/visuals/tests/layers.rs` (+2): wires `#[path = "snake_daze.rs"] mod snake_daze;` before `snake_neck`.
- New `src/visuals/tests/snake_daze.rs` (200 lines): four tests driving `draw_unit_pose`/`draw_moved` and reading `Shape` contours:
  - `dazed_snake_replaces_pupil_and_glint_with_ring_and_dot`: calm has 1 white disc, 1 glint, 1 ink pupil; dazed 0.3 has 1 white disc, 0 glint, 2 ink fills (ring with outer/hole loops and dot); asserts exact ring centre `(-1.28, -0.2)`, outer diameter `2 * 0.175 * R`, hole diameter `2 * 0.095 * R`, dot centre `EYE_AT + (0.054, 0)` and diameter `2 * 0.05 * R`, and the dot at `time = PI/9` moved to `0.054 * (cos 2PI/3, sin 2PI/3)`.
  - `snake_calm_and_daze_at_the_threshold_are_byte_identical`: `daze 0.0` and `daze 0.2` `ops` equal `Motion::REST` and debug bytes equal.
  - `snake_daze_above_half_still_draws_rings_not_the_dead_shut_line`: daze 0.5, 0.6 and 1.0 keep the white disc and ring + dot, no glint; proves daze > 0.5 is not the shut line.
  - `other_brushes_do_not_take_the_snake_daze_eye_branch`: `active` false for all brush ids 0..28 except 14; Soldier daze 0.3 still draws its two bean eye rings.
- `PARITY.md` (313 lines): appended a Snake daze eye paragraph with the bundle lines, errors corrected, exact mapping, dead-line coordinates, and remaining pre-existing Snake visual gaps. No row, status count or bucket moves.
- Skipped: dead-snake shut line and `writeDeadSnakes` fade rendering. The port has no dead-snake draw path: `src/battle/field.rs:137-139` draws living units only, `src/battle/effects/ghost.rs:139-140` skips Snake ghosts (bundle `:27212`), and `Motion` has no dead-snake flag. Wiring the shut line to `Motion.daze` would be wrong.

## Fail-on-old evidence

Sequential on the final tree, only `src/visuals/draw.rs` production hook reverted to HEAD (all other files untouched):

- Restored new `src/visuals/draw.rs` sha256 before: `892cb30e542f6fc251ec10268a5e187174301d7d13286e9924761dda47b9a9fd`.
- Old `src/visuals/draw.rs` sha256 after revert: `23924d7a4acf90f64272794ac1d04b999ceec39355b14b91ef72b8c497646714`, identical to `git show HEAD:src/visuals/draw.rs | shasum -a 256` (`23924d7a...`).
- Command: `cargo test --lib snake_daze -- --nocapture` (foreground, raw).
- Exact red output:

```
thread 'visuals::tests::layers::snake_daze::dazed_snake_replaces_pupil_and_glint_with_ring_and_dot' (84335739) panicked at src/visuals/tests/snake_daze.rs:72:5:
assertion `left == right` failed: dazed snake kept its glint
  left: 1
 right: 0
thread 'visuals::tests::layers::snake_daze::snake_daze_above_half_still_draws_rings_not_the_dead_shut_line' (84335742) panicked at src/visuals/tests/snake_daze.rs:169:9:
assertion `left == right` failed: daze 0.5 kept the glint
  left: 1
 right: 0
test result: FAILED. 2 passed; 2 failed; 0 ignored; 0 measured; 1990 filtered out; finished in 0.01s
error: test failed, to rerun pass `--lib`
```

- Restored `src/visuals/draw.rs` sha256 after: `892cb30e542f6fc251ec10268a5e187174301d7d13286e9924761dda47b9a9fd`, byte-identical to before.
- Re-ran `cargo test --lib snake_daze -- --nocapture` green: 4 passed, 0 failed.

## Targeted test, golden and lint results

All commands foreground, raw, no pipes:

- `cargo test --lib snake_daze -- --nocapture`: 4 passed, 0 failed.
- `cargo test --lib visuals::tests::layers`: 180 passed, 0 failed, 3 ignored.
- `cargo test --lib daze`: 15 passed, 0 failed.
- `cargo test --lib draw`: 154 passed, 0 failed, 3 ignored.
- `cargo test --lib battle::field`: 23 passed, 0 failed, 1 ignored.
- `cargo test --lib determinism`: 2 passed, 0 failed.
- `cargo test --lib golden_trajectory -- --nocapture`: `golden trajectory digest ee3634710035aa4f · 40 units · 1200 ticks · done=false · winner=None · macos aarch64`, 1 passed. Golden unchanged.
- `cargo fmt --check`: exit 0, no diff.
- `cargo clippy --all-targets -- -D warnings`: exit 0, zero warnings.

The suite runs above were on the final production bytes (`draw.rs` sha256 `892cb30e...`); the final fail-on-old restore returned the same hash and `snake_daze` was re-run green after it.

## Changed/new files and exact line counts

```
109 src/visuals/snake_eye.rs
200 src/visuals/tests/snake_daze.rs
191 src/visuals/draw.rs
166 src/visuals/mod.rs
112 src/visuals/tests/layers.rs
313 PARITY.md
```

New report: `docs/reports/2026-12-23-snake-daze-eye.md`. Pre-existing dirty `docs/reports/2026-12-14-hud-pass.md` and untracked `crops/` were not touched. No commits, pushes, Cargo/vendor edits, existing report/brief edits, GUI or probes.

## Remaining gaps and blockers

- Dead-snake rendering (`writeDeadSnakes`, `:27480-27508`) is absent from the port; the `v_pose.z > 0.5` shut line is dead-only and stays unreachable until dead snakes are drawn. Its exact coordinates are recorded above.
- Pre-existing Snake eye lid layer (`lid` in `:22213`) is not extracted in `assets/data/unit-geometry.json`, in both calm and dazed branches.
- Snake `moodMarks` `at` offset (`top + vec2(0.0, 2.45)` at `:22213`) and mood 0 are not modelled; the generic `head_offset` returns `[0, 0]` for Snake, so dazed Snake stars are still placed at the bean offset. This was left unchanged to keep this pass to the eye branch.
- Full gate and `scripts/gate.sh` were not run; left for the coordinator.
