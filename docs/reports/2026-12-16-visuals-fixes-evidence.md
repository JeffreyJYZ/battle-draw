# 2026-12-16 — visuals fixes: captures, deferred items and gate

Evidence companion to `docs/reports/2026-12-16-visuals-fixes.md`, split for the 200-line file cap.

## Captures and 1x verdicts

No capture was taken. `tools/capture.sh` launches the app (non-activating through
`RUNE_OPEN_INACTIVE=1`) and is user opt-in in this repo; the brief allowed a still only through the
existing snap harness without a GUI launch.

- **Giant eye:** no snap state seeds `dart_seed` or pins a time for the Giant's pupils;
  `giant-swing-*` show a Giant but cannot attribute a particular Y destination. The old/new gap is
  up to 0.09 face units (2-5 px at battle size) in *direction only*, with beat and timing unchanged,
  so no 1x still can decide this row. The six-seed formula test is the proof.
- **Wall face:** `terrain-field` does place wall brush 22 (`demo.rs:771-775`), so a paused still
  could show the foot ramp, but no capture was authorised here. The drawn shape's gradient stops
  are asserted instead; the ramp is 12.5 eight-bit levels over the face strip, while the residual
  per-block tone is ±3.5 levels and below a 1x verdict.

## Deferred, with lines

- `STONE_TONE` per-block tone not drawn as geometry: `terrain_wall.rs:81-89`, `c3:22228:154`.
- Whole-corpses-banked H is 1 or 0 in a live scene; the 0.5 case is formula-only:
  `sim/colony_carry.rs:164-170`, `battle/effects/body_tests.rs`.
- No snap state seeds the Giant's dart: `demo.rs:382-416` (`SNAP_STATE_TABLE`).
- Row 51's three inventions have no absence test beyond the debris guard: `battle/view.rs:263-278`.
- Row 35's Frog rot and naked mix stay accepted divergences: `PARITY.md` row 35.

## Gate

`cargo fmt` then `cargo fmt --check` green. One gate through `scripts/gate.sh`, unpiped, to
`/tmp/bd-visuals-fixes-gate.log` first returned **GATE_EXIT=101**: five pre-existing op-shape tests
counted the flat face as a `FillCompound` and saw two fills instead of three
(`terrain_layer_footprint_tests`, `terrain_layer_tests`, two `terrain_wall_ground_tests`, and
`a_damaged_wall_shows_chips`). Each was updated to count the gradient face as the same op, with the
same op count, contours, extents and luminance ordering, then re-run green individually. The final
gate, unpiped to `/tmp/bd-visuals-fixes-gate-final.log`, returned **GATE_EXIT=0** with every result
line:

```
test result: ok. 1513 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 80.03s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 23.17s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

That covers `cargo fmt --check`, `cargo clippy` and `cargo build --release` as well. The 8 compiler
warnings in the log are pre-existing unused imports/variables in other modules; none is in a file
this wave touched.
