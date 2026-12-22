# Rune re-pin to upstream HEAD

Date: 2026-12-22. Branch `chore/rune-latest`, one tree. Addendum to
`docs/reports/2026-12-22-rune-upgrade.md`, which is left unchanged.

## Measured revision

- Previous pin: `557d2012f687e3cfec4aa5872fb3b960572bd132`.
- New pin: `da9b4341d95dfff533f4285511b92c9caa18160b`, measured with
  `git ls-remote https://github.com/anomalyco/rune.git HEAD` on 2026-12-22.
- `Cargo.toml` and `Cargo.lock` carry the new rev; `cargo update -p rune`
  refreshed the lock.

## Changed files

- `Cargo.toml`: only the `rune` rev.
- `Cargo.lock`: the rune git sources re-resolved to the new rev (e.g.
  `rune-x11`, `rune-xkb` removed and re-added at `da9b4341`).
- No source file changed.

## Compile

- `cargo check --all-targets`: succeeds on `da9b4341` with no errors, so the
  API fixes from the previous migration still hold at this rev.
- Warnings: the same 10, all in files untouched by the migration (unused
  imports/mut/variable in `chrome_controls_tests`, `e2e_hover_tests`,
  `flinch_tests`, `peel_pool_tests`, `arm_layer`, `duck_eye`,
  `terrain_ice_stroke_tests`). None comes from a changed file.

## Formatting

- `cargo fmt --check`: clean, exit 0.

## Targeted tests

- Same filters as the previous report, all green on `da9b4341`:
  - `cargo test --lib terrain_`: 118 passed, 4 ignored.
  - `cargo test --lib layers_`: 40 passed, 1 ignored.
  - `cargo test --lib selection_tests`: 3 passed.
  - `cargo test --lib stamp_radius_tests`: 4 passed.
  - `cargo test --lib sim::robustness_tests::battles_terminate`: passed
    (78.09 s).
- A first attempt exceeded the 600 s foreground cap while recompiling the
  new rev's test binary and was moved to the background, where it was
  terminated (exit 143) before the tests ran. The rerun above, after the
  compile was warm, is the recorded result.

## Remaining work

- Full gate and CI are left to the coordinator (not run here).
- Visual parity not checked (no GUI launch).
