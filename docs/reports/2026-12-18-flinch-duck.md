# flinchAt / duck (near-miss) report

## Production summary

- `src/sim/unit.rs`: added `pub flinch_at: f32` near `morale`.
- `src/sim/unit_mk.rs`: init `flinch_at: 0.0`.
- `src/sim/spawn_unit.rs`: init `flinch_at: 0.0`.
- `src/sim/bullet_near_miss.rs`: stamp `u.flinch_at = w.time` beside morale subtraction; added `duck()` plus constants.
- `src/sim/snapshot_motion.rs`: added `pub flinch_at: f32`.
- `src/sim/snapshot_rebuild.rs`: publish `flinch_at: u.flinch_at`.
- `src/sim/mod.rs`: registered `flinch_tests`.
- `src/sim/flinch_tests.rs`: new tests.
- `PARITY.md`: row 4 wording updated.

## Bundle lines

Setter `c3:11228-11235`, trigger `c3:6335-6338`, consumer `c3:24198-24207`, constants `c3:23778` (0.06), window 0.61, clamp `c3:23763`. Direct-hit shock `c3:11018` sets no flinchAt.

## Tests

`cargo test --lib flinch` -> 6 passed (near_miss stamps flinch_at==time, direct hit does not, expiry 0.61, duck curve, controls). `cargo test --lib duck_render` -> 1 passed. `cargo test --lib field_duck` -> 3 passed (melee in-window changes, non-melee unchanged, expired unchanged). Existing bullet_near_miss tests green. Fail-on-old render proof: removing duck wiring in field.rs made `melee_unit_ducks_in_window_through_field` fail; restored byte-identically (checksum d9a3c22b321674046ad3f7a26a4a88d36f09da5bc3e1fc3f900e8a8bde5c794a).

## Fail-on-old

Temporarily removed stamp; set `w.time = 5.0` in test; test failed: assertion left==right failed (flinch_at 0.0 vs 5.0). Restored production byte-identically (checksum efc31b25ddae8883c6e1c0aa2d06a903272a8a961eb8513e3be1f90e3d266e6c). Test reverted to original.

## RNG/golden

No draw-order change in setup. `flinch_at` published via SnapMotion (Default 0.0); digest may shift only if consumers read it; no RNG draws added.

## Render/capture

SizeY duck factor wired into `visuals::frame::Frame` and `draw_layers` via `Motion::duck`, computed in `battle::field` from `bullet_near_miss::duck(flinch_at, time, melee)` using `UNIT_DEFS[brush].attack_range.is_none()`. Eye-close (`closed`/`shut`) layer logic is not yet ported (blocker: no existing eye-close layer path in this renderer; needs bundle `c3:23763-23800` port). Capture is coordinator-only, no GUI launch.

## PARITY

Row 4 wording updated; counts unchanged: 124 rows, 81 match / 36 differs / 1 missing / 6 invented; buckets 23/10/4 = 37.

## Line caps

New files <=200 lines; pre-existing over-cap growth: `src/sim/unit.rs` 217->221, `src/visuals/frame.rs` 182->186, `src/visuals/motion.rs` 214->216 (visuals/motion.rs already over cap). `src/sim/mod.rs` held at 200 by moving flinch_tests registration into bullet_near_miss.rs. flinch_tests.rs 111 lines, duck_render.rs 38 lines. Melee predicate uses `UNIT_DEFS[brush].attack_range.is_none()` (no dedicated melee flag in defs; melee_reach_extra_for covers four named brushes, all of which have attack_range None; ranged brushes carry Some attack_range).

## Changed files

src/sim/unit.rs (217->221), src/sim/unit_mk.rs, src/sim/spawn_unit.rs, src/sim/bullet_near_miss.rs (91->95), src/sim/snapshot_motion.rs, src/sim/snapshot_rebuild.rs, src/sim/mod.rs (200), src/sim/flinch_tests.rs (111), src/battle/field.rs, src/battle/field_duck_tests.rs, src/visuals/draw.rs, src/visuals/frame.rs (182->186), src/visuals/motion.rs (214->216), src/visuals/tests/layers.rs, src/visuals/tests/duck_render.rs, PARITY.md, docs/reports/2026-12-18-flinch-duck.md

Full gate left to coordinator.