# 2026-12-15 — Dragon leap/kick drawn pose: measured pixel gap

Read-only audit of PARITY row 88. No source edits, no build, no new captures.

## Method

- Field body radius: `quad = 6 * u.radius`, `r = quad / 6` (`src/battle/field.rs:200`, `src/visuals/frame.rs:48,93-95`). Dragon `u.radius = 19` px (`unit-stats.json`, confirmed by `src/visuals/tests/layers_dragon_pair.rs:16` and `src/visuals/tests/risen_eyes.rs:100`). All gaps below are in body radii x 19 px, at 1x.
- Bundle shader is one escaped JS string at `docs/research/assets/c3e6031.pretty.js:22213`; citations below as `shader:NNNN` are line numbers after unescaping that string (read-only extraction, no build).
- For each feature, compare the bundle's channel-driven position with our drawn position at the same `at()` channel value. Both share the same rest geometry: our baked tail tip `(-2.91,-0.4)` and eye `(1.72,-2.485)` (`assets/data/unit-geometry.json`, brush 21) equal the bundle's rest tail joint `(-2.900,-0.400)` and rest eye `(1.720,-2.485)`. Idle wave/sway is small, time-based and common to both, so it is set aside; the numbers isolate the pose approximation.

## 1. The bundle's cut and rebuild (shader:22213 string)

Channels `at(t,i)` (`c3:2035-2070`): during a leap `wings=1, flap=1, jaws=0.8` (while `attack>0`), `tail=0`; during the kick `wings=0.35, flap=0, tail=1-e/F` (F=0.9 s), `jaws=sin(pi*attack)`, `head=0`. So a kick bite has `jaws=0`; `jaws>0` with a head turn happens only on the leap bite.

- **Tail rebuild** (`shader:1363-1389`): 8 joints, `s=k/8`, `prev=(-0.95,-1.2)`, `tswing=sin(swing*pi)`, each joint
  `p = (-0.95 - 1.95*s*(1 - 0.35*tswing), -1.2 + 0.8*s - 0.9*tswing*s^2 + wave)`, radii `r0=0.34*(1-0.85*(s-0.125))`, `r1=0.34*(1-0.85*s)`, tapered `sdTaper` between consecutive joints, then a spade triangle at `tip=prev` with corners `(0.05,-0.02), (-0.3,-0.24), (-0.32,0.18)`. Sweeping does two things: it shortens the horizontal reach by `(1 - 0.35*tswing)` and lifts by `-0.9*tswing*s^2`; the tip curls forward (toward +x) and up.
- **Head chain** (`shader:1395-1408`): `n0=(0.65,-1.45)`, `n1=mix((1.05,-2.05),(1.15,-1.75),jaws)`, `n2=mix((1.45,-2.35),(1.7,-1.95),jaws)`, then `n1=n0+rot(n1-n0, -pitch*0.55*0.6)`, `n2=n0+rot(n2-n0, -pitch*0.55)` (`DRAGON_NECK=0.55`). Head frame `h = rot(g-n2, -0.15*jaws + pitch)/DRAGON_HEAD`, `DRAGON_HEAD=1.35`. The head geometry is fixed in `h`; moving it is a translate with `n2` plus a rotation by `-0.15*jaws+pitch` about `n2`.
- **Jaw cut** (`shader:1434-1449`): `gape=0.55*jaws`, `tipU=(0.9,0.1)`, `tipL=HINGE+(cos(gape)*0.76+sin(gape)*0.01, sin(gape)*0.76-cos(gape)*0.01)`, `HINGE=(0,0.17)`. The mouth is triangle `sdTriRough(h, HINGE+(-0.06,-0.03), tipU, tipL)`, cut see-through with `acc *= 1 - clamp(0.5 - gap/aa, 0, 1)` (removes far wing/neck/body behind it) and optionally filled with fire glow from `pose.y`.

## 2. Ours

- Channels: `src/sim/dragon_pose.rs:34-64` (same values); `src/visuals/dragon_beat.rs:31-59` resolves `tswing=sin(tail*pi)`, `pitch=head`, `jaws`, and a time-driven wingbeat/lift.
- Tail/head bend: `src/visuals/dragon_warp.rs:21-60`. Tail: rotate every body point with weight `smoothstep(-1,-1.6,x)` about `(-0.95,-1.2)` by `-0.5*tswing` — a rigid rotation that preserves the tail's rest length and sweeps the tip **outward** (-x). Head: rotate about `n0=(0.65,-1.45)` by `-0.55*pitch*w`, then about `n2` by `+pitch*hw`. There is no translation of head points with the jaws-driven `n2` shift `(0.25*jaws, 0.4*jaws)` and no `-0.15*jaws` term (our warp skips the head entirely when `pitch==0`).
- Jaw: `src/visuals/dragon_jaw.rs:50-114`. Uses the bundle's `tipL` formula, but upper corner `tip_u=(0.56,0.02)` vs bundle `(0.9,0.1)` (the comment there notes our drawn snout reaches 0.56 in `h` vs the shader's 0.9). `MOUTH` is an **opaque fill** over the closed jaw, not a cut; `TONGUE` has no fire glow. A vector fill cannot cut, as the row says.

## 3. Pixel gap at the pose extremes (19 px radius)

**Tail tip** (bundle joint 8 vs our warped baked tip, both from rest `(-2.91,-0.4)`):

| `tail` channel `c` | `tswing` | bundle tip | ours | gap |
|---|---|---|---|---|
| 0 (kick start/end) | 0 | (-2.900,-0.400) | (-2.910,-0.400) | 0.2 px |
| 0.25 | 0.707 | (-2.417,-1.036) | (-3.066,-1.128) | 12.4 px |
| 0.5 (mid-kick) | 1 | (-2.218,-1.300) | (-3.054,-1.438) | **16.1 px** |

Peak at `tswing=1`, i.e. `tail=0.5`, about 0.45 s into the 0.9 s kick. It returns to 0.2 px at `tail=0` and `tail=1` (`sin(pi)=0`). The bundle curls the tip forward and up; ours swings it further out (-x). Opposite directions, so the gap is not just a magnitude error.

**Head position** (bundle head-frame transform vs our bend, same rest points):

| channels | eye gap | snout gap |
|---|---|---|
| jaws=0, pitch=0 (rest) | 0.0 px | 0.0 px |
| jaws=0, pitch=0.4 | 3.3 px | 8.3 px |
| jaws=0, pitch=0.8 | 6.3 px | 8.8 px |
| jaws=0.8, pitch=0 (bite, no turn) | 6.5 px | 5.7 px |
| jaws=0.8, pitch=0.4 | 9.7 px | 12.7 px |
| jaws=0.8, pitch=0.8 (max leap bite) | 12.3 px | **13.1 px** |

Peak in the leap bite at max head turn (`head` clamps to 0.8, `jaws=0.8`). At rest the gap is zero, so all of it is channel-driven. Cause: our bend rotates head points about `n0`, while the bundle translates them with `n2` and rotates the head frame by `-0.15*jaws+pitch`.

**Jaw opening**: upper mouth corner is `(0.9,0.1)` in the bundle, `(0.56,0.02)` ours: 0.472 radii = **9.0 px** separation (for any `gape`). Lower tip uses the same formula in both. Mouth height is ~2.1 px smaller in ours, and ours is opaque where the bundle cuts a see-through hole. The 9 px is inherited from our shorter baked snout (an accepted baked-geometry choice), but the cut-vs-fill difference is structural.

## 4. Verdict

The approximation is **not** within a pixel or two. Three concrete gaps, all channel-driven, all visible at 1x:

1. **Tail sweep (kick, `tail` channel): 16.1 px at mid-kick**, wrong direction. The rigid `-0.5*tswing` rotation cannot reproduce the bundle's `(1-0.35*tswing)` shortening and `-0.9*tswing*s^2` lift. Fix: rebuild the 8-joint chain (or at least apply the x-shortening) on the tail loops instead of a rigid rotation.
2. **Head (leap, `jaws`+`head` channels): up to 13.1 px at the bite's max turn.** The bend omits the head translate with `n2=(0.25*jaws,0.4*jaws)` and the `-0.15*jaws` frame rotation. Fix: apply the bundle's head-frame transform to the head/eye/horn layers.
3. **Jaw cut: 9.0 px upper-corner gap + opaque fill vs see-through cut.** Mostly inherited from the shorter baked snout; the fill cannot read as a hole.

Phase peaks: tail at mid-kick; head and jaw through the leap bite, peaking at max head turn. A still **can** show all three, because they are functions of the pose channels, not of the clock (the wingbeat/lift is time-driven and one still only freezes one beat). Existing captures are wing-focused and do not pin a bite or a mid-kick tail, so none was used as visual evidence; no new capture was made.

## Proposed row 88 text

Detail row (currently line 114):

> `all five at() channels are drawn: far and near wings with the flap beat, jaws, tail sweep and head turn; the shader's 8-joint tail rebuild and n2 head chain are approximated by a rigid bend of the baked body: ~16 px at mid-kick (tail=0.5), up to ~13 px at the leap bite's max head turn, and a 9 px jaw corner (ours h=(0.56,0.02) vs shader (0.9,0.1)), at 19 px radius. The mouth is an opaque fill, not the shader's see-through cut`

Decision row (currently line 167):

> `differs — measured, not accepted by the rule: the bend/cut approximation leaves a 16 px tail, 13 px head and 9 px jaw gap at 19 px radius (1x), not feature-equivalent; worth fixing on the tail and head channels`

(Not applied: PARITY.md is untouched per the brief.)
