# 2026-12-15 — Dragon leap/kick pose: transcribed and measured

Follow-up to `docs/reports/2026-12-15-dragon-pose-audit.md` (PARITY row 88). No commits, no pushes.

## What was transcribed

- **Tail** (`src/visuals/dragon_warp.rs`, `pose_point`): the rigid `-0.5*tswing` rotation about
  `(-0.95,-1.2)` is gone. A rest tail point at chain parameter `s = (-0.95 - x)/1.95` is mapped to
  `x' = -0.95 + (x + 0.95)*(1 - 0.35*t*w)` and `y' = y + lift - 0.9*t*s²*w`, with
  `t = tswing` and `w = smoothstep(-1,-1.6,x)` (`shader:1363-1389`). The tip now shortens and lifts
  toward +x/up instead of swinging outward.
- **Head** (same function): `n2(jaws) = (1.45 + 0.25*jaws, -2.35 + 0.4*jaws)` is rotated about
  `n0 = (0.65,-1.45)` by `-0.55*pitch`; its offset from `n2_rest = (1.45,-2.35)` translates the
  head, and the head geometry rotates about `n2_rest` by `0.15*jaws - pitch`, both weighted by the
  neck weight (`shader:1395-1408`). Jaw shapes are now written in the head's *rest* frame and
  mapped through the same warp, so the `-0.15*jaws` frame turn and `pitch` are no longer dropped.
- **Jaw** (`src/visuals/dragon_jaw.rs`): `TIP_U = (0.9, 0.1)` replaces `(0.56, 0.02)`. The opaque
  `MOUTH` fill is removed. `mouth_loop` folds the shader's `sdTriRough` triangle
  (`HINGE + (-0.06,-0.03)`, `tipU`, `tipL`) into the body layer's path; the layer's even-odd fill
  cuts it out, so the field shows through. Only the tongue, lower jaw and teeth are painted inside.
  The loop is added to the body layer alone, so the other layers' ink rims do not fill the hole.

## Gap table, recomputed at 19 px radius (1x)

"Before" uses the old rigid bend and old jaw corner evaluated against the same bundle formulas as
the audit; "after" is printed by the tests (`--nocapture`).

| Feature | Channel point | Audit/before | After |
|---|---|---|---|
| Tail, kick start/end | `tail=0` / `1`, `tswing=0` | 0.2 px | 0.2 px |
| Tail, quarter kick | `tail=0.25/0.75` | 12.4 px | under 0.21 px |
| Tail, mid-kick | `tail=0.5`, `tswing=1` | **16.1 px**, wrong direction | **0.21 px**, forward/up |
| Head, rest | `jaws=0`, `pitch=0` | 0.0 px | 0.0 px |
| Head, turn only | `jaws=0`, `pitch=0.4` | eye 3.28 / snout 8.22 px | under 0.01 px |
| Head, turn only | `jaws=0`, `pitch=0.8` | eye 6.29 / snout 8.36 px | under 0.01 px |
| Head, bite no turn | `jaws=0.8`, `pitch=0` | eye 6.48 / snout 5.75 px | under 0.01 px |
| Head, bite + turn | `jaws=0.8`, `pitch=0.4` | eye 9.68 / snout 12.58 px | under 0.01 px |
| Head, max leap bite | `jaws=0.8`, `pitch=0.8` | eye 12.27 / snout **12.69 px** (audit 13.1) | **0.01 px** |
| Jaw upper corner | `h` | `(0.56,0.02)` vs `(0.9,0.1)`, 9.0 px | `(0.9,0.1)`, exact |
| Jaw fill | mouth interior | opaque `vec3(0.23,0.12,0.12)` fill | even-odd cut, field visible |

The audit's snout gap used `h ≈ (0.56,0.01)`; the test's `(0.56,0.02)` gives 12.69 px rather than
13.1 px at the same pose. Both are the same approximation, and both are now under 0.01 px.

## Tests

`src/visuals/tests/dragon_pose_gap.rs` (registered from `src/visuals/tests/layers.rs`) recomputes
the bundle's `bundle_tail` and `bundle_head` and calls the production `pose_point`:

- `mid_kick_tail_curls_forward_to_the_bundle_within_a_pixel`: five channel values, 2 px ceiling,
  plus a direction assertion (tip forward and up from rest). Fails on the old rigid rotation.
- `leap_bite_head_follows_the_n2_chain_within_a_pixel`: six channel pairs, eye and snout, 2 px
  ceiling. Fails on the old bend at every non-rest pair.
- `the_jaw_cuts_a_hole_at_the_bundles_upper_corner`: `TIP_U == [0.9,0.1]`, no MOUTH-coloured
  fill, a three-point mouth contour in a layer fill, and even-odd parity showing a covered point
  left clear by the cut. Fails on the old corner and the old opaque fill.
- `src/visuals/tests/layers_dragon.rs::an_open_jaw_differs_from_a_shut_one` now asserts a tongue
  and no opaque mouth instead of the old MOUTH fill.
- `src/main.rs::dragon_scenes_publish_the_kick_and_bite_channels` proves the scenes publish
  `tail=0.5` and `jaws=0.8` with `|head|>0.79` through `sim::dragon::pose`.

All named tests pass; gate result below.

## Stills

Two smallest snap scenes were added (`SnapState::DragonKick`, `DragonBite`, `DragonPoseKind`,
`scene_dragon_pose`), registered in both `SNAP_STATE_TABLE` and `AppSpec.scenes`. The scene sets the
sub-state, kick timer and strike ramp on real units; the draw channels are published by the sim.

- `docs/research/screens/2026-12-15-dragon-kick.png`: 2560x1440 capture downscaled with
  `sips -z 720 1280` to **1280x720**. At 1x the tail is gathered forward and lifted at mid-kick,
  the head level.
- `docs/research/screens/2026-12-15-dragon-bite.png`: same capture path and size. The head turns
  down to the target, the jaw is open, the teeth sit inside it, and the gap between the jaws shows
  the white field, not an opaque mouth.

Both were taken with `RUNE_OPEN_INACTIVE=1` and `--snap <path> --snap-state=<name> --settle`.
Frontmost was `Brave Browser` before and after both captures. The rebuilt `target/debug/battle-draw`
is newer than every changed source file, so the stills show the new geometry.

## PARITY row 88

Both tables now carry the audit's 16.1/13.1/9.0 px numbers, the recomputed 0.21/0.01 px and exact
corner, the see-through cut, and the remaining deltas: shorter baked snout outside the cut, a
triangle instead of `sdTriRough`, and no fire glow from `pose.y`.

## Gate

`cargo fmt` then `cargo fmt --check`, then one unpiped `scripts/gate.sh` to
`/tmp/bd-dragon-pose-gate.log`.

`GATE_EXIT=0`

```
test result: ok. 1395 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 158.74s
test result: ok. 48 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 102.63s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

The warnings in the log are pre-existing unused imports and variables in files this work did not
touch. A format-only trim afterwards left the gap test file at the 200-line cap and
`cargo fmt --check` clean; the three gap tests were re-run and passed.
