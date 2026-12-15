# 2026-12-15 — the Slime's squash: one inverse pair versus the bundle's pulse and coil

Read-only audit. No source edits, no captures, no cargo or build.

## Finding

The row 85 algebra is a transcription error in `PARITY.md`, not a code difference in the squash law.

The bundle's `sizeY = gt * (1 - 0.5 * vt)` (`docs/research/assets/c3e6031.pretty.js:24180`) is
write-only. The only two occurrences of the identifier in the whole bundle are its declaration at
`:23804` and that assignment at `:24180`; nothing reads `z.sizeY`. The drawn height instead comes
from `ce` at `:26215-26227`, which divides by `ne = z.sizeX = gt * (1 + vt)` (`:26205`). So the
bundle draws the same inverse pair we draw: x by `gt * (1 + vt)`, y by `1 / (gt * (1 + vt))`.

The real divergence is the walking pulse we add on top (`GAIT_BOUNCE = 0.12`). The bundle's Slime
has `gait.bounce = 0` (`:18744`), so its `gt` pose multiplier is `1` outside the hop; ours multiplies
by `1 + 0.12 * stride * (0.5 - 0.5 cos(2 * phase))`. That is already recorded as a deliberate
improvement in `PARITY.md:207`; it is not an algebraic error.

## The bundle's exact expressions

Pose pass (`docs/research/assets/c3e6031.pretty.js`):

- `:18744` — Slime look: `gait: { stride: 100, sway: 0, shift: 0, bounce: 0 }`.
- `:23971` — `lt = 0.5 - 0.5 * Math.cos(2 * this.phase[i])`.
- `:23979-23982` — `gt = 1 + l.bounce * st * lt * A * (ct ? 1 - S : 1) - (ct ? 0.04 * S * st * lt : 0)`.
  For the Slime `l.bounce = 0` and `S` (limp) is normally 0, hence `gt = 1` while walking.
- `:23983-23988` — `vt = 0.07 * V((it - 1.1 * c.walkSpeed) / Math.max(1, c.maxSpeed - 1.1 * c.walkSpeed))`,
  clamped to `[0, 1]` by `V`, so `vt <= 0.07`.
- `:24102-24108` — hop modification of that `gt`: in the air
  `gt *= 1 - 0.12 * Math.sin(Math.PI * e)` with `e = (time - hopStart) / D.c`; otherwise
  `gt *= 1 + 0.12 * V(1 - (timer - time) / 0.14) + 0.22 * V(1 - (t - D.c) / 0.16) * (hopStart > 0 ? 1 : 0)`.
- `:24179-24180` — `this.sizeX = gt * (1 + vt)`, `this.sizeY = gt * (1 - 0.5 * vt)`.
  `sizeY` is never read again.

Draw pass, from the same pose record `Y`:

- `:26003` — `const gt = P[i]`, where `P` is `u.radius` (destructured at `:25825`). The outer `gt`
  in the draw expressions is the field radius, not the pose multiplier.
- `:26205` — `const ne = nt === j.c.Slime ? z.sizeX : 1`.
- `:26215-26227` —
  `re = ne * (1 + 0.08 * z.duck) * (1 + 0.05 * Vt) * se * (1 + 0.06 * te) * (1 - 0.6 * oe)` and
  `ce = (((1 - 0.17 * z.duck) / ne) * (1 - 0.07 * Vt) * (1 - 0.1 * te)) / Math.sqrt(se) * (1 + oe)`.
- `:26271` — `Y[he + 3] = 3 * gt * wt * re * de` (quad half-width in px).
- `:26277` — `Y[he + 4] = 2 * gt * ce * de` (quad half-height in px).

For a Slime at rest or walking, `duck = Vt = te = oe = 0`, `se = 1` and `de = 1`, so these reduce
to `sx = re = gt_pose * (1 + vt)` and `sy = ce = 1 / (gt_pose * (1 + vt))`. The pulse is absent.

## Ours

- `src/battle/effects/squash.rs:27-48` — `coil = 1 + 0.12 * clamp01(1 - (timer - time) / 0.14)`
  and `hop_squash`: `1 - 0.12 * sin(PI * t / HOP_TIME)` in the air (`HOP_TIME = 0.32`,
  `sim/slime.rs:23`), otherwise `coil + 0.22 * clamp01(1 - (t - HOP_TIME) / 0.16)` after a hop.
  This is the same `gt_pose` as `:24102-24108`.
- `src/visuals/frame.rs:85-91` — `slime_gait`:
  `self.squash *= (1 + 0.12 * stride * pulse) * (1 + 0.07 * stride)` with
  `pulse = 0.5 - 0.5 * cos(2 * phase)` and `GAIT_COIL = 0.07` (`frame.rs:22-25`).
- `src/visuals/frame.rs:104-109` — `at`: `x * squash`, and `y` scaled by `1 / squash` about
  `BODY_LIFT = 1.345`. That is the inverse pair, matching `re`/`ce`.
- `src/visuals/draw.rs:88-92` — `f.jelly(m.sway).squash(m.squash).slime_gait(m.walk_phase, m.stride)`.
- `src/battle/field.rs:155-161` — `stride` is binary 0 or 1 from pose/state; `:194` sets
  `quad = 6.0 * u.radius`, so one body radius is `r = 8.63` px for a field Slime (`frame.rs:50`).

## Evaluated factors and pixels

`H` is the hop factor, `s` our stride, `p` our pulse, `vt` the bundle's coil drive. Bundle:
`sx = H * (1 + vt)`, `sy = 1 / sx`. Ours: `k = H * (1 + 0.12 * s * p) * (1 + 0.07 * s)`,
`sx = k`, `sy = 1 / k`. Pixel columns use `r = 8.63` px per body radius; the body spans +-3 radii
across and +-2 radii up, so `halfX = 3 * r * delta_sx` and `halfY = 2 * r * delta_sy`.

| moment | H | vt | s,p | bundle sx / sy | ours sx / sy | delta sx / dy per radius | drawn halfX / halfY delta |
| --- | --- | --- | --- | --- | --- | --- | --- |
| rest | 1 | 0 | 0,0 | 1 / 1 | 1 / 1 | 0 / 0 px | 0 / 0 px |
| walk, coil cap, pulse peak | 1 | 0.07 | 1,1 | 1.070000 / 0.934579 | 1.198400 / 0.834446 | +1.108 / -0.864 px | +3.324 / -1.728 px |
| mid-hop, no stride | 0.88 | 0 | 0,0 | 0.880000 / 1.136364 | 0.880000 / 1.136364 | 0 / 0 px | 0 / 0 px |
| mid-hop, striding, coil cap | 0.88 | 0.07 | 1,1 | 0.941600 / 1.062022 | 1.054592 / 0.948234 | +0.975 / -0.982 px | +2.925 / -1.964 px |
| landing, no stride | 1.22 | 0 | 0,0 | 1.220000 / 0.819672 | 1.220000 / 0.819672 | 0 / 0 px | 0 / 0 px |
| landing, striding, coil cap | 1.22 | 0.07 | 1,1 | 1.305400 / 0.766049 | 1.462048 / 0.683972 | +1.352 / -0.708 px | +4.056 / -1.417 px |

At rest, mid-hop and landing with no stride the two laws are identical to the last digit. The
jelly wobble (`frame.rs:64-68`, `SLIME_WOBBLE = 0.32`) shears and stretches both bodies by the
same `wob = 0.32 * sway`, `stretch = 1 / (1 - 0.5 * |wob|)`, so it adds no difference: at sway
`+-0.9` the same `stretch = 1.168` multiplies the walk-cap numbers in the second row.

Does the difference exceed 1 px? Yes, while walking. Per body radius it crosses 1 px on x at
`pulse > 0.902` (delta `1.108 * p` px), but on the drawn half-width it crosses 1 px at
`pulse > 0.301` (delta `3.324 * p` px), and on the drawn half-height at `pulse > 0.579`
(delta `1.728 * p` px). At mid-hop striding the per-radius deltas are just under 1 px, yet the
drawn half-width and half-height still differ by 2.93 px and 1.96 px. With `stride = 0` there is
no difference at all. At the coil cap the extra pulse is `12%` of `1 + vt`, not `3%`.

## Verdict

No source change. Nothing to transcribe: our inverse pair is the bundle's drawn law. The
`PARITY.md` algebra is wrong and the recorded `3%` figure is not a property of the code.

Proposed row 85 text:

`| 85 | Slime leap and squash | differs (deliberate pulse) | hop squash, jelly and coil match the bundle; its sizeY = gt*(1-0.5vt) is write-only, and the drawn y is ce = 1/ne = 1/(gt*(1+vt)), the same inverse pair ours uses. Ours adds a walking pulse 1+0.12*stride*(0.5-0.5cos(2*phase)) where the reference gait.bounce is 0, and uses binary stride in place of the speed ramp: at radius 8.63 that is up to 3.32 px wider and 1.73 px shorter per half-extent at the coil cap; accepted improvement (docs/reports/2026-12-15-slime-squash-audit.md) |`

The same `3%` claim is repeated at `PARITY.md:166` and `:218` and should be corrected with it.
`PARITY.md:207` already states the pulse is deliberate and stays as written.
