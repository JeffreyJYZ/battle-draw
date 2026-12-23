# Ninja brain: smoke hop, dash corridor, shuriken fan and melee bite

Branch `fix/ninja-brain`, based on `bfa3c1c` (current main content plus steam/conceal).
Bundle read directly: `docs/research/assets/c3e6031.pretty.js`.

## Result

The Ninja now runs its own extracted brain and carry hook instead of the generic
state machine:

- `src/sim/ninja.rs` — `Ninja` per-unit state, constants, `init`, the `carry`/`brain`
  dispatch, `stunned`, state write, speeds, line of sight and target validation.
- `src/sim/ninja_brain.rs` — `O.brain` (`:22910-23080`).
- `src/sim/ninja_carry.rs` — `O.carry` and the corridor sweep (`:22843-22909`, `:22850-22902`).
- `src/sim/ninja_helpers.rs` — smoke bomb, hop flee goal, dash and melee spacing.
- `src/sim/ninja_shuriken.rs` — the fan and one shuriken spawn.
- `src/sim/ninja_blow.rs` — the shared `r.p` push and `r.g` credit.
- Tests: `src/sim/ninja_tests.rs`, `ninja_shuriken_tests.rs`, `ninja_carry_tests.rs`,
  `ninja_test_util.rs`, plus a `Smoke` arm test in `src/battle/effects/puff_tests.rs`.

Wiring: `UnitKind::Ninja` in `unit_kind.rs`; `Unit::ninja` in `unit.rs`, `unit_mk.rs`
and `spawn_unit.rs`; `pub mod ninja` in `mod.rs`; the pre-stun carry hook, the stun arm
and the brain dispatch in `step.rs`; the appended init pass in `battle_setup.rs`;
`Smoke` in `dust.rs`, `effects/kinds.rs`, `effects/puffs.rs`, `effects/draw.rs` and
`effects/dust.rs`; shuriken identity in `projectile_owner.rs`, its hit sound in
`projectile_step.rs`, its snapshot tag in `snapshot_rebuild.rs` and its draw in
`field_projectiles.rs`.

## Exact behaviour

**Init** (`:22835-22842`), three draws per Ninja in spawn order, appended after every
existing brush's draws: `cooldown = next()*0.65`, `aimX = time + 1*next()`,
`aimY = time + 0.4*next()`, then `hopStart = -Infinity`, `subState = 0`.

**Brain** (`:22910-23080`). A leaping body returns before anything, so its dash
velocity carries it. Otherwise the goal is cleared, the stun arm keeps the heading,
then `e = r.z` and `n = time`. The smoke bomb fires once when `!(subState & 1)`,
`hp <= 0.4*maxHp`, a target exists and it is closer than 140 px: it sets bit 1,
stamps `hopStart`, adds `SteamField(x, y, 48, 3.5, time)`, six `Smoke` puffs at
`(x + 10 cos a, y + 8 sin a)` with `a = e/6*TAU + 0.4*signed()` and size 1.4, emits
`Steam` at 1.4 and clears the target. For 1.6 s after it, the state is Advance and
the goal is the negated threat vector at `runSpeed` (away from the target only when
that vector is zero). Flee is `r.l` (`flee_goal`). No target runs `h.a(walkSpeed, 4)`
then Idle. With a target, the distance `w` against the radii sum `k` decides:
dash when line of sight, `n >= aimX`, `w <= 115` and `w - k >= 18`; shuriken when
line of sight, `n >= aimY` and `115 < w <= 190`; melee otherwise. The dash clamps its
destination by the body radius against the field, refuses on a wall raycast or a solid
destination, then sets `v = (dest - pos)/0.18`, heading and face, `leaping = 1`,
`timer = time`, clears bits 2 and 4, writes Charge, stores `home`, adds one Dust puff
at `heading + PI` with size 0.7 and sets `aimX = time + 6 + signed()`. The fan leads
the target by `c = w/520`, throws three shurikens at `lead + 0.12*(k-1) + 0.04*tri()`,
each speed 520, life `228/520`, damage 6, penetration 0, from `pos + dir*radius`;
then `Throw` at 0.6, `face = lead`, bit 4 set, attack pose, `aimY = time + 1.8 +
0.4*signed()`. After either arm the brain writes Charge below 172.5 else Advance,
and `y.a` then writes Advance, walks at `runSpeed` and faces only with line of sight
(so the Charge write is dead, exactly as in the bundle). Melee writes Engage and the
face angle, runs the `x.a` spacing goal, and returns on `cooldown > 0` or
`|angle(heading, face)| > 0.7`. Otherwise it applies `16 + 3*signed()` damage through
the shield multiplier, a `55*m` push and `0.1*m` stun along the direction, credit,
a `Strike` at `m >= 1`, clears bit 4, sets the attack pose and
`cooldown = 0.65 + 0.2*next()`.

**Carry** (`:22843-22909`): at `elapsed >= 0.09` it sweeps once; at `elapsed >= 0.18`
it lands with `vel *= 0.2`, clears the goal and adds a Dust puff of size 0.6. The sweep
runs from `home` to `home + vel*0.18` and tests hostile grounded bodies within
`radius + 0.5*attacker.radius + 6` of the segment, up to two: each gets 16 damage, the
`70*m` push and `0.25*m` stun from the rotated direction, credit, a `1.2` Strike at
`m >= 1` and a Spark puff; then the shuriken mark clears, the attack pose sets and the
cooldown becomes `max(cooldown, 0.65)`.

## Bundle verification and brief corrections

Every line range in the brief was checked against the bundle. Correct: the Ninja
block `:22786-23080`, the carry hook `:6166-6168`, the projectile kind `:12587`
(`Shuriken: 5`), the shape id `:10751` (`Shuriken: 47`), the draw arm `:28147-28158`
and the hit-sound test `:6399`.

Corrections to the brief:

1. `r.w` is called a "smoke/steam helper", but it is the **Spark** puff plus an oil
   ignite roll (`at`, `:11246-11253`); it emits no smoke and no steam. The smoke
   cloud comes only from `t.steam.add` and the six `Smoke` puffs.
2. `x.a` is described as an "aim/knock helper"; it is the melee **crowd-spacing
   strafe** (`S`, `:13157-13170`), reading `attackers`, `detour` and the attack pose.
3. The shuriken spawn is said to carry "faction/owner/gen". The port's projectile has
   team and owner, but no owner generation; `owner_of` checks liveness instead
   (`:3615-3616`).
4. "cap 32 hostile bodies" is the bundle's scratch-array size for `queryRadius`, not
   a rule about reachable victims; the bundle truncates its candidate list at 32.
5. `r.g` is "credit" but also plays the `Block` sound and adds a Spark puff
   (`:11254-11266`).

A prior note in `projectile_owner.rs` claimed `:6399` identified the Archer's arrow;
it is the Shuriken hit-sound test, and the doc is corrected.

## Recorded representations and divergences

- The port stores no projectile kind enum. A shuriken is identified by its extracted
  `penetration == 0` (`:23051`), which no other spawn produces; every other shot
  starts at 1 or more and deflection only halves it. The hit sound (`ArrowHit` at
  0.5) and the snapshot tag read that.
- The shuriken draw is a simplified spinning star: exact position (8 px above the
  ground), spin `28 * elapsed` and a ground shadow. The bundle's two quads and the
  ring-slot phase are approximated; the star shape is not the bundle's SDF.
- `r.B`'s perch redirect has no counterpart: the bundle's perch is a Tree body, while
  this port keeps trees as terrain, so a blow lands on the climber (as in
  `cavalry_x`).
- No `attackers` array exists; the spacing helper uses the live count of bodies
  targeting the victim. No `detour` field exists, so the extracted parity fallback
  `1 & i ? 1 : -1` is used.
- The oil ignite roll in `r.g`/`r.w` is skipped (no oil field).
- The corridor walks bodies in index order instead of the bundle's grid order, and
  the bundle's 32-candidate cap is not applied.
- The brain writes `facing` (the port's one angle) where the bundle writes `face`,
  keeping `heading` for the melee angle gate by reading it before the write.
- Spawn failure in the fan is unreachable here (the projectile store is an unbounded
  `Vec`), so the `break` is kept but cannot fire.

## Tests

21 Ninja tests, all through production paths: init draw order (bits), smoke
trigger/one-shot/steam/six puffs/target clear/run away, the 1.6 s window, a stunned
body holding heading and not dashing, Flee from the threat vector, targetless Idle,
steam concealment with an outside-point control, dash start/clamp/wall refusal/18 px
gap/aim clock/landing speed/no steering mid-leap, the two-hit corridor with push and
stun, fan size/angles/RNG order/life/speed/penetration/sound/cooldown, lead on a moving
target, the 190 px cap, melee damage/push/stun/pose/cooldown, the heading gate and the
cooldown gate. The `Smoke` draw arm is pinned against the bundle formula in
`puff_tests`.

## Fail-on-old

Each round neutralised one production line, ran one targeted test, then restored the
file from a copy. The sha256 before and after the restore are identical in every
round.

| Round | File | Neutralised | Test | Result | sha256 before = after |
|---|---|---|---|---|---|
| 1 | `src/sim/step.rs` | `super::ninja::brain(...)` call | `a_wounded_ninja_with_a_close_target_drops_smoke_and_runs` | FAILED | `ecd577c786c5c057ff15b4534251a42eb3b2a98cbfab305bd4472664586c8add` |
| 2 | `src/sim/step.rs` | `super::ninja::carry(w, i)` call | `the_corridor_sweep_bites_at_most_two_bodies_and_pushes_them` | FAILED | `ecd577c786c5c057ff15b4534251a42eb3b2a98cbfab305bd4472664586c8add` |
| 3 | `src/sim/ninja_brain.rs` | `hp <= HOP_HP*maxHp` to `hp <= 0` | `a_wounded_ninja_with_a_close_target_drops_smoke_and_runs` | FAILED | `f71ca8e0d99c61c3d416cc0e238c67e9db2cd46bf6eea1815d27d4c2545d876e` |
| 4 | `src/sim/ninja_shuriken.rs` | `FAN = 3` to `2` | `the_fan_throws_three_shuriken_with_the_exact_angles_and_rng_order` | FAILED | `1698b04da501cf3d269753bea8a2ec1b9bcf1081f92854656aec71565873e038` |
| 5 | `src/sim/battle_setup.rs` | `super::ninja::init` call | `init_draws_cooldown_then_both_aim_clocks_in_spawn_order` | FAILED | `c967bf605eb4171a9f8cd05d11a183e5b353ee80ea768e8330aab7b474a805b0` |
| 6 | `src/sim/ninja_brain.rs` | `16.0 + 3.0*jitter` to `0.0` | `a_close_target_is_engaged_and_struck_with_push_and_stun` | FAILED | `f71ca8e0d99c61c3d416cc0e238c67e9db2cd46bf6eea1815d27d4c2545d876e` |

## Gates run

- `cargo test --lib ninja` — 21 passed.
- `cargo test --lib demo` — 31 passed.
- `cargo test --lib app_view` — 3 passed.
- `cargo test --lib battle` — 400 passed, 7 ignored.
- `cargo test --lib determinism` — 2 passed; the golden digest did not move.
- `cargo test --lib effects` — 65 passed, 1 ignored.
- `cargo fmt --check` — clean.
- `cargo clippy --all-targets` — no warnings.

The full gate (`scripts/gate.sh`) was not run, per the brief.

## Notes

- `docs/reports/2026-12-14-hud-pass.md` (modified) and `crops/` (untracked) were already
  in that state when this lane started and were not touched.
- No commits or pushes were made.
