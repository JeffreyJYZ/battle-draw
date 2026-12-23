# Snake eye lid and dead-snake assessment

Branch `fix/snake-lid-dead`, HEAD `482065a` plus working-tree changes. One tree, no worktree. Bundle `docs/research/assets/c3e6031.pretty.js`; every cited line was re-read this session.

## Outcome

- **Implemented the exact Snake heavy eye lid** (`c3:22213`, `v_shape == 41`) in a new `src/visuals/snake_lid.rs` (144 lines): exact ellipse/line region intersected with the shader's `upper` skull and hinge clip, traced to a 64-point outline, INK rim under the `base * SNAKE_DARK` fill, drawn after the white disc and pupil/glint (or daze ring/dot) and before `moodMarks`, for both calm and dazed Snake.
- **Corrected the Snake ghost predicate** (`src/battle/effects/ghost.rs`): `d.shape[s] !== j.c.Snake` (`c3:27211`, with `writeBody` called at `:27212`) gates only the generic corpse body, not the ghost sprite written at `:27220-27245`. Snake now gets the same ghost sprite as other shapes.
- **Did not add dead-snake body rendering** (`writeDeadSnakes`, `:27480-27508`). Exact dead-snake rendering is not bounded: the port has no Snake trail body state (`SnakeBodies`, `:21256-21309`), while `writeDeadSnakes` relies on `body.sample`/`snakeNeck` (`:27422-27479`) to redraw the recorded body path at death. The port keeps its pre-existing generic corpse renderer for Snake (`body::draw`) even though the bundle excludes Snake from `writeBody`; this is recorded as remaining divergence, with no invented partial dead-snake body state.

## Bundle facts verified

### Eye lid (`c3e6031.pretty.js:22213`)

Inside the `v_shape == 41` head branch, after the open-eye disc and after the `dazed > 0.2` / calm pupil branches:

```glsl
float lid = max(sdEllipse(e - vec2(0.0, -0.22), vec2(0.34, 0.15)), e.y + 0.2 - 0.12 * e.x);
inked(hd, max(lid, upper), base * SNAKE_DARK, inkW * 0.5, aq);
```

- `e = pu - SNAKE_EYE_AT`; for calm/rest `upA = 0`, `pu = hq`; the port draws head layers as `layer = hq + SNAKE_HEAD_AT`, so `e = layer - EYE_AT` with `EYE_AT = SNAKE_EYE_AT + SNAKE_HEAD_AT = (-1.28, -0.2)`.
- Constants (`:22213`): `SNAKE_DARK = 0.55`, `SNAKE_INK = 0.65`, `SNAKE_SLIM = 0.551`, `SNAKE_HEAD_SCALE = 2.3`, `SNAKE_HINGE = (-0.22, 0.08)`, `SNAKE_EYE_AT = (0.22, -0.2)`, `SNAKE_HEAD_AT = (-1.5, 0)`, `SNAKE_EYE = 0.27`.
- `upper = max(snakeSkull(pu), min(pu.x - SNAKE_HINGE.x, pu.y - SNAKE_HINGE.y))`, with `snakeSkull(p) = smin(sdEllipse(p - (-0.08, 0), (0.8, 0.56)), sdEllipse(p - (0.52, 0.07), (0.6, 0.4)), 0.22)`.
- `inkW = 0.17 * SNAKE_INK * u_inkRadius / (R * SNAKE_HEAD_SCALE)`; the lid passes `inkW * 0.5`. `base = v_color.rgb`; fill colour is `base * SNAKE_DARK`; rim is `rim(base * SNAKE_DARK)` = `INK` under the shipped outline style 0.
- The lid's ellipse/line/skull intersection is nonempty and the skull clip really bites: e.g. `(-1.06, -0.54)` is inside the lid ellipse and line half-plane but outside `snakeSkull`, while `(-1.28, -0.52)` is outside the skull too. The hinge plane never binds inside the lid region: all lid points have `p.x >= -1.62`, so `pu.x - SNAKE_HINGE.x = p.x + 1.72 >= 0.10 > 0`, and `p.y <= -0.27`, so `pu.y - SNAKE_HINGE.y = p.y - 0.08 < 0`; the minimum is always the y term.
- Paint order in the shader is eye disc, pupil/glint (or daze ring/dot), then lid; `moodMarks` is later in the same block. The port draws the lid after all Snake layers and before `moodMarks::draw`.

### Dead snakes and ghosts

- Snake death: `onDeath` calls `t.snakes.died(u, i, t.time)` when `0 === u.eaten[i]` (`:20862`). `died` snapshots the live body (`copyFrom(b)`), `x`, `y`, `girth = u.radius[i]`, `role`, `time = death` into a 32-entry FIFO (`:21291-21305`; `dead.length >= 32 ? this.dead.shift() : {...}`).
- `writeDeadSnakes` (`:27480-27508`): for each dead entry at render time `o = t.time + e*h.a`, elapsed `t = o - e.time`, skip if `t < 0 || t >= Zt` (`Zt = 1.1`, `:25037`), fade `r = min(1, (Zt - t) / Jt)` (`Jt = 0.35`, `:25038`), role colour `St.b[e.role % St.b.length]`, `h = Rn(mix(l, He(l), 0.3), r)` (`He` at `:25147-25159`, `Rn` at `:28222-28228`), girth `d = e.girth * ae` (`ae = 0.551`, `:25057`), facing from `cos(snakeHeading(e.body, e.x, e.y, d)) >= 0 ? 1 : -1`, then `writeSnakeBody(e.body, e.x, e.y, d, h, 0, e.time, n, f, 0, 0, 0, 0, !0)` (`:27491-27506`). The `!0` dead flag is written as `k[R+10] = w ? 1 : 0` (`v_pose.z`, `:27587`), selecting the shader's shut-eye line (`if (v_pose.z > 0.5) ...`, `:22213`); other dead args are agape/tongue/daze 0 and flash 0. No generic `writeBody` topple, no water options argument.
- `writeSnakeBody` head writes live/dead/daze channels at `:27584-27592`: `k[R+9] = m` (agape), `k[R+10] = dead ? 1 : 0`, `k[R+11] = y` (daze); live `writeSnake` passes `!1` (`:27334`), dead passes `!0` (`:27505`).
- `writeGhosts` (`:27198-27247`): the `d.shape[s] !== j.c.Snake` check at `:27211` is one conjunct of the `writeBody(...)` expression (`:27212-27219`). The ghost sprite block below (`:27220-27245`) draws for every pool entry inside `y = h - 0.35`, `0 <= y <= 1.2`, with no Snake exclusion; death entries are added to `t.ghosts` for non-prop, non-skeleton, non-eaten deaths (`:6652-6683`), so Snake deaths do get the ghost sprite.
- Draw order: `Z = this.writeGhosts(t, e, Z); Z = this.writeDeadSnakes(t, e, Z)` at `:26482-26483`, before sorting instances and blasts.

### Geometry and production hooks

- Brush 14 (`assets/data/unit-geometry.json`) layers: `body`, `skeleton`, `eye.disc` (centre `(-1.28,-0.2)`, radius `0.27`, ink `0.0524`), `eye.pupil`, `eye.glint`, `skeleton.rim`; no lid layer exists, and no Snake trail body state exists in `src/sim`/`src/visuals` (`unit-geometry` supplies a static Snake silhouette).
- Production Snake drawing (`src/visuals/draw.rs`) walks these static layers in order; `snake_eye::draw_eye` already replaces pupil/glint with ring/dot when `daze > 0.2`.
- Production death lifecycle: `effects::spawn::deaths` (`src/battle/effects/spawn.rs:106-141`) creates a `Pop` for every non-raised death including Snake; `effects::draw::paint_death` (`src/battle/effects/draw.rs:141-161`) paints a generic `body::pose/draw` silhouette for every brush, then gates the ghost sprite on `ghost::is_ghostable(pop.brush)`.

## Production changes

- **`src/visuals/snake_lid.rs` (new, 144 lines)**:
  - Constants: `SNAKE_DARK = 0.55`, `SNAKE_INK = 0.65`, `SNAKE_SLIM = 0.551`, `SNAKE_HEAD_SCALE = 2.3`, `HEAD_INK = 0.17 * SNAKE_INK / (SNAKE_SLIM * SNAKE_HEAD_SCALE)` = `0.08719...`, `LID_INK = 0.5 * HEAD_INK` = `0.04359...`, `LID_AT = (0.0, -0.22)`, `LID_R = (0.34, 0.15)`, `SNAKE_HINGE = (-0.22, 0.08)`, reused `EYE_AT`/`SNAKE_HEAD_AT` from `snake_eye.rs`.
  - `snake_skull(pu)` implements the exact two-ellipse `smin(..., 0.22)` SDF (`sd_ellipse` uses the shader's cheap `k0*(k0-1)/k1` formula, with a finite centre limit).
  - `lid_sdf(p)` implements `max(max(sdEllipse(e - (0,-0.22), (0.34,0.15)), e.y + 0.2 - 0.12*e.x), upper)` in the drawn Snake layer frame (`e = p - EYE_AT`, `pu = p - SNAKE_HEAD_AT`).
  - `lid_outline()` traces the boundary once by 28-step radial bisection from the interior point `(-1.33, -0.44)` at 64 rays; all tested boundary vertices satisfy `|lid_sdf| < 1e-4` (test asserts this). The outline is then mapped through `Frame::at`, so facing mirror, duck, hit squash, Slime/pivot shear paths where applicable and unit turn agree with the rest of the unit.
  - `draw(shape, f, base)` strokes the INK rim at `rim_points(LID_INK, f.body_radius())` (when >= `MIN_INK_PX`) and fills with `base * SNAKE_DARK` using `FillRule::EvenOdd`.
  - No clipping approximation gap: the exact ellipse, sloping line half-plane and skull smooth-union region are all represented; the hinge plane is included in the SDF and verified inert over the lid. The contour is a 64-point polygonal approximation of the exact SDF boundary, matching the port's existing `daze_star`/`mood_marks` outline-tracing convention.
- **`src/visuals/draw.rs` (196 lines, +5)**: after the Snake layer loop (so after pupil/glint or the daze ring/dot) and before `moodMarks`, calls `snake_lid::draw(shape, &f, body)` only for `BrushId(14)`; all other brushes and the existing eye layer loop are unchanged.
- **`src/visuals/mod.rs` (167 lines, +1)**: registers `mod snake_lid;`.
- **`src/visuals/tests/snake_lid.rs` (new, 197 lines)**: three tests driving `draw_moved`/`draw_unit_pose` and reading the built `Shape`:
  - `calm_and_dazed_snake_draw_the_exact_lid_in_shader_order`: calm draw has one lid fill (64-point closed loop) at `base * SNAKE_DARK = (0.275,0.275,0.275)` with an INK rim stroke immediately before the fill at `rim_points(LID_INK, R)`; verifies disc < pupil < glint < lid fill; verifies three interior formula points are inside; verifies the skull-clipped `(-1.06,-0.54)`, line-clipped `(-1.28,-0.36)` and ellipse-outside `(-0.90,-0.45)` are outside; asserts every outline vertex has `|lid_sdf| < 1e-4`; bounds are `0.64R..0.67R` wide and `0.17R..0.20R` tall; dazed draw has the identical 64-point lid loop, its 2 ink fills (ring/dot) are before the lid fill, and the same rim/ink checks pass.
  - `lid_follows_mirror_duck_squash_and_turn_and_skips_other_brushes`: facing `PI` mirrors the lid contour about `AT.x`; `duck = 0.4`, `squash_a = 0.2`, `lean = 0.3` applies `Frame::at` to every outline point exactly (including the daze/lean turn); Soldier (0), Sniper (2), Zombie (16), and Necromancer (45) draw no lid fill.
  - `lid_constants_and_skin_tint_are_the_shader_formula`: pins `SNAKE_DARK = 0.55`, `HEAD_INK = 0.17*0.65/(0.551*2.3)`, `LID_INK = 0.5*HEAD_INK`, and that custom tint `(0.8,0.4,0.2)` produces `(0.44,0.22,0.11)`.
- **`src/visuals/tests/layers.rs` (116 lines, +2)**: wires `mod snake_lid;` before `snake_neck`.
- **`src/battle/effects/ghost.rs` (142 lines, +1 net)**: `is_ghostable(brush)` now returns `brush < 64`; comment cites `:27211-27212` as gating only `writeBody`, and `:27220-27246` as the unconditional ghost sprite.
- **`src/battle/effects/draw.rs` (162 lines, +0 net)**: comment corrected: `:27212` gates only `writeBody`, not the ghost sprite; no behavioural edit.
- **`src/battle/effects/headgear_tests.rs` (125 lines, +5)**: `a_snake_leaves_no_ghost` replaced by `a_snake_leaves_its_ghost_like_any_other_shape` (asserts `is_ghostable(14)` true, soldier/necromancer true, 64 false).
- **`PARITY.md` (316 lines, appended one paragraph)**: records the lid port, ghost correction, exact formulas and the unbounded dead-snake trail gap; no row, status count or bucket moves.

## Dead-snake boundedness evidence (skipped)

Exact `writeDeadSnakes` cannot be wired into the existing field/snapshot/effects systems without adding a new Snake trail subsystem. Evidence:

1. `writeDeadSnakes` calls `writeSnakeBody`, which first calls `snakeNeck(body, ...)` (`:27516-27517`); `snakeNeck` calls `body.sample(...)` (`:27424`) and emits one quad per sampled path point with segment tapers, meal bulges and blend parameters (`:27422-27479`, `:27519-27565`).
2. The recorded input `t.snakes.dead` is a FIFO of `SnakeBodies` objects (`:21256-21309`), each carrying 640-odd point rings (`xs`/`ys`, head/count/length, `mealAt`/`mealSize`, `travelled`, `weave`, `sidle`) copied from the live unit's trail at death. Live trail movement (`layOut`/`track` calls at `:20850`, `:20854`, `:20985`, `:21017`, `:21040`) and `SnakeBodies` have no counterpart in `src/sim`; the port's Snake is drawn from the static `unit-geometry.json` loops.
3. The port's only dead-body path is the generic `effects/body.rs` topple: `body::pose` treats Snake as an upright body (not in `BEAST_BRUSHES`) and `body::draw` fills the static `silhouette(BrushId(14))` with the unit tint for `0..1.1 s`. The bundle explicitly excludes Snake from `writeBody` (`d.shape[s] !== j.c.Snake`, `:27211`) and uses `writeDeadSnakes` instead, with role-colour fade `r` and no topple/meat factor.
4. Therefore exact dead-snake rendering would require: live trail state and per-tick tracking/sampling, dead FIFO lifecycle, role colour/mix/fade, dead shut-eye state through `writeSnakeBody`/the shader, and Snapshot/Effects plumbing for the trail. That is broad and not bounded to the existing effects fixes; adding a fake static dead-Snake overlay was not done.

Remaining divergence precisely: Snakes still receive the generic `writeBody` topple silhouette from `effects/body.rs`/`effects/draw.rs` (wrong shape/pose/colour fade relative to `writeDeadSnakes`, and the dead shut line remains unreachable); no `writeDeadSnakes` body, no `SnakeBodies` path/meal state, no 32-entry dead FIFO. Ghost sprite is now matched.

## Factual errors flagged in prior reports / brief

1. **Prior `docs/reports/2026-12-23-snake-daze-eye.md:7,84` and `src/battle/effects/ghost.rs:137-140`**: claimed the bundle skips Snake ghosts at `:27212`. False: `d.shape[s] !== j.c.Snake` (`:27211`) gates only `writeBody` (`:27212-27219`), not the ghost sprite (`:27220-27245`); death entries are added for Snake at `:6657-6669`. Code/test/comment corrected.
2. **Prior `docs/reports/2026-12-23-snake-daze-eye.md:84` and `PARITY.md` Snake note**: "the port has no dead-body renderer at all/no dead-snake draw path" is imprecise. The port does have a generic dead-body renderer (`src/battle/effects/body.rs:58-161`), and it does draw Snake through it; what is absent is exact `writeDeadSnakes`/recorded trail state.
3. **Brief item 2 premise** ("if the port has no dead-body renderer at all ..."): false for the same reason; assessment above accounts for the existing generic corpse renderer and its divergence from `:27211`.
4. **Head/layer frame for lid**: `layer = e + (-1.28, -0.2)` holds for calm/rest (`upA = 0`, `pu = hq`, `layer = hq + SNAKE_HEAD_AT`). Under agape, the shader rotates `pu = SNAKE_HINGE + rot(hq - SNAKE_HINGE, -upA)` (`:22213`), while production's `Pose::Agape` geometry leaves eye layers at the rest coordinates (`tools/geom/poses.ts:117-124` only splits/rotates jaw.upper/jaw.lower). The lid is therefore drawn in the same existing production eye-layer frame as `eye.disc`/`pupil`/`glint`; the agape eye-frame transform remains a pre-existing pose geometry divergence, not a new one.
5. **Port head scale note**: `unit-geometry.json` Snake head coordinates are the shader's `hq` values shifted by `SNAKE_HEAD_AT` and drawn as body radii (the geometry comment `tools/geom/eyes.ts:63` says no `SNAKE_HEAD_SCALE`); strictly one shader hq unit is `SNAKE_SLIM * SNAKE_HEAD_SCALE = 1.2673` body radii on screen. This pre-existing extraction convention is unchanged; the lid's shape and placement relative to the drawn eye/head are exact within that layer frame.

## Fail-on-old evidence

Sequential, final tree; only the named production hook reverted at a time, new tests kept, restored with `cp` and sha256 verified.

### Lid fail-on-old (`src/visuals/draw.rs` reverted to HEAD)

- New `src/visuals/draw.rs` sha256 before revert: `20162941b2cf3cbf41a55e290f559ff02f688a44a21ea962140f177221e87cb0`.
- HEAD `src/visuals/draw.rs` sha256 (reverted file verified identical): `6aa5ae73ba6b3dd4e5ade555fa7b25b876249acbf9794c560bc2997d937093ed` (`git show HEAD:src/visuals/draw.rs | shasum -a 256`).
- Command: `cargo test --lib snake_lid -- --nocapture` (foreground, raw).
- Exact red output (after compile warnings in the temporary revert):

```
warning: function `colour` is never used
   --> src/visuals/snake_lid.rs:114:4
...
warning: function `draw` is never used
   --> src/visuals/snake_lid.rs:125:8
...
running 3 tests

thread 'visuals::tests::layers::snake_lid::calm_and_dazed_snake_draw_the_exact_lid_in_shader_order' (84796181) panicked at src/visuals/tests/snake_lid.rs:39:5:
assertion `left == right` failed: expected one lid fill, got 0
  left: 0
 right: 1

thread 'visuals::tests::layers::snake_lid::lid_follows_mirror_duck_squash_and_turn_and_skips_other_brushes' (84796183) panicked at src/visuals/tests/snake_lid.rs:39:5:
assertion `left == right` failed: expected one lid fill, got 0
  left: 0
 right: 1

thread 'visuals::tests::layers::snake_lid::lid_constants_and_skin_tint_are_the_shader_formula' (84796182) panicked at src/visuals/tests/snake_lid.rs:196:5:
assertion `left == right` failed
  left: 0
 right: 1

test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 2020 filtered out; finished in 0.01s
error: test failed, to rerun pass `--lib`
```

- Restored `src/visuals/draw.rs` sha256 after: `20162941b2cf3cbf41a55e290f559ff02f688a44a21ea962140f177221e87cb0`, byte-identical before/after; `cargo test --lib snake_lid -- --nocapture` afterwards: 3 passed, 0 failed.

### Ghost fail-on-old (`src/battle/effects/ghost.rs` reverted to HEAD)

- New `src/battle/effects/ghost.rs` sha256 before revert: `8c23e893e6289440ea0329d910891449d9c1ff60ca2b02c1d636feff5ccfcc30`.
- HEAD `src/battle/effects/ghost.rs` sha256: `eb3e8fef53bad7771f9a64ff998e1c86ca7eb269bb4e40c8a058373789cb88f4` (`git show HEAD:src/battle/effects/ghost.rs | shasum -a 256`).
- Command: `cargo test --lib a_snake_leaves_its_ghost_like_any_other_shape -- --nocapture` (foreground, raw).
- Exact red output:

```
running 1 test

thread 'battle::effects::headgear_tests::a_snake_leaves_its_ghost_like_any_other_shape' (84799443) panicked at src/battle/effects/headgear_tests.rs:107:5:
a snake lost its ghost
note: run with `RUST_BACKTRACE=1` to display a backtrace
test battle::effects::headgear_tests::a_snake_leaves_its_ghost_like_any_other_shape ... FAILED

failures:
    battle::effects::headgear_tests::a_snake_leaves_its_ghost_like_any_other_shape

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2022 filtered out; finished in 0.00s
error: test failed, to rerun pass `--lib`
```

- Restored `src/battle/effects/ghost.rs` sha256 after: `8c23e893e6289440ea0329d910891449d9c1ff60ca2b02c1d636feff5ccfcc30`, byte-identical before/after; `cargo test --lib a_snake_leaves_its_ghost_like_any_other_shape -- --nocapture` afterwards: 1 passed, 0 failed.

## Targeted tests, golden, format and clippy

All foreground, raw, no pipes:

- `cargo test --lib visuals::tests::layers`: 192 tests, `189 passed; 0 failed; 3 ignored`.
- `cargo test --lib snake_daze`: 4 passed; 0 failed.
- `cargo test --lib snake_lid`: 3 passed; 0 failed (final bytes).
- `cargo test --lib a_snake_leaves_its_ghost_like_any_other_shape`: 1 passed; 0 failed (final bytes).
- `cargo test --lib draw`: 159 tests, `156 passed; 0 failed; 3 ignored`.
- `cargo test --lib daze`: 19 passed; 0 failed.
- `cargo test --lib battle::field`: 23 passed; 0 failed; 1 ignored.
- `cargo test --lib snapshot`: 21 passed; 0 failed.
- `cargo test --lib determinism`: 2 passed; 0 failed.
- `cargo test --lib golden_trajectory -- --nocapture`: `golden trajectory digest ee3634710035aa4f · 40 units · 1200 ticks · done=false · winner=None · macos aarch64`, 1 passed; golden unchanged, no assertion relaxed.
- `cargo test --lib battle::effects`: 63 passed; 0 failed; 1 ignored.
- `cargo fmt --check`: clean, exit 0.
- `cargo clippy --all-targets -- -D warnings`: `Finished dev profile [optimized + debuginfo]`; zero warnings.

## Exact line counts and changed files

```
144 src/visuals/snake_lid.rs       (new)
197 src/visuals/tests/snake_lid.rs (new)
196 src/visuals/draw.rs
167 src/visuals/mod.rs
116 src/visuals/tests/layers.rs
142 src/battle/effects/ghost.rs
162 src/battle/effects/draw.rs
125 src/battle/effects/headgear_tests.rs
316 PARITY.md
```

New report: `docs/reports/2026-12-23-snake-lid-dead.md` (this file). All new/changed source and test files are <=200 lines; `PARITY.md` was already over 200 and received a single appended paragraph. Pre-existing dirty `docs/reports/2026-12-14-hud-pass.md` and untracked `crops/` were not touched; `docs/briefs/2026-12-23-snake-lid-dead.md` was read only. No commits, pushes, Cargo/vendor edits, existing report/brief edits, GUI or probes.

## Remaining blockers and notes

- Dead-snake body rendering (`writeDeadSnakes`, `:27480-27508`) remains unimplemented; exact port needs the SnakeBodies trail/meal/FIFO state and live trail rendering that the sim does not keep. The generic `writeBody` topple currently paints Snake corpses where the bundle excludes Snake (`:27211`) and uses role-fade `writeDeadSnakes` instead; recorded as divergence, no partial dead-snake state invented.
- Pre-existing Snake head-scale/pose conventions (hq units as body radii; agape eye layers unrotated) are unchanged; the lid matches the drawn eye layer frame.
- Full gate and `scripts/gate.sh` were not run, per the brief; left for the coordinator.
