# Daze unit-rotation wobble (`Jt`)

Branch `fix/daze-wobble`, cut from `origin/main` `77e9ed3`. Ports the daze term of the unit
rotation `Jt` through an exact whole-unit turn in `Frame`, with the unit's exact index as its
phase. Bundle: `docs/research/assets/c3e6031.pretty.js`.

## Bundle lines verified

| Line | What it says |
| --- | --- |
| `:25880` | `V = t.time + e * h.a`: the render clock, sim time plus the interpolation fraction times the frame period. |
| `:25913` | `for (let i = 0, et = u.highWater; i < et; i++)`: `i` is the entity slot index, props included (skipped by `0 === l[i]`, but still counted). |
| `:26154-26158` | Base gait lean `Jt = (sin(Kt) * (0.07 + 0.09 * Xt) * Wt + min(0.12, 0.05 * Wt) + 0.08 * Xt) * wt`. |
| `:26169` | `Qt = Math.max(0, Math.min(1, (B[i] - 0.15) / 0.35))`, published as `SnapMotion::daze`. |
| `:26170` | `if (Qt > 0) Jt += 0.18 * Math.sin(9 * V + i) * Qt`. |
| `:26171-26172` | Stun velocity tilt: `t = u.vx[i] * wt; Jt += max(-0.45, min(0.45, t / 300)) * wt`. |
| `:26174` | `Mt > 0 && (Jt += u.spin[i] * (V - u.thrownAt[i]))`. |
| `:26175` | `Jt += z.slipTilt * wt`. |
| `:26176` | `Jt += Bt` (Rat/Ant/Piranha look tilt, `:26092-26104`). |
| `:26178-26199` | Hit jolt springs (`Ge(this.jolt...)`, `this.jolt[i]` added at `:26199`). |
| `:26200` | `nt === j.c.AntHill && (Jt = 0)`. |
| `:26201-26204` | Cough: `$t = ut && u.coughAt[i] > 0 ? (V - u.coughAt[i]) / w.a : Infinity`, `Jt += (0.12 * sin(PI * $t) + 0.32 * Ie($t)) * wt` while `$t < 1`. |
| `:26249` | `Y[he + 2] = Jt`: the angle is the third component of the unit's record. |
| `:22207` | Vertex shader: `p = a_corner * a_size; world = a_pos + vec2(p.x*c - p.y*s, p.x*s + p.y*c)` with `c = cos(a_angle)`, `s = sin(a_angle)`. |
| `:22213` | Fragment shader: it declares `v_angle` (passed through from the vertex stage) but the body is drawn from `v_local` as usual; the rotation is already in the quad's vertices. |

So the pivot is `a_pos`, the unit's draw anchor (`Y[he]`, `Y[he+1]`, the feet after lift), the
turn is applied to the already-sized quad (after the facing mirror, squash, shear and duck), and
`V` is the render clock in seconds, not a frame number.

Brief check: its `Jt` range, `Y[he+2]`, `Qt` and daze formula all match the bundle. Its claim
that `V` is "global time/frame?" is answered above: seconds, with a sub-frame interpolation
offset the port does not have.

## Production changes

- `src/visuals/frame.rs`: `Frame` gains a `turn` channel and `Frame::turn(a)`. `Frame::at`
  applies it last, after the jelly shear/stretch, the hop squash, the duck and the facing
  mirror, rotating the feet-relative point about the feet. At `a = 0`, `sin_cos` is exactly
  `(0, 1)`, so every coordinate is byte-identical to main.
- `src/visuals/motion.rs`: `Motion` gains `index`, the unit's world index.
- `src/visuals/motion_from.rs`: `daze_turn(time, index, daze)` is `0.18 * sin(9 * time + index) * daze`,
  gated to 0 when `daze <= 0`, and `Motion::daze_turn` reads it from the row. `from_snap` maps
  `index`.
- `src/sim/snapshot_motion.rs`: `SnapMotion` gains `index`, the bundle's exact `i`, not a seed.
- `src/sim/snapshot_rebuild.rs`: publishes `index: i as f32` from the same world loop that
  already publishes `unit_world`, and drops a duplicate `self.peels.clear()` (the list is
  cleared at the top of `rebuild`, so the second clear was dead).
- `src/visuals/draw.rs`: `f = f.turn(m.daze_turn())` after `duck`, so every layer, the dragon's
  behind/front passes, the mood marks and the Giant extras turn together, as the quad does.
- `src/sim/snapshot.rs`: re-exports the existing `daze` function so tests drive it.
- `src/battle/field_bench.rs`: the exhaustive `SnapMotion` fixture gains `index`.
- `PARITY.md`: the daze `Jt` sentence now records the port and names the terms still unported.

To stay under the 200-line cap, two existing responsibilities moved without behaviour change:
`Part` and `bend` from `frame.rs` into `src/visuals/part.rs` (re-exported through `frame`), and
`draw_unit_pose` from `draw.rs` into `src/visuals/draw_unit.rs` (re-exported through `draw`).
`Motion::hat_rock` moved to `motion_part.rs`, its only caller.

## Ported and skipped terms

Ported: the daze wobble, exactly `0.18 * sin(9 * V + i) * Qt`, with `Qt` already published and `i`
published as `SnapMotion::index`. `V` is `w.time`; the bundle adds `e * h.a`, a sub-frame
interpolation offset that a snapshot rebuild does not carry, so the port differs by less than one
frame of clock.

Skipped, with the missing state:

- Base gait lean (`:26154-26158`): `Kt`/`Wt` are published (`walk_phase`, `stride_size`), but `wt`
  is the look-derived facing sign (`:26018-26023`), and the look spring (`:26006-26015`) is not
  published. Substituting `sign(cos(facing))` would not be equivalent.
- Stun velocity tilt (`:26171-26172`): `stun` and `vel.x` exist on `Unit`, but the term also needs
  `wt` above, so the same look spring blocks an exact port.
- Throw spin (`:26174`): `u.spin` and `u.thrownAt` have no production counterpart on `Unit`
  (`rg spin src/sim` finds only the hat pool's own spin, a different array).
- `slipTilt` (`:26175`): a renderer spring on the slip state, not a snapshot channel.
- `Bt` (`:26176`): the Rat/Ant/Piranha tilt from the look spring and its own smoothed `tilt`
  (`:26092-26104`), also absent.
- Hit jolt (`:26178-26199`): `jolt`, `squashA`, `sway` are per-frame integrated springs
  (`Ge`, `frameDt`), with `hitDx`/`hitPow`; the sim has `hit_at` only. This needs a renderer-side
  state store, not a snapshot field.
- Cough (`:26201-26204`): `ut` comes from `Object(w.e)(u, i, t.time)` (`:25985`), plus `w.a` and the
  `Ie` helper (module 528), none extracted in this port.
- AntHill zero (`:26200`): not reachable in the unit draw path. The AntHill is a prop published on
  `Snapshot::hills` and drawn by `draw_hill`; `rebuild` continues before it can reach
  `draw_unit_pose` (`src/sim/ant.rs`, `src/sim/unit_kind.rs`). If it ever drew as a unit, its
  rotation must be zeroed.

## Tests

`src/visuals/tests/unit_turn.rs` (draw level, drives `draw_unit_pose`): a daze of 0.1, under the
face's 0.2 branch, turns the unit while a clock alone does not, and the fill colours are
unchanged; the wobble swings between two times.

`src/visuals/tests/unit_turn_exact.rs` (exact): quarter-swing values 0.18 and 0.09, the index as a
phase offset, the daze ramp at the stun thresholds 0.15, 0.325 and 0.5, `from_snap` mapping the
exact index/time, a zero turn byte-identical through `Frame::at`, and the turn about the feet
after the mirror, checked against an explicit rotation of the un-turned point.

`src/visuals/tests/daze.rs`: the star-orbit test now samples at `PI / 9`, where the wobble is
`sin(PI)`, so the body is unturned and the orbit is measured on its own; the expected step is
computed from the bundle's 4 rad/s orbit. No assertion was relaxed.

Targeted runs, all green: `visuals::tests::layers` (176 passed, 3 ignored), `battle::field`
(23 passed, 1 ignored), `snapshot` (19), `determinism` (2, including the golden trajectory),
`unit_turn` (7), `daze` (3), `parts` (5). `cargo fmt --check` clean. `cargo clippy --all-targets`
zero warnings.

## Fail-on-old

Sequential, one behaviour at a time. Each round saved the file, reverted the one line, ran the
test, restored the saved bytes and re-hashed.

1. Draw wiring, `src/visuals/draw.rs`, removing `f = f.turn(m.daze_turn());`.
   sha256 before and after `e948694b7fc17c6e18205607e412787f48ab51ad0d966017706946bc30646ffc`.
   Red: `a_dazed_unit_is_turned_and_a_calm_one_is_not`, `panicked at src/visuals/tests/unit_turn.rs:35:5:
   a dazed unit drew exactly as a calm one`.
2. Wobble phase, `src/visuals/motion_from.rs`, `+ index` changed to `- index`.
   sha256 before and after `b5b6586920220518c4841ad9e0ec3d4689998569e2068ac4206a2e43fd6ea7cc`.
   Red: `the_wobble_is_the_bundles_formula`, `assertion failed: (daze_turn(0.0, FRAC_PI_2, 1.0) - 0.18).abs() < 1e-6`.
3. Frame application, `src/visuals/frame.rs`, `let (s, c) = self.turn.sin_cos();` forced to `(0.0, 1.0)`.
   sha256 before and after `066011db8352803ab6de8fd052c1a1ab76dec6630dfd3aa1d327a17ac50a9651`.
   Red: `the_turn_is_about_the_feet_after_the_mirror`, `(0.9, -1.7) turned to [296.4, 493.2], not
   [300.86835, 492.355]`.

## Golden and line counts

The determinism golden (`golden_trajectory_is_the_same_on_every_platform`) and
`determinism_1000` pass unchanged; no golden file was edited.

`wc -l` of the touched source and test files:

```
178 src/visuals/frame.rs
 43 src/visuals/part.rs
184 src/visuals/draw.rs
 28 src/visuals/draw_unit.rs
197 src/visuals/motion.rs
 81 src/visuals/motion_from.rs
 60 src/visuals/motion_part.rs
170 src/sim/snapshot_motion.rs
200 src/sim/snapshot_rebuild.rs
192 src/sim/snapshot.rs
177 src/battle/field_bench.rs
 57 src/visuals/tests/unit_turn.rs
106 src/visuals/tests/unit_turn_exact.rs
 94 src/visuals/tests/daze.rs
110 src/visuals/tests/layers.rs
```

## Changed files

Modified: `PARITY.md`, `src/battle/field_bench.rs`, `src/sim/snapshot.rs`,
`src/sim/snapshot_motion.rs`, `src/sim/snapshot_rebuild.rs`, `src/visuals/draw.rs`,
`src/visuals/frame.rs`, `src/visuals/motion.rs`, `src/visuals/motion_from.rs`,
`src/visuals/motion_part.rs`, `src/visuals/tests/daze.rs`, `src/visuals/tests/layers.rs`.
New: `src/visuals/part.rs`, `src/visuals/draw_unit.rs`, `src/visuals/tests/unit_turn.rs`,
`src/visuals/tests/unit_turn_exact.rs`, this report.

Pre-existing and untouched: the modified `docs/reports/2026-12-14-hud-pass.md` and the untracked
`crops/` (both present before this lane started), and the brief `docs/briefs/2026-12-23-daze-wobble.md`.

## Remaining blockers

A full `Jt` port needs renderer-side state the snapshot does not carry: the look spring and its
facing sign, the slip and hit springs, and the throw spin fields. The daze wobble does not depend
on any of them and is complete.

The full gate (`scripts/gate.sh`) is left to the coordinator, as instructed.
