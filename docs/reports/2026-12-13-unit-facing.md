# 2026-12-13 — a unit facing left is drawn upside down: fixed

## Root cause (one line, for the commit message)

`Frame::at` rotated each layer point by the full heading angle (`cos`/`sin` of facing), so heading π drew the unit rotated a half turn and heading π/2 laid it on its side; the reference mirrors by the heading's sign (`a_size.x = 3y·M·D`, M an Int8, `c3e6031.pretty.js:27693`) and turns a unit only by its fall angle, and a half turn is not a mirror because it also flips the vertical order (helmet below face, shadow above the feet).

## Where orientation is applied

One place: `Frame` in `src/visuals/frame.rs`, used by `draw_layers` (`src/visuals/draw.rs:88`), the silhouette fallback (`src/visuals/silhouette.rs:49`), and every part that maps through `Frame::at` (legs, skeleton, dragon, giant). Sim facing is a full `atan2(dy, dx)` heading (`src/sim/step_move.rs`), written to the snapshot unchanged (`src/sim/snapshot_rebuild.rs:57`) and passed in at `src/battle/field.rs:144`.

The fix replaces the rotation fields `cf`/`sf` with one mirror sign `mx = +1 if cos(facing) >= 0 else -1`, and `at()` now computes `(feet.x + x·r·mx, feet.y + y·r)`. At facing 0 this is byte-identical to the old transform (cf=1, sf=0), so every facing-0 caller is untouched.

## Not a double transform

The concern: the bundle spawns left-facing units with heading π (`spawnUnit(..., facing[b] > 0 ? 0 : Math.PI, ...)`, `c3e6031.pretty.js:18432`), so a fix that mirrors and keeps the rotation would compose mirror∘π-rotation and only look right on one side. Verified in the bundle that π never reaches the draw as a rotation on top of the mirror:

- Unit facing in the sim/renderer is an Int8 (`facing: Int8Array`); the renderer writes size.x signed by it (`d[$+3] = 3*y*M*D`, `:27693`) and writes the quad angle from the fall state only (`d[$+2] = B`, `:27692`). The π at spawn is the heading input that becomes that Int8 sign.
- The vertex shader rotates by `a_angle` only (`world = a_pos + rot(a_corner * a_size, a_angle)`, `:22207`), and the fragment shader never reads `v_angle` to flip anything (declared and passed through, no other use). Sprite/effect quads in this port already mirror the same way (`src/battle/effects/place.rs:43-48`, `facing` ±1 composed with a separate fall `angle`).

In this port there is exactly one transform left after the fix: the mirror sign in `Frame::new`. The `cos`/`sin` rotation terms are deleted, not kept alongside. Part-local turns (hat rock, sway springs in `bend`) are applied in layer space before the mirror, the same order as the shader, so they mirror-conjugate rather than double-transform.

## Terrain and effects: same helper, not touched

`Frame` is shared, so this was checked before editing:

- Terrain props and hills draw through `terrain_frame` (`src/visuals/silhouette.rs:80-103`) and `Frame::new(pos, 0.0, ...)` (`src/visuals/hill.rs:92`): always facing 0, where old and new transforms are identical. No terrain file was touched; the terrain lane was live in this tree throughout.
- Effects (ghosts, corpses, headgear) use their own `Frame` in `src/battle/effects/place.rs` (`map(facing, gx, gy)` with `facing` already ±1), which was already mirror-correct. Untouched.

## Proof: the mirror test

New `src/visuals/tests/facing.rs` (187 lines), registered in `src/visuals/tests/layers.rs`. It renders one brush (Boar, BrushId 8: snout one end, tail the other) at facing 0 and π, rasterises every fill onto a 1px grid symmetric about the feet (closing edges included; skipping them was a first-draft test bug that cost 45 cells on one row), and asserts ink coverage, not a hash:

- `facing_left_is_facing_right_mirrored_not_rotated`: vertical ink extent identical at both facings, mean ink row (top of mass) within 1px, column ink profile of the left-facing draw matches the right-facing profile reversed (≤2% of ink), and the unmirrored profile differs by more than 10% of ink, so the reversal is real and not a symmetric brush passing either way.
- `a_vertical_heading_stays_upright`: facing π/2 keeps the right-facing vertical extent and ink count (≤2%), where the old code laid the unit on its side.

Results, `nice -n 20 env CARGO_BUILD_JOBS=2 cargo test --lib visuals > /tmp/bd-facing-visuals.log 2>&1`:

```text
test visuals::tests::layers::facing::a_vertical_heading_stays_upright ... ok
test visuals::tests::layers::facing::facing_left_is_facing_right_mirrored_not_rotated ... ok
test result: ok. 100 passed; 0 failed; 3 ignored; 0 measured; 1150 filtered out
```

Exit 0. (A `cargo clippy --tests` run afterwards shows two pre-existing `approx_constant` errors in other files, `src/visuals/walk.rs:101` and `src/sim/fmath_tests.rs:53`; none in facing.rs. The gate's plain `cargo clippy` passed.)

## Gate

`nice -n 20 env CARGO_BUILD_JOBS=2 bash scripts/gate.sh > /tmp/bd-facing-gate.log 2>&1` printed `GATE_EXIT=101`: fmt and clippy passed, then the lib suite reported `1235 passed; 1 failed; 17 ignored`. The one failure was `battle::terrain_layer::water_ice_tests::a_single_water_cell_still_has_an_edge` ("a lone water cell drew no rim"), which lives in the water lane's mid-edit files in the same tree; run alone it passes (`cargo test --lib a_single_water_cell_still_has_an_edge`: 1 passed). Per instruction it was not chased and the gate was not re-run over a tree another lane is editing; the visuals module run above is this lane's evidence. Release build was not reached because the gate stops at the test failure.

## Capture

- Full scene: `docs/research/captures/2026-12-13/units-facing-left-fixed.png`, from `RUNE_OPEN_INACTIVE=1 target/debug/battle-draw --snap <path> --settle --snap-state=running-battle` (exit 0).
- Crop of the right-hand units at the same logical coordinates as the original report, (700,240)-(960,490): `docs/research/captures/2026-12-13/crops/units-facing-left-fixed-right.png` (1040x1000, matching `crops/running-right-units.png`; the unit positions line up one for one).

Reading the crop against the original: the two sides now read as one army facing each other. The blue soldiers on the right are upright with helmets on top, eyes under the brim, guns pointing left, feet and contact shadow below the body — the exact mirror of the left side. The tan snipers on the right now also carry hats on top and guns forward-left; their bodies still read near-horizontal, but the left-side snipers in the original crop read the same way, so that is the sniper pose itself, not an orientation defect, and it is unchanged by this fix.

## Files

- `src/visuals/frame.rs`: rotation replaced by the facing mirror sign (the fix).
- `src/visuals/tests/facing.rs`: new mirror tests. `src/visuals/tests/layers.rs`: registers the module.
- `src/battle/field.rs` needed no change: it already passes the heading through, which is now read as a sign at the one place that consumes it.
- This report, the capture and the crop. No commits, no pushes.
