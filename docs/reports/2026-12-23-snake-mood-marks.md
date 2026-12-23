# Snake moodMarks position and forced mood 0

Branch `fix/snake-mood-marks`, HEAD `66496b1` plus this working-tree change. One tree, no worktree. Bundle `docs/research/assets/c3e6031.pretty.js` (the shader is the single long line `:22213`; renderer lines below are verified line numbers in the same file).

## Summary

Implemented exact live Snake `moodMarks`: the Snake head branch calls `moodMarks(hd, g, top + vec2(0.0, 2.45), 0.0, dazed, ...)` only inside `if (dazed > 0.2)`, so Snake never draws the sweat drop or anger mark and only draws the three daze stars when `Motion.daze > 0.2`. `mood_marks::head_offset(14)` now returns the exact drawn-layer `at`, `mood_marks_draw::draw` forces mood `0.0` for Snake, and `daze_star::stars_scaled` applies the `1 / (SNAKE_SLIM * SNAKE_HEAD_SCALE)` scale required by the port's `hq + SNAKE_HEAD_AT` Snake layer frame. Bean and all other brushes keep their existing mood, offsets and scale `1.0`. Tests, fail-on-old, `cargo fmt --check`, targeted tests and `cargo clippy --all-targets` are green; the full gate is left to the coordinator.

## Bundle facts verified in this session

Exact Snake head branch (`c3:22213`, `v_shape == 41`):

```
float R = max(v_more.y, 1.0);
vec2 q = v_local * v_spring.zw / R;
vec2 hq = (q - SNAKE_HEAD_AT) / SNAKE_HEAD_SCALE;
float aq = max(0.7 * length(fwidth(hq)), 1e-3);
...
float dazed = v_pose.w;
...
if (dazed > 0.2) {
  // Stars round its head (in body radii, as everyone's: see moodMarks).
  vec2 g = q * SNAKE_SLIM;
  INKW = clamp(u_inkRadius / (R / SNAKE_SLIM), 0.2, 2.0);
  vec2 top = (SNAKE_HEAD_AT + vec2(0.0, -0.5) * SNAKE_HEAD_SCALE) * SNAKE_SLIM;
  moodMarks(hd, g, top + vec2(0.0, 2.45), 0.0, dazed, max(0.7 * length(fwidth(g)), 1e-3));
}
```

Constants (`c3:22213`): `SNAKE_HEAD_SCALE = 2.3`, `SNAKE_HEAD_AT = vec2(-1.5, 0.0)`, `SNAKE_SLIM = 0.551`, `SNAKE_EYE = 0.27`, `SNAKE_EYE_AT = vec2(0.22, -0.2)`.

Renderer (`c3:25057`, `:25059-25061`, `:27510-27591`): `ae = 0.551` is `SNAKE_SLIM`, `oe = [4.1, 3.9]` gives head quad half-extents `N = n * 4.1 * L`, `P = n * 3.9 * L`, `re = 2.3` is `SNAKE_HEAD_SCALE`, `ce = [-1.5, 0]` is `SNAKE_HEAD_AT`. `writeSnakeBody` writes `k[R + 17] = n` (`v_more.y` is girth `n = radius * ae`), `k[R + 22] = N`, `k[R + 23] = P` (`v_spring.zw`), `k[R + 9] = m` agape (`v_pose.y`), `k[R + 10] = w ? 1 : 0` dead (`v_pose.z`), `k[R + 11] = y` daze (`v_pose.w`). `L = 1 + 0.45 * max(0, m - 0.95)` changes the quad half-extents but cancels in the head's physical `g` mapping because `q = v_local * N / R`; it is not a pose term in `top`. At production Snake radius 5.5 px and the 26-point test quad (4.333 px radius), `v_more.y = radius * 0.551` is 3.0305 and 2.3878, both above the `R = max(v_more.y, 1.0)` floor; no shipped unit radius is below 4.2 px, so the clamp is inert for all production brushes.

`moodMarks` (`c3:22213`) starts `vec2 q = g - at;` and draws the three stars at `at + vec2(cos(a) * 0.8, -2.74 + sin(a) * 0.25)` with `sdStar5(..., 0.26, 0.45)`, `inked(..., vec3(1.0, 0.82, 0.25), 0.06, aa)`. Sweat requires `mood > 0.5` (`else if` after daze), anger requires `mood < -0.5` (a separate `if`). With Snake's mood argument fixed at `0.0`, neither can run; the stars only run inside the call's own `dazed > 0.2`. There is no `v_pose.y` (agape), `v_pose.x` (over), or heading/facing term in `top` or `at`; the port's `Frame::at` already applies facing mirror and the daze turn to the overlay calls.

Mapping to the port's drawn Snake layer frame (confirmed by `assets/data/unit-geometry.json` brush 14 and `src/visuals/snake_eye.rs:19-42`): the drawn head shapes are `p = hq + SNAKE_HEAD_AT` (`eye.disc` centre is `SNAKE_HEAD_AT + SNAKE_EYE_AT = (-1.28, -0.2)`). The shader passes `g = q * SNAKE_SLIM` in head-record girth-derived coordinates, so `q = g / SNAKE_SLIM`, `hq = (q - SNAKE_HEAD_AT) / SNAKE_HEAD_SCALE`, `p = hq + SNAKE_HEAD_AT`. Therefore:

- `at_g = (SNAKE_HEAD_AT + vec2(0.0, -0.5) * SNAKE_HEAD_SCALE) * SNAKE_SLIM + vec2(0.0, 2.45) = (-0.8265, 1.81635)`.
- `at_p = SNAKE_HEAD_AT + (at_g / SNAKE_SLIM - SNAKE_HEAD_AT) / SNAKE_HEAD_SCALE = (-1.5, -0.5 + 2.45 / (SNAKE_SLIM * SNAKE_HEAD_SCALE))` = `(-1.5, 1.4332439)` in f32.
- every `moodMarks` offset (star orbit `0.8`, `-2.74`, `0.25`), star radius `0.26` and star ink `0.06` scale by `k = 1 / (SNAKE_SLIM * SNAKE_HEAD_SCALE)` = `0.78907913` in f32. Ink uses `INKW = clamp(u_inkRadius / (R / SNAKE_SLIM), 0.2, 2.0)` where `R / SNAKE_SLIM` is the body radius, the standard ink weight.

## Factual checks against the brief and prior report

- Brief: `moodMarks` call at `top + vec2(0.0, 2.45)` with mood argument `0.0` is exact (`c3:22213`), and the prior report's statement that Snake never draws sweat/anger and only draws daze stars when `daze > 0.2` is verified true.
- Brief: adding only `head_offset` would not by itself give exact stars in drawn layer coordinates. The prior report (`docs/reports/2026-12-23-snake-daze-eye.md:60`, `:144`) says the layer mapping is translation by `SNAKE_HEAD_AT` and records Snake `at`/mood 0 as unported. That translation is exact only for shader `hq`-frame coordinates (the eye disc and ring); the `moodMarks` input `g = q * SNAKE_SLIM` is in a different frame, so the layer conversion also divides by `SNAKE_SLIM * SNAKE_HEAD_SCALE`. Passing `at_p` to unscaled `daze_star::stars` would leave the orbit, radius and ink 1.2673 times too large relative to the drawn head. This pass adds the scale variant to keep exact parity.
- Prior report `docs/reports/2026-12-23-snake-daze-eye.md:144`: "generic `head_offset` returns `[0, 0]` for Snake" was true before this change; now `head_offset(14)` returns `SNAKE_MARK_AT`.
- Minor pre-existing comment error outside the edited files: `tools/geom/eyes.ts:63` says the head is "shifted to (0, -1.5)"; the extracted geometry actually shifts by `SNAKE_HEAD_AT = (-1.5, 0.0)` (`x` first). The geometry itself and `snake_eye.rs` use the correct axes; `tools/geom` was not edited.

## Production changes

- `src/visuals/mood_marks.rs` (`164` lines): adds `SNAKE_SLIM = 0.551`, `SNAKE_HEAD_SCALE = 2.3`, `SNAKE_MARK_SCALE = 1 / (SNAKE_SLIM * SNAKE_HEAD_SCALE)`, `SNAKE_MARK_AT = [SNAKE_HEAD_AT.x, SNAKE_HEAD_AT.y - 0.5 + 2.45 * SNAKE_MARK_SCALE]`, a `head_offset` doc derivation, and match arm `14 => SNAKE_MARK_AT`.
- `src/visuals/mood_marks_draw.rs` (`163` lines): detects `BrushId(14)`, forces `mood = 0.0` for Snake (suppresses sweat and anger in every state), calls `daze_star::stars_scaled(..., SNAKE_MARK_SCALE)` for Snake daze and leaves all non-Snake calls on the exact old `stars` path with `m.mood`.
- `src/visuals/daze_star.rs` (`130` lines): adds `stars_scaled(..., scale)` multiplying the orbit offsets, `STAR_Y`, contour points and `STAR_INK` by `scale`; `stars` calls it with `1.0`, preserving other brushes.
- `src/visuals/tests/mood_gaps.rs` (`197` lines): adds the three Snake tests below; no new file.
- `PARITY.md` (`314` lines): updates the Snake daze paragraph's stale "still the generic head offset" clause to "was still ... before the 2026-12-23 moodMarks port recorded below" and appends the verified formula, mapping, constants, changes and test names. No row, status count or bucket moves.

Skipped/unchanged: geometry and `tools/geom` (pre-existing extraction; no reevaluation needed), `snake_eye.rs` (existing `SNAKE_HEAD_AT` reused), dead-snake fade renderer, Snake eye lid layer, HUD report, `crops/`, Cargo/vendor, existing reports and briefs.

## Tests added (`src/visuals/tests/mood_gaps.rs`)

- `dazed_snake_stars_sit_at_its_exact_head_offset_and_scale`: draws dazed Snake and Soldier bean control at `time = 0` and `PI/9`; asserts each Snake star centre equals `AT + (at_p + k * bean-orbit) * R` within `1e-3 * R` and Snake star height equals `k * bean star height`.
- `snake_never_sweats_or_fumes_but_dazed_snake_stars`: for mood `1.0`, `-1.0`, `0.0`, undazed Snake draws no sweat, anger or stars; dazed Snake draws 3 stars and no sweat or anger for all three moods; bean control with mood `1.0` still draws one sweat drop.
- `calm_snake_is_byte_identical_with_and_without_mood`: rest Snake ops and debug bytes equal Snake ops with mood `1.0` and `-1.0`; this also pins that disabling mood marks cannot change a non-dazed calm draw.

Existing `mood_gaps::a_beasts_mood_marks_sit_at_its_own_head_offset`, `a_squinting_face_shuts_its_eye_by_the_bundle_amount`, `mood_marks`, `daze`, `snake_daze` tests still pass unchanged.

## Fail-on-old evidence

Before edits (old production files restored during the red run; sha256 matched exactly before and after restore):

```
cafd6cf7f7eb74e4f5de5340930bbb9381e0cb69da931c7f44a6471367c88ca2  src/visuals/mood_marks.rs
ff7fcc32908ea14d085e3cd254da79f0921cc7e7e3dd2491019bb5a511296c2c  src/visuals/mood_marks_draw.rs
d2668b571c0a08485746998a5eee9dcde0374a5444e3c48f14dd9fdc6226d72a  src/visuals/daze_star.rs
```

Old production files were restored with `cp`, `cargo test --lib mood_gaps` was run raw, and the red output was:

```
running 5 tests
test visuals::tests::layers::mood_gaps::a_squinting_face_shuts_its_eye_by_the_bundle_amount ... ok
test visuals::tests::layers::mood_gaps::a_beasts_mood_marks_sit_at_its_own_head_offset ... ok
test visuals::tests::layers::mood_gaps::snake_never_sweats_or_fumes_but_dazed_snake_stars ... FAILED
test visuals::tests::layers::mood_gaps::dazed_snake_stars_sit_at_its_exact_head_offset_and_scale ... FAILED
test visuals::tests::layers::mood_gaps::calm_snake_is_byte_identical_with_and_without_mood ... FAILED

failures:

---- visuals::tests::layers::mood_gaps::snake_never_sweats_or_fumes_but_dazed_snake_stars stdout ----

thread 'visuals::tests::layers::mood_gaps::snake_never_sweats_or_fumes_but_dazed_snake_stars' (84423904) panicked at src/visuals/tests/mood_gaps.rs:162:9:
mood 1 sweated

---- visuals::tests::layers::mood_gaps::dazed_snake_stars_sit_at_its_exact_head_offset_and_scale stdout ----

thread 'visuals::tests::layers::mood_gaps::dazed_snake_stars_sit_at_its_exact_head_offset_and_scale' (84423903) panicked at src/visuals/tests/mood_gaps.rs:144:13:
star 0 at time 0: [403.46667, 388.23425], want [396.23547, 396.9266]

---- visuals::tests::layers::mood_gaps::calm_snake_is_byte_identical_with_and_without_mood stdout ----

thread 'visuals::tests::layers::mood_gaps::calm_snake_is_byte_identical_with_and_without_mood' (84423902) panicked at src/visuals/tests/mood_gaps.rs:191:9:
mood 1 changed the calm snake

failures:
    visuals::tests::layers::mood_gaps::calm_snake_is_byte_identical_with_and_without_mood
    visuals::tests::layers::mood_gaps::dazed_snake_stars_sit_at_its_exact_head_offset_and_scale
    visuals::tests::layers::mood_gaps::snake_never_sweats_or_fumes_but_dazed_snake_stars

test result: FAILED. 2 passed; 3 failed; 0 ignored; 0 measured; 1992 filtered out; finished in 0.01s
```

New production files restored with `cp`; final sha256 after restore:

```
8b90e23287d2abf4ac5872e9ec686ccfd5e5c6bae7d764924cc0057a8047cf36  src/visuals/mood_marks.rs
dff035e8e5ccf98f3ba512c408aa2a6bcf8065c61a369cda8e3a6f24d8feca30  src/visuals/mood_marks_draw.rs
7d294f7256b0d59fd229a60ec44e10964a5f2a0c815e2733ae8f3c51455da394  src/visuals/daze_star.rs
55cd991afc8a2c97fd6490c940122f66a1130143be2d650f6a2bd5400e2eeac5  src/visuals/tests/mood_gaps.rs
```

`cargo test --lib mood_gaps` after restore: 5 passed, 0 failed. Final `PARITY.md` sha256: `cae568c109dbd108c19267e5437a006fd7d68683e7a691758186d0d75c058e13`.

## Targeted runs (foreground, raw, final bytes)

- `cargo test --lib visuals::tests::layers`: `test result: ok. 183 passed; 0 failed; 3 ignored; 0 measured; 1811 filtered out`.
- `cargo test --lib mood`: `test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 1988 filtered out`.
- `cargo test --lib daze`: `test result: ok. 17 passed; 0 failed; 0 ignored; 0 measured; 1980 filtered out`.
- `cargo test --lib snake_daze`: `test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 1993 filtered out`.
- `cargo test --lib draw`: `test result: ok. 154 passed; 0 failed; 3 ignored; 0 measured; 1840 filtered out`.
- `cargo test --lib battle::field`: `test result: ok. 23 passed; 0 failed; 1 ignored; 0 measured; 1973 filtered out`.
- `cargo test --lib determinism`: `test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 1995 filtered out`.
- `cargo fmt --check`: clean, exit 0.
- `cargo clippy --all-targets`: `Finished dev profile [optimized + debuginfo]`, zero warnings.

## Golden

Unchanged: `cargo test --lib determinism` passed both `sim::battle::tests::sim_tests::determinism_1000` and `sim::determinism_tests::golden_trajectory_is_the_same_on_every_platform`. No assertion or golden value was edited, relaxed or re-recorded.

## Exact file sizes

| File | Lines |
|---|---|
| `src/visuals/mood_marks.rs` | 164 |
| `src/visuals/mood_marks_draw.rs` | 163 |
| `src/visuals/daze_star.rs` | 130 |
| `src/visuals/tests/mood_gaps.rs` | 197 |
| `PARITY.md` | 314 |

All new or changed source/test files are within the 200-line cap; `PARITY.md` was already 313 lines and received a minimal clause edit plus one appended paragraph.

## Changed files

- `src/visuals/mood_marks.rs`
- `src/visuals/mood_marks_draw.rs`
- `src/visuals/daze_star.rs`
- `src/visuals/tests/mood_gaps.rs`
- `PARITY.md`
- `docs/reports/2026-12-23-snake-mood-marks.md` (new, this report)

Pre-existing dirty `docs/reports/2026-12-14-hud-pass.md` and untracked `crops/` were not touched; untracked `docs/briefs/2026-12-23-snake-mood-marks.md` was read only; no existing report or brief was edited. No commits, pushes, GUI or probes.

## Remaining blockers and notes

- Reachable live Snake `moodMarks`: none. Lazy/blocked pre-existing Snake visual gaps stay unchanged: no dead-snake fade renderer (`writeDeadSnakes`) and no extracted Snake eye lid layer (`lid` in `:22213`).
- The `R = max(v_more.y, 1.0)` floor is inert at shipped sizes (minimum production radius 4.2 px gives 2.31 > 1); sub-1.815 px test quads would enter a different shader scale and are not a production path.
- Process note: two shell lines were rejected by the shell guard before running anything (an attempted `|| true` wrapper and an attempted `sed -n`); no file changed and all results above are from allowed commands.
