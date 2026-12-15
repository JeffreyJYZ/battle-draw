# 2026-12-15: the Slime should not bounce while it walks

No commits, no pushes. No capture: no snap scene fields a walking Slime.

## Where the pulse came from

`src/visuals/frame.rs` `slime_gait` multiplied the frame's whole-body squash by
`(1 + 0.12 * stride * pulse) * (1 + 0.07 * stride)`, with `pulse = 0.5 - 0.5 * cos(2 * phase)`.
`src/visuals/draw.rs:89-92` called it only for `BRUSH_SLIME`, after `jelly(sway)` and
`squash(hop)`. `Frame::at` scales x by that squash and y by its inverse about `BODY_LIFT`,
which is the bundle's drawn pair `re = ne * (...)` and `ce = (...) / ne`
(`c3e6031.pretty.js:26215-26227`). The bundle's `sizeY = gt * (1 - 0.5 * vt)` at `:24180`
is write-only, so there was no algebra to transcribe.

The bundle's Slime look is `gait: { stride: 100, sway: 0, shift: 0, bounce: 0 }`
(`:18744`). With `bounce = 0`, `gt = 1` while walking (`:23979-23982`); only the speed coil
`vt <= 0.07` (`:23983-23988`) changes its drawn width. Our binary stride stands in for
that speed ramp and was kept.

The bounce term was deleted, not zeroed behind a per-brush parameter: only `BRUSH_SLIME`
ever called `slime_gait`, so a retained amplitude with no production caller was dead code.
`GAIT_BOUNCE`, `SLIME_GAIT_BOUNCE`, the pulse expression and the bounce argument are gone.

## Per-brush bounce check

Bundle `gait.bounce` is zero for Piranha (`:5248`), AntHill (`:15063`), Slime (`:18744`),
Barrel (`:18149`), Frog (`:19614`), Snake (`:20842`) and Tree (`:23511`). Every other
gait entry in the bundle is nonzero, from 0.01 to 0.07.

Our port carried one stride-bounce amplitude, the `0.12` above, applied to Slime and to no
other brush. So Slime is the only brush with bundle zero and ours nonzero. Piranha,
AntHill, Barrel, Snake and Tree never enter `slime_gait`, the Frog has no brush in this
port (rows 35 and 86), and no other brush ever got the pulse. Nothing else needed a fix.

## What changed

- `src/visuals/frame.rs`: `slime_gait(_phase, stride)` (`:84-91`) now applies only
  `1 + GAIT_COIL * stride`. The `_phase` name records that the bundle's pulse phase is inert
  for a brush whose `gait.bounce` is zero. `GAIT_COIL = 0.07` (`:23`) and its corrected
  comment stay; both bounce constants and the pulse expression are deleted.
- `src/visuals/draw.rs:91`: the Slime call is `f.slime_gait(m.walk_phase, m.stride)`.
  Jelly, hop squash and the forward coil are untouched.
- `tools/geom` was not changed: it carries per-brush reach and lift (`walk.ts:40-64`)
  but no gait-bounce data, so there was nothing to regenerate.
- No edits to `src/ui`, `src/app_view.rs`, terrain, ice or water modules.

With the pulse gone, a walking Slime at the coil cap draws `sx/sy = 1.070 / 0.934579`,
the bundle's pair. At rest, mid-hop and landing with stride zero the two laws were already
identical to the last digit.

## Test

`src/visuals/tests/slime.rs` (182 lines, under the 200-line cap). The production test
`a_walking_slime_keeps_its_shape_between_stride_phases` (`:69-83`) drives `draw_moved`
through `draw_unit_pose` and checks three things:

- two stride phases at full stride paint identical bounding boxes, so no pulse remains;
- the walked body is still wider than the resting one, so the coil survives;
- phases at stride 0 all equal the plain rest draw, so the frame is untouched.

No test of a bouncing brush was kept: no brush takes that path now.

## Capture verdict

No snap scene fields a Slime. `push_demo_drawing` stamps brushes 0, 2, 22 and 28;
`push_team_many_brushes` uses 0 through 7; `scene_bestiary` uses 20, 6, 12, 16, 0, 22 and
28; `scene_kit_field` uses 4, 7, 18 and 21. The palette states are editor chips, not
walking units. No capture was taken and nothing was added; the test carries the proof.

## Corrected rows

- `PARITY.md:111`, row 85 in both tables: the inverse pair is the bundle's drawn law, its
  `sizeY` is write-only, the walking pulse is now off (bundle `gait.bounce = 0`), and the
  old divergence measured +3.32/-1.73 px on the drawn half-extents at the coil cap,
  +2.93/-1.96 px mid-hop and 0 px at rest.
- `PARITY.md:166` and `:218`: the "about 3%" claim is corrected with the same measured
  pixel figures and the withdrawn pulse.
- `PARITY.md:207`: the walking pulse is recorded as withdrawn on 2026-12-15, not as a
  standing deliberate improvement.

Both row 85 statuses stay `differs`: binary stride still stands in for the bundle's
speed ramp. Row count (124) and the status buckets are unchanged, so no script-check of a
status change was needed.

## Gate

- Gate 1, `/tmp/bd-slime-gate.log`: `GATE_EXIT=0`. It gated the intermediate, parameterised
  version, superseded by the deletion above.
  - `test result: ok. 1384 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 73.47s`
  - `test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 46.95s`
  - `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`
- Gate 2, `/tmp/bd-slime-gate2.log`: `GATE_EXIT=0`, final code with the pulse deleted.
  - `test result: ok. 1383 passed; 0 failed; 17 ignored; 0 measured; 0 filtered out; finished in 87.53s`
  - `test result: ok. 47 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 68.97s`
  - `test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s`

Gate 2 has one fewer lib test than gate 1 because the live-bounce test was removed. No
warning names any of the three source files or the test module.
