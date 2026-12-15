# 2026-12-15 — Skeleton Boar result row, photographed

## Scene

`--snap-state=skeleton-boar` (`SnapState::SkeletonBoar`), registered in `SNAP_STATE_TABLE` and
`AppSpec.scenes`. `scene_skeleton_boar` reuses the risen-beasts field, releases the held team
round and runs it with `run::run_to_result` until a winner is declared, so the result card is
the one a real fight produces. The sim's own Necromancer brain raises the Boar; nothing is
painted by hand. The round ends on `Screen::Result` at 35 s with a red win and `Skeleton Boar
1 -> 1` still standing beside a live `Boar 2 -> 2`.

## Test

`demo_tests.rs::the_skeleton_boar_scene_reaches_a_result_with_a_risen_boar_row` drives the
scene and asserts: the name parses, the state ends on the result screen with an outcome, a
living raised Boar (`risen_from == Boar`, `undead`, `skeleton`) survives the finished round,
`Report::from_battle` has a `Skeleton Boar` row, and it sorts after the live `Boar` row when
both exist. The existing table and registration tests pass unchanged.

## Capture and crop verdict

Debug binary mtime 22:32:43, newer than `src/demo.rs` (22:31:42), `src/main.rs` (22:31:48)
and `src/demo_tests.rs` (22:32:02), so the snap came from the code that owns the scene.

- Native 2560x1440: `docs/research/captures/2026-12-15/skeleton-scene/skeleton-boar-2x.png`
- Downscaled with `sips -z 720 1280` to exactly 1280x720:
  `docs/research/captures/2026-12-15/skeleton-scene/skeleton-boar-1x.png`
- Red panel crop (270x242 at logical 370,396):
  `docs/research/captures/2026-12-15/skeleton-scene/crop-red-panel-1x.png`
- Blue panel crop (265x242 at logical 644,396):
  `docs/research/captures/2026-12-15/skeleton-scene/crop-blue-panel-1x.png`

Read at 1x: `Skeleton Boar` renders complete inside the red panel, left-aligned with the
other names, its `1 -> 1` count flush right, no clipping, wrap or overlap. Order in the red
panel is `Boar`, `Zombie`, `Skeleton Boar`, `Skeleton Giant`: live rows before risen rows at
equal fielded counts, matching the report's sort rule and the battle-driven report test, so
it is not a sorting defect despite the live `Boar` not being immediately adjacent. The blue
panel has no risen row because the raise joins the raiser's team. No report defect found, so
the report was not modified.

## PARITY

Row 22 now records that the naming is photographed as well as tested, citing the new snap
state and the 1x crop. No other row changed.

## Gate

`cargo fmt` then `cargo fmt --check` clean. One unpiped `scripts/gate.sh` run to
`/tmp/bd-skeleton-scene-gate.log`: `GATE_EXIT=0`.

- `test result: ok. 1421 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out`
- `test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`
- `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`
