# Rune upgrade to upstream HEAD

Date: 2026-12-22. Branch `chore/rune-latest`, one tree, no worktree. Brief:
`docs/briefs/2026-12-22-rune-upgrade.md`. Audit:
`docs/reports/2026-12-22-rune-upgrade-audit.md`.

## Revisions

- Old pin: `a990f2b9ad5f2644a9b69ee7c245f4829a0343c5` (2026-12-06).
- New pin: `557d2012f687e3cfec4aa5872fb3b960572bd132`, measured with
  `git ls-remote https://github.com/anomalyco/rune.git HEAD` on 2026-12-22.
- `Cargo.toml` and `Cargo.lock` both carry the new rev; no rev reference remains
  in scripts or `.github`.

## Brief and audit corrections

- The brief says "nine patched crates". `Cargo.toml` had 7 `[patch.crates-io]`
  entries; `vendor/naga` and `vendor/wgpu-hal` were unused leftovers, so 9 vendor
  directories existed but only 7 were patches. The audit already flags this.
- The audit cites target `591bc516d500b169855c176a50eab40f38c11dec` and a later
  upstream HEAD `1a20250dbe4718566e7234cde97eb3e37637badf`. Both are stale now:
  measured HEAD today is `557d2012f687e3cfec4aa5872fb3b960572bd132`, and the
  brief says to use the measured HEAD, not an earlier rev.
- The audit's "install 1.99.1 before upgrading" was not needed: the full build
  succeeds on local `rustc 1.99.0`. No global toolchain change was made.

## Vendor patches removed

Deleted from `Cargo.toml`: the whole `[patch.crates-io]` block (`winit`,
`sctk-adwaita`, `parley_engine`, `accesskit_macos`, `accesskit_windows`,
`accesskit_atspi_common`, `accesskit_unix`) plus its comment.

Deleted vendor directories (after the tree compiled without them):
`vendor/accesskit_atspi_common`, `accesskit_macos`, `accesskit_unix`,
`accesskit_windows`, `naga`, `parley_engine`, `sctk-adwaita`, `wgpu-hal`,
`winit`. `vendor/` itself is gone. `cargo check --all-targets` was re-run after
the deletion and still succeeds, so no patch was needed.

README (`vendor/` references) and the repo AGENTS.md Rune bullet were updated to
describe the unpatched pin.

## Compile errors fixed

`cargo check --all-targets` on the new rev surfaced 9 distinct errors:

- `src/ui/pills_stepper.rs`: `El::on_press_tx` was removed. `on_press` now takes
  `IntoPressHandler`, and a two-argument closure must annotate both parameters,
  so it is `on_press(move |s: &mut EditorState, tx: &mut rune::Tx| ...)`.
- `src/battle/terrain_layer_tests.rs`, `src/battle/terrain_wall_ground_tests.rs`,
  `src/battle/terrain_wall_ramp_tests.rs`,
  `src/visuals/tests/layers_fixture.rs`: `Op::FillCompoundGradient { gradient }`
  now holds a `u32` index into `Shape`'s gradient arena instead of a `Gradient`.
  They now resolve it with `sh.gradient(idx).stops()`.
- `src/editor/terrain_stamp_radius_tests.rs`: `Op::Tris` is now a tuple variant
  `Tris(Box<TrisOp>)`; the test reads `t.points`.
- `src/ui/chip_selection_tests.rs`: `Op::Rect` now carries one `radius: f32`
  (non-uniform corners moved to `Op::RectCorners(Box<RectCornersOp>)`). The
  helper returns that radius and the assertions compare an `f32`.

No launch-API, `Runtime`, `Env`, `prefs` or input-event changes were needed; the
audit's follow-up reading of those surfaces held.

## Verification

- `cargo fmt --check`: clean, exit 0.
- `cargo check --all-targets`: succeeds. Warnings: 10, all in files untouched by
  this migration (unused imports/mut/variable in `chrome_controls_tests`,
  `e2e_hover_tests`, `flinch_tests`, `peel_pool_tests`, `arm_layer`, `duck_eye`,
  `terrain_ice_stroke_tests`). No warning comes from a changed file.
- Targeted tests, all green:
  - `cargo test --lib terrain_`: 118 passed, 4 ignored.
  - `cargo test --lib layers_`: 40 passed, 1 ignored.
  - `cargo test --lib selection_tests`: 3 passed.
  - `cargo test --lib stamp_radius_tests`: 4 passed.
  - `cargo test --lib sim::robustness_tests::battles_terminate`: passed (17.88 s).

## Changed files and sizes

- `Cargo.toml` (+1/-13), `Cargo.lock` (+1112/-4404, rewritten by
  `cargo update -p rune`), `README.md` (+3/-4), `AGENTS.md` (+1/-1).
- `src/ui/pills_stepper.rs` (+1/-1), `src/battle/terrain_layer_tests.rs`
  (+4/-1), `src/battle/terrain_wall_ground_tests.rs` (+1/-1),
  `src/battle/terrain_wall_ramp_tests.rs` (+2/-2),
  `src/editor/terrain_stamp_radius_tests.rs` (+6/-1),
  `src/ui/chip_selection_tests.rs` (+10/-6),
  `src/visuals/tests/layers_fixture.rs` (+1/-1).
- Largest touched source file: `src/editor/terrain_stamp_radius_tests.rs` at 185
  lines, under the 200-line cap.
- `vendor/`: 615 files deleted. Unrelated `docs/reports/2026-12-14-hud-pass.md`
  and `crops/` were not touched.

## Remaining work

- No compile blocker. Full gate (`scripts/gate.sh`: clippy, full tests, release
  build) and CI are left to the coordinator, as the brief says.
- Visual parity was not checked: no GUI launch or capture was allowed here.
