# 2026-12-15 — the Giant's club: `v_pose.w` definition, reach and publication plan

Read-only audit. No source edits, captures, builds or commits.

## Verdict

The channel is publishable. Nothing at the snapshot layer forces a refusal: `cooldown`,
`state`, `stance.attack` and a per-tick animation integrator already exist, and
`SnapMotion` already carries renderer-facing channels integrated in the sim. But
`pose.w` alone will not fix row 87. During the blow the bundle zeroes `pose.w` and
drives the club from `pose.y` (`c3:22213`, shader `:2480-2483`), so both pose
components must be published; the front arm must follow the same angle; and a
bare Giant needs the wooden-club branch that `visuals/giant_club.rs` currently
omits. The fix is a specific two-channel change across six files, not a
one-line flag.

## 1. The bundle's channel

All shader line numbers below are inside the GLSL string on physical line
`c3:22213` of `docs/research/assets/c3e6031.pretty.js`. The GLSL declares
`pose.x` aim, `pose.y` attack pose (1 at the strike falling to 0), `pose.z`
dazed, `pose.w` signature move (shader `:587-589` comment). The texture packing
confirms the mapping: `Y[he + 9] = z.attack` and `Y[he + 11] = z.signature`
(`c3:26290`, `:26292`), i.e. `v_pose.y` and `v_pose.w`.

**What it drives.** For the Giant, `pose.w` is used once: the club's angle.
`giantClub` takes the fist point and angle and rotates the club's local frame
with `w = rot(g - fist, a)` (shader `:2210-2218`, `:22213`); the angle is a
GLSL `float` in radians, measured from +x, positive tipped down. The angle
itself is chosen in `giantBean` (shader `:2475-2483`):

```
float t = 1.0 - pose.y;
float rest = more.w >= 1.5 ? -1.05 : 0.5;
float a = pose.y <= 0.0 ? mix(rest, -2.6, pose.w)
  : t < GIANT_SMASH ? mix(-2.6, 0.55, (t / GIANT_SMASH) * (t / GIANT_SMASH))
  : t < GIANT_HOLD ? 0.55 - 0.06 * sin((t - GIANT_SMASH) / (GIANT_HOLD - GIANT_SMASH) * 3.14159)
  : 0.55 - 0.05 * smoothstep(GIANT_HOLD, 1.0, t);
```

`GIANT_SMASH = 0.15` and `GIANT_HOLD = 0.55` are fractions of the attack pose
(shader `:207-208`, `:214`, `:221`); the fist is
`GIANT_FIST = (0.62, -0.8)` at rest and `mix`es to `(0.45, -2.02)` as `a` goes
overhead (shader `:215-217`, `:2484-2487`). The same `a` turns the front arm
(`ogreArm(acc, g, shoulder, grip, ...)`, shader `:2503`) and the finger creases
(`along = (cos a, sin a)`, `:2505-2511`); the motion-blur smear uses the same
angles (`:2495-2499`). No other Giant part reads `pose.w` (the only other
`pose.w` hits in the GLSL belong to Sniper, Archer, Mage, Necromancer, sword,
katana, Cheetah, Frog and barrel branches).

**Range.** `pose.w` is clamped 0..1 (`V(t)`, `c3:23763`) and maps the club from
`rest` (`0.5` bare, `-1.05` carrying a tree) to `-2.6` overhead. Once
`pose.y > 0`, `a` runs `-2.6 -> 0.55` by `GIANT_SMASH`, dips no lower than
`0.49` while held, and settles at `0.5`. So the full drawn sweep is about
3.1 rad for a bare club (`0.5` to `-2.6`) and 3.15 rad through the smash
(`-2.6` to `0.55`).

**What the sim writes, and when.** The Giant's animation branch is
(`c3:24145-24153`):

```
} else if (m === j.c.Giant) {
  const t = x === y.a.Engage && a <= 0 ? V(1 - u.cooldown[i] / 0.6) : 0;
  ((this.windup[i] =
    a > 0 ? 0 : this.windup[i] + (t - this.windup[i]) * Math.min(1, 10 * this.frameDt)),
   (St = this.windup[i]));
}
```

`a` there is `u.attack[i]`, the same value packed as `pose.y`; it is set to 1
at the blow (`docs/research/data/unit_giant.js:435` for the swing) and decays
over `look.attack.time = 0.6 s` (`:67`, `c3:6159-6163`). The wind-up target is
non-zero only while the Giant is in `Engage`, has no active attack pose, and
`cooldown < 0.6 s`. Swing cooldown is `1.5 * rng(0.85, 1.15)` s
(`unit_giant.js:436`), so the ramp begins about 0.6 s before the next blow is
allowed; stomp uses `1.1 * rng(...)` (`:395`). Smoothing is 10/s, so at 60 Hz
the value trails its target: at 0.1, 0.3 and 0.6 s into the window it is about
0.07, 0.37 and 0.86. The next attack frame sets it to 0 outright, while the
shader snaps `a` to `-2.6` from `pose.y`. In other words `pose.w` is the
anticipation (club rises), `pose.y` is the strike (club falls). During the
swing proper `pose.w` is zero by construction, so publishing the wind-up
channel alone cannot move the club mid-swing.

## 2. Our pipeline

- `src/sim/giant_attack.rs:119-164` runs the sub-state machine;
  `giant_start.rs:64-69` sets the swing cooldown and `stance.attack = 1`;
  `giant_swing.rs:40-109` resolves the blow. None of them writes a wind-up.
- `src/sim/stance.rs:61-67,79-85` decays `attack` with `attack_time(def)`, whose
  default is **0.3 s for every brush** including the Giant; the bundle's Giant
  pose lasts 0.6 s. A faithful `pose.y` needs that value corrected.
- `src/sim/anim.rs:39-55,69-74` integrates mood (7/s) and sway once per tick;
  `src/sim/step.rs:24-36` calls it before any early return. This is the natural
  home for a 10/s wind-up integrator; `Unit::cooldown` (`unit.rs:26`), `state`
  (`:34`) and `stance.attack` (`stance.rs:44`) are all available.
- `src/sim/snapshot_motion.rs:16-65` is the row type. It carries `giant_lift`
  (`v_more.z`) and `giant_tree` (`v_more.w`) but no pose component at all.
  `snapshot_rebuild.rs:72-91` is its single exhaustive constructor.
- `src/battle/field.rs:147-190` copies the row into `visuals::Motion`;
  `src/visuals/motion.rs:56-125` defines `Motion` with `tree`, `lift` and no
  `windup` or `attack` component.
- `src/visuals/giant_club.rs:98-110` resolves the club angle only from `lift`:
  `TREE_REST = -1.05` tipped to `EAT_ANGLE = 0.06` while eating. There is no
  overhead or smash branch. `club()` at `:126-131` returns early when
  `m.tree == 0`, so a Giant without a tree draws no club whatsoever; the
  bundle's plain wooden club (GLSL `:2238-2243`) is absent. `ogreArm` has no
  counterpart outside `src/visuals/giant_hoist.rs`, which serves the other arm
  and reads `lift`.

So `w` is genuinely never published, and the bar to publishing it is ordinary
plumbing of the same shape as `mood`/`giant_lift`, plus the drawing branches.

## 3. Visible size

World px map 1:1 to CSS px (vertex shader `u_scale = (2/w, -2/h)` on
`c3:22213` physical line 22207; `src/lib.rs:1-2` is 1280×720). A Giant's body
radius is 19 px (`docs/research/data/unit_giant.js:8`, `assets/data/unit-stats.json`
Giant row; ±5% jitter), so one body radius in `Frame` is 19 px
(`src/visuals/frame.rs:47-58`) and its quad spans 114 px.

Club tip measured from the fist (the trunk end is 1.7 radii, its far edge 1.94;
a tree's boughs reach 1.97 and its canopy edge 2.3, GLSL `:2223-2233`,
`:2240-2241`), with the fist's own 23.4 px travel included:

| club point | L (radii) | rest → overhead | overhead → smash | frozen rest → bundle smash |
|---|---:|---:|---:|---:|
| bare tip centre | 1.70 | 81.1 px | 81.4 px | no club drawn when `tree == 0` |
| bare far edge | 1.94 | 90.0 px | 90.4 px | no club drawn when `tree == 0` |
| tree canopy centre | 1.90 | 53.2 px | 88.9 px | 51.8 px |
| tree outer leaf | 2.30 | 62.9 px | 103.8 px | 62.7 px |

The smash sweep is 3.15 rad (about half a turn), so the tip chord is almost
exactly twice its reach. At 1280×720 that is 52 to 104 px, 7-14% of screen
height and roughly half to one whole body width. It is plainly visible; the
`docs/research/captures/` stills show the tree club at its rest angle, not a
subpixel difference. The motion-blur smear (GLSL `:2495-2499`) and the arm
raise (`:2484-2487`, `:2503`) are lost with it.

## 4. Exact channel plan

1. `src/sim/stance.rs`: add a Giant attack time of 0.6 to `attack_time(def)`
   (`:61-67`), the bundle's `look.attack.time` (`unit_giant.js:67`).
2. `src/sim/anim.rs`: add `windup: f32` to `Anim` (`:39-55`); in `step`
   (`:69-74`) compute `target = state == state::ENGAGE && stance.attack <= 0.0
   ? (1.0 - cooldown / GIANT_WINDUP_WINDOW).clamp(0.0, 1.0) : 0.0` with
   `GIANT_WINDUP_WINDOW = 0.6`, then
   `windup = if stance.attack > 0.0 { 0.0 } else { windup + (target -
   windup) * (10.0 * dt).min(1.0) }`, the exact `c3:24145-24153` form. Gate
   the target on the Giant brush so other brushes keep their zero.
3. `src/sim/snapshot_motion.rs`: add `giant_windup: f32` (0..1) and
   `giant_attack: f32` (`pose.y`, the existing `stance.attack`) beside
   `giant_lift`, both 0 for every other brush.
4. `src/sim/snapshot_rebuild.rs:72-91`: publish the two new fields from
   `u.anim.windup` and `u.stance.attack`.
5. `src/battle/field.rs:148-190` and `src/visuals/motion.rs:56-125`: carry both
   into `visuals::Motion` and `Motion::REST`.
6. `src/visuals/giant_club.rs:98-110,126-160`: replace `pose(lift)` with the
   shader's angle table: `t = 1 - attack`; `rest = TREE_REST` when tree else
   `REST_PLAIN = 0.5`; `a = if attack <= 0 { mix(rest, -2.6, windup) } else if
   t < 0.15 { mix(-2.6, 0.55, (t/0.15)^2) } else if t < 0.55 { 0.55 -
   0.06*sin(...) } else { 0.55 - 0.05*smoothstep(0.55, 1.0, t) }`, with
   eating still mixing to `0.06`. Move the fist from `GIANT_FIST` to
   `(0.45, -2.02)` through `smoothstep(rest - 0.1, -2.2, a)` and feed the same
   `(a, fist)` to the front arm. Add the plain-club branch (`:2238-2243`) so
   `m.tree == 0` still draws a club, and the optional smear (`:2495-2499`)
   while `attack > 0` and `t < 0.23`.

Tests, all on built shapes or driven sim state, never on recorded values:

- `src/sim/anim_tests.rs`: windup is 0 while `attack > 0`, rises in the last
  0.6 s of cooldown in `ENGAGE`, and stays 0 in `CHARGE` or with a long
  cooldown; assert the 10/s lag after a known number of 1/60 ticks.
- `src/sim/stance_tests.rs`: a Giant's `stance.attack` reaches 0 after 0.6 s,
  not 0.3 s.
- `src/sim/snapshot_tests.rs`: extend `the_animation_rows_are_index_parallel`
  with both new fields at seeded non-zero values and a zero neighbour.
- `src/visuals/tests/giant_carry.rs`: draw a tree club at `windup = 0` and
  `windup = 1` and compare canopy-fill centroids or extents; draw at
  `attack = 1` (t=0, overhead), `attack = 0.85` (t=0.15, smashed) and assert
  the built wood path occupies different halves of the frame; assert a bare
  Giant now draws the wooden club colour.
- `src/battle/field_unit_tests.rs` or a small new fixture: the field copies
  `SnapMotion::giant_windup`/`giant_attack` into `Motion`, so the chain reaches
  the paint pass.

Do not edit `PARITY.md`; the proposed row text is below.

## 5. Proposed row 87 text

> stomp, swing, hurl, tree carry/hoist and the throw present; the hoist/throw
> arm and the carried tree follow `SnapMotion::giant_lift`/`giant_tree`. The
> club's anticipation and smash arc are missing: the bundle raises it from
> rest to `-2.6` with `v_pose.w` (cooldown wind-up, 10/s, only in the last 0.6 s
> of cooldown while `Engage` with no active attack) and then drives it
> `-2.6 -> 0.55` from `v_pose.y` (`attack`, 0..1 over 0.6 s, `GIANT_SMASH`
> 0.15, `GIANT_HOLD` 0.55); neither reaches `SnapMotion`, and
> `visuals/giant_club.rs` draws no club at all when `giant_tree == 0`. A Giant
> at 19 px radius loses a 52-104 px tip sweep and its arm lift at 1280×720.
> Publishable: add `SnapMotion::giant_windup`/`giant_attack`, the Giant's 0.6 s
> attack time and the shader's angle/fist table in `giant_club.rs`, plus the
> plain wooden club branch (`docs/reports/2026-12-15-giant-club-channel.md`).
