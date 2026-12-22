# Warning cleanup

Branch: `fix/warning-cleanup` at `f937618`. One tree, no worktree. No commits or pushes.

## Before

`cargo clippy --all-targets` exited 101 with 2 deny-by-default errors and, after
removing the duplicates it prints across targets, 67 distinct warnings:

- lib: 12
- bin: 1
- bin test: 2 (1 duplicate)
- lib test: 64 (11 duplicates), plus 2 errors

`cargo test --no-run` exited 0 with exactly 10 warnings, all in the lib test target.

Stale brief claims: the brief's "10 test-compile warnings" matches `cargo test --no-run`,
but `cargo clippy --all-targets` reports far more on the lib test target (64 warnings and
2 errors), so the test-side work was larger than the brief described. The brief listed
`terrain_ice_stroke_tests.rs` under unused imports; it was an unused loop variable. Every
lib and bin location the brief named was accurate.

## Fixes

### Lib

| Location | Lint | Fix |
| --- | --- | --- |
| `src/ui/palette/tooltip.rs:19` | `int_plus_one` | `idx + 1 <= 9` -> `idx < 9` |
| `src/ui/palette/tooltip.rs:65` | `useless_format` | `format!("{d}")` -> `d.to_string()` |
| `src/battle/field.rs:78` | `manual_clamp` | `min(30).max(14)` -> `clamp(14.0, 30.0)` |
| `src/battle/terrain_water_union.rs:101` | `too_many_arguments` | passed the existing `Lattice` (Copy) instead of five bounds, 9 -> 5 args |
| `src/demo.rs:250` | `redundant_closure` | closure -> `crate::demo_rows::has_result` |
| `src/demo.rs:311` | `question_mark` | `if is_none { return None }` -> `state.outcome.as_ref()?;` |
| `src/demo.rs:419` | `should_implement_trait` | justified allow: callers depend on the `Option` |
| `src/sim/ai.rs:142` | `collapsible_if` | let chain |
| `src/sim/peel_pool.rs:67` | `excessive_precision` | `43758.5453` -> `43_758.547` |
| `src/sim/projectile_arrow.rs:140` | `collapsible_if` | let chain, mine lookup still before the rng draw |
| `src/ui/chip/terrain_geo.rs:41` | `collapsible_if` | let chain |
| `src/visuals/dragon_warp.rs:89` | `too_many_arguments` | justified allow: eight distinct inputs, a struct only renames fields |

### Bin

| Location | Lint | Fix |
| --- | --- | --- |
| `src/main.rs:80` | `doc_lazy_continuation` | blank doc line before the "Returns" paragraph |

### Bin test

| Location | Lint | Fix |
| --- | --- | --- |
| `src/run_keys_tests_scroll.rs:15` | `neg_multiply` | `0.0015 * -1.0` -> `-0.0015` |

### Tests

- `chrome_controls_tests.rs:3,5,94,137`: dropped unused `use super::*` and `rect_of`,
  removed the two unneeded `mut`.
- `dev/e2e_hover_tests.rs:11,39,101`: dropped unused `Outcome`, passed `&rt` not `&mut rt`.
- `sim/flinch_tests.rs:4`: dropped `DUCK_FALL`, `DUCK_HOLD`.
- `sim/peel_pool_tests.rs:2,3`: dropped `CAPACITY`, renamed the inner module to `cases`
  (`module_inception`).
- `visuals/tests/arm_layer.rs:9`: dropped unused `rows`.
- `visuals/tests/duck_eye.rs:1`: dropped `INK`.
- `battle/terrain_ice_stroke_tests.rs:95`: unused `c` -> `_`.
- `sim/stance_tests_fixtures.rs` (`duplicate_mod`): the fixture module is declared once in
  `sim/stance.rs` and imported by `stance_tests.rs`, `stance_tests_pose.rs` and
  `stance_tests_live.rs`.
- `audio/tests/route.rs:143` (`single_element_loop`): straight-line block.
- `battle/effects/ghost_tests.rs:19` (`excessive_precision`): `259.604_13`.
- `battle/effects/headgear_tests.rs:72` (`identity_op`): `0 | 64` -> `64`.
- `battle/hud/counts_tests.rs:8,13,43` and `battle/hud/teams_tests.rs:122`
  (`field_reassign_with_default`): struct update syntax.
- `battle/hud/panel_tests.rs:179` (`single_element_loop`): plain block.
- `editor/undo_redo_tests.rs:105` (`needless_range_loop`): `enumerate().take(25).skip(1)`;
  `:126,193,255,269` (`cloned_ref_to_slice_refs`): `std::slice::from_ref`.
- `manual_range_contains` -> `Range::contains`: `sim/attack_fire_flame_tests.rs:51`,
  `sim/battle_tests_terrain.rs:136`, `sim/barrel_chain_jitter_tests.rs:76,89,93`,
  `sim/fire_tests.rs:29`, `sim/fire_kindle_wander_tests.rs:40`,
  `sim/projectile_flame_kindle_tests.rs:70`.
- `sim/colony_carry_tests.rs:74,165` (`unnecessary_mut_passed`): `&c`.
- `sim/dust_tests.rs:150` (`unnecessary_cast`): `ticks`.
- `sim/fmath_tests.rs:53` (`approx_constant`, deny error): named local with a justified
  allow, because the value must stay just short of pi/2 for the bits asserted.
- `sim/projectile_flame_reach_tests.rs:84` and `visuals/tests/compose.rs:150`
  (`assertions_on_constants`): `const { assert!(..) }`.
- `sim/terrain_ice_tests.rs:64` (`cloned_ref_to_slice_refs`): `from_ref`.
- `ui/chip/terrain_tests.rs:27`, `ui/chip/terrain_tests_more.rs:29` (`redundant_closure`):
  `&pred`.
- `ui/chip_preview_tests.rs:124,125` (`needless_range_loop`): `enumerate` with take/skip.
- `ui/result_screen_tests.rs:37` (`collapsible_if`): let chain.
- `ui/result_scroll_tests.rs:16` (`needless_lifetimes`): elided.
- `ui/stats_tests.rs:73,82` (`excessive_precision`): `59.880_24`, `59.294_395`.
- `visuals/tests/dragon_pose_gap.rs:190` (`manual_is_multiple_of`): `is_multiple_of(2)`.
- `visuals/tests/layers_fixture.rs:57` and `visuals/tests/rifle_arm.rs:38`
  (`type_complexity`): `Gradient` and `ArmProbe` aliases.
- `visuals/walk.rs:108` (`approx_constant`, deny error): `FRAC_1_SQRT_2`, inside the
  existing 1e-3 tolerance.

## Behavior preservation

- `f32` truncations keep the same bits, checked with `Math.fround`:
  `43758.5453`/`43758.547` -> `43758.546875`, `259.604137`/`259.60413` ->
  `259.6041259765625`, `59.880239520958085`/`59.88024` -> `59.88024139404297`,
  `59.29439667951379`/`59.294395` -> `59.294395446777344`.
- `field.rs` clamp: `trail` is finite (a definition value, or `-1.0` when expired), so the
  NaN difference between `min/max` and `clamp` is unreachable.
- Let chains keep the original evaluation order, including the mine lookup before the rng
  draw in `projectile_arrow.rs`.
- `terrain_water_union.rs` passes the same five values through the `Lattice` that the
  returned `WaterUnion` already stores.
- `demo.rs` keeps its inherent `from_str`, so every existing caller is unchanged.

## Verification

- `cargo clippy --all-targets`: exit 0, only `Checking battle-draw` and
  `Finished dev profile ...`, zero warnings in every target.
- `cargo test --no-run`: exit 0, no warnings, both test executables built.
- `cargo fmt --check`: exit 0.
- `cargo test --lib`: 1824 passed, 0 failed, 17 ignored.
- `cargo test --bin battle-draw`: 48 passed, 0 failed.
- `cargo test --lib terrain_water` after the `Lattice` refactor: 19 passed, 0 failed,
  1 ignored.

The full gate (`scripts/gate.sh`) was not run and is left to the coordinator.

## Changed file sizes (`wc -l`)

51 source files, all small edits. Under 200: `arm_layer.rs` 70, `counts_tests.rs` 67,
`chip_preview_tests` 177, `duck_eye.rs` 84, `stance_tests_pose.rs` 77, `walk.rs` 199,
`dragon_pose_gap.rs` 200, and the rest between 54 and 197.
Already over 200 before this change, untouched in size beyond a few lines:
`ai.rs` 276, `main.rs` 294, `undo_redo_tests.rs` 305, `demo.rs` 1255,
`panel_tests.rs` 240, `rifle_arm.rs` 218.
