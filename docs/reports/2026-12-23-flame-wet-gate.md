# Flamethrower wet gate and init

2026-12-23. Branch `fix/flame-wet-gate`, one tree, no worktree.

## What the bundle does

`Flamethrower.brain` (`docs/research/assets/c3e6031.pretty.js:4812-4878`), target
branch only:

1. `:4814-4816` top-of-brain reload tick: `reload -= dt`, refill 90 at zero.
2. `:4818-4823` clear goal and face, stun return.
3. `:4824-4833` acquire, gap/LOS gate, else run the movement helper `we.a`.
4. `:4834-4841` write `Engage`, face the lead angle `h`, then run `we.c`,
   `we.b` and `ke.b`.
5. `:4843-4872` `t.water.wetAt(u, i) || (launch closure)`. The closure checks
   cooldown/reload, starts the 2.2 s empty reload, checks the 0.3 aim gate, then
   draws `tri`, speed range, life range, spawns the Flame, splats the field,
   spends ammo, emits `Flame`, sets the attack pose and `cooldown = Ae`.
6. `:4875-4877` the no-target false branch: Idle, then `ammo < 90 && reload <= 0
   -> reload = 2.2`. It has no wet check.

So wetness only short-circuits the launch closure. The brain still enters
Engage, faces, moves, and still runs the top reload tick and the no-target
reload gate.

`Flamethrower.init` (`:4808-4811`) is `ammo = 90` (already the block magazine at
spawn) and `cooldown = 0.3 * rng.next()`.

## Production changes

- `src/sim/attack.rs`: `flame_wet = name == "Flamethrower" && damage::wet(w, i)`
  (`damage::wet` is the port of `wetAt`, `damage_wet.rs`). It guards the attack
  pose write and the `fire` call. The dispatch already sits after the port's
  equivalent of the Engage write, face and movement helpers (`step.rs:262-331`
  calls `move_by_state` then `attack_ctx`), so the guard is at the bundle's
  point. No ammo, cooldown, RNG, Flame sound, projectile or field splat can be
  reached on the wet path, including the empty-magazine reload branch.
- `src/sim/battle_setup.rs`: `flame_init` draws `cooldown = 0.3 * rng.next_f32()`
  once per Flamethrower in spawn order, appended after the existing Archer and
  Ninja passes, and `new_normal` calls it. This was missing.

## Tests

`src/sim/flame_wet_tests.rs` (6 wet tests, production paths):

- wet target: no projectile, ammo stays 90, cooldown 0, no sound, no attack
  pose, and four probed RNG values identical to the pre-call stream;
- dry control: one flame, damage 2, `alight`, speed in 255..330, life in
  0.425..0.55, ammo 89, cooldown 0.0333 (`Ae = 1/30`), two sounds;
- wet empty magazine: reload stays 0 and RNG does not move; dry empty magazine
  reloads 2.2 (`:4847`);
- wet Engage through `step`: state Engage, facing changed, velocity non-zero,
  no projectile, no sound, ammo unchanged;
- wet no-target through `step`: Idle and reload 2.2; a running reload still
  ticks by `dt` (`:4814-4816`);
- wet Soldier still fires (the gate is Flamethrower-only).

`src/sim/flame_init_tests.rs` (2 init tests):

- `flame_init` exact draws and order: Flamethrower, Soldier, Flamethrower get
  `0.3*r1`, 0, `0.3*r2` from a fresh `Rng` at the same seed, and the world's next
  value is that stream's third;
- a spawned Flamethrower from `Battle::new_normal` starts in `[0, 0.3)`.

Targeted runs: `cargo test --lib flame` 46 passed, `--lib attack_fire` 20,
`--lib battle` 400 (7 ignored), `--lib determinism` 2. The golden trajectory did
not move (`0xe844_a4a8_7d90_4471`) because this drawing has no Flamethrower.
`cargo fmt --check` and `cargo clippy --all-targets` are clean.

## Fail-on-old

Backups were byte-identical by sha256 after each restore.

- Wet gate reverted in `attack.rs`: 3 of the 6 wet tests fail (`a wet flame
  launched`, the wet step found a projectile, the empty branch set reload 2.2).
  Restored sha256
  `3abcb14a6bc13818c0330bda7e516ceca0ae582d57ef3f04d811afe05a838737`.
- `flame_init` call removed (helper kept so the file compiles): the spawn test
  fails with `spawn cooldown 0`; the exact-draw test still passes because it
  drives the helper directly. Restored sha256
  `40a385fcabf037b9d545e8cddd8995ec577b43fc343c4fe2438edbaeec3c09fd`.
  A full revert of the helper makes the test crate fail to compile on the
  missing `flame_init` import, so there is no green run without it.

## Mismatches observed, not changed

- `attack_fire::fire` always draws `rng.next_f32()` for the cooldown jitter
  (`attack_fire.rs:166`), even when the block has no jitter. The bundle flame
  sets `cooldown = Ae` with no draw (`:4870`). This is a dry-path extra draw for
  every null-jitter projectile brush, shared beyond the Flamethrower, so it is
  recorded rather than changed in this bounded pass. The wet gate is upstream of
  it and draws nothing.
- The attack pose for a dry Flamethrower is written before `fire`'s reload, ammo
  and aim gates, while the bundle writes it only on a successful launch. The wet
  case now matches the bundle; the dry declines remain pre-existing.
- The bundle runs `init` per body interleaved with bravery, reactTime and
  speedMul. The port appends per-brush init passes (Archer, Ninja, now
  Flamethrower) after all bravery/reactTime draws, an existing convention kept
  so other brushes' streams stay identical. Order among Flamethrowers is exact;
  order across brushes differs from the bundle.
- The bundle's `t.fields.splat(k.b, ...)` fire field has no port counterpart:
  the flame's field is represented only by the projectile's `alight` and its
  hit path, so "no field" follows from "no projectile".
