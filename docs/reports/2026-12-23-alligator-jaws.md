# Alligator shared brain, jaws carry and onDamaged

Branch `fix/alligator-jaws`, based on `eae7b34` (current main content plus the Boar brain). Brief: `docs/briefs/2026-12-23-alligator-jaws.md`. Nothing was committed or pushed.

## Sources read

- Bundle `docs/research/assets/c3e6031.pretty.js`, read line by line: Alligator def `:2094-2218` (`init` `:2167-2169`, `onDamaged` `:2170-2184`, `brain: A` `:2185`, `carry` `:2186-2217`), shared brain `A` `:2219-2359`, helpers `S` `:2360-2361`, `M` `:2344-2350`, `E` `:2352-2359`, `O` `:2362-2365`, `_` `:2366-2369`, and the carry call site `:6166-6168`.
- Helper resolution: module 1083 imports `r = n(399)` (damage `T` `:10911-10937`, target set/get `E`/`M` `:10920-10929`, push `et` `:11241-11250`), `d = n(401)` (`setState` resets `stateTime` only, `:11550-11552`), `h = n(440)` (steer writes `goalX/goalY`), `c = n(367)` (hostile), `l = n(376)` (hypot), and `y = n(380)` whose export `a` is `1 / 60` (`:10857-10858`), so the carry maul is `40 / 60` per tick, as `unit-stats.json` already notes for `damagePerHit` 0.667.

## Factual corrections

1. The brush brain audit's Alligator "Next unit" says "jaws carry, since shared brain already drives movement". That is wrong: the generic state machine was running, not `A`. It has no sub-state 3, no 200 px Charge entry, no `72 + 6*signed()` bite, no water seek, no shore walk and no wet Idle wander. The whole of `A` was missing, not only the carry.
2. The brief calls `jaws` an "active bool/flag". In the bundle `jaws[i]` is the victim index plus one (`0` = none), paired with `jawsGen` and `jawsUntil`.
3. The release toss is not a bare `+/-1` sideways. It is `vx = 70 * -sin(heading) * n`, `vy = 70 * cos(heading) * n`, `n = rng.next() < 0.5 ? 1 : -1`, and `z = max(z, 1)`.
4. `onDamaged` receives the post-shield, post-water-armour damage and reads HP after `T` has subtracted it (`:10930-10937`, `:2178`). The old `voices::damaged` checked `hp - dmg < 0.2 * maxHp` before subtraction, the same number at the boundary, but the new hook runs at the bundle's point, after the HP write.

## What landed

| Bundle | Production |
|---|---|
| `init` `:2167-2169`, one `rng.next()*2PI` per Alligator | `alligator::init`, appended in `battle_setup` after every existing brush's draws |
| `onDamaged` `:2170-2184` | `alligator_damage::on_damaged`, called from `damage::apply_cause_with` after HP |
| `M` `:2344-2350`, `E` `:2352-2359` | `alligator_helpers::mark_victim` / `recruit` |
| brain `A` `:2219-2359` | `alligator_brain::run`, dispatched from `step::step` at the brain point |
| bite `:2255-2275` | `alligator_bite::bite` |
| `carry` `:2186-2217` at `:6166-6168` | `alligator_carry::run`, called in `step` before the stun gate |
| `_` `:2366-2369` | `alligator_carry::victim` (jaws - 1, alive, generation match) |

State kept in the new `Alligator` unit slice: `jaws`, `jaws_gen`, `jaws_until`, `last_victim`, `aim_gen`. `sub_state` and `timer` stay on `Unit`, as for the Boar, because the brain is dispatched before the generic state write. `target` and `conceal.target_gen` are the shared target slot.

Ported exactly: the sub-state 3 victim lock and its fallback to 2 (`:2228-2232`); the lock/charge timeout with the 600/260 px water reaches (`:2230`, `:2330-2331`); the contact bite with the snout origin, `72 + 6*signed()`, `70*d` push, `0.5*d` stun, Strike, attack pose, `0.9*range(0.85,1.15)` cooldown and the 30% jaw grab with its light-body gates (`:2255-2275`); the Charge entry at 200 px with the herd recruit at 6 s and one Charge sound (`:2313-2322`); the dry water seek at 450 px (`hurt` runs to it and Flees, otherwise Advances at twice walk), the hurt Flee on its target, the shore walk at `shoreAt < 3`, and the wet Idle wander (`:2323-2355`); and the carry hold at the snout with the 2.5 wobble at `26*time + i`, `y + 1`, inherited velocity, `z = 0.3*radius`, `vz = 0`, `spin = 0`, stun 0.3 and the `40/60` maul, released on death, expiry or zero HP with the sideways toss (`:2186-2217`).

## Divergences

- No `pz` field: this port keeps one `z`, so the bundle's `pz = z` has nothing to write and no interpolation reads it.
- No perched unit body: `r.B` resolves to the tree, which is terrain here, so `c === e`.
- No nav grid: `h.c`'s nav branch is skipped and the bundle's own direct goal is used.
- The ZombieAlligator spread variant (`:5772-5776`) has no production brush, so the recruit's same-brain test is the Alligator name.
- `untossable` is not a `UnitDef` field here; the extracted declarations (Dragon `:1442`, Alligator `:2103`) are a name check in the grab gate.

## Tests

`cargo test --lib alligator` (foreground, raw): 19 passed, 0 failed. Suites: `sim::alligator::tests` (herd Charge and recruit, jaw grab, victim lock, non-Alligator control), `sim::alligator::hook_tests` (init draw order, 20% threshold, friendly/dead attacker, repeat gating, recruit range/idle), `sim::alligator::carry_tests` (snout hold, inherited motion, maul, expiry toss direction, dead victim, zero-HP alive victim, generation mismatch), plus the existing Alligator water-armour, Charge and infect tests.

Other targeted runs, all foreground and raw: `cargo test --lib battle` (402 passed, 7 ignored), `cargo test --lib attack` (73 passed), `cargo test --lib demo` (31 passed), `cargo test --lib app_view` (3 passed), `cargo test --lib determinism` (2 passed, including the golden).

The golden digest does not move: `0bd3b94406565cbc` still holds, because that drawing contains no Alligator and no other brush's draws or brains changed.

## fail-on-old

Each mutation was applied alone to the landed tree, run foreground, and restored from a byte copy in a private temp directory. Runs were sequential, and the sha256 before and after matched every time.

| File | sha256 before/after | mutation | exact red result |
|---|---|---|---|
| `src/sim/alligator_damage.rs` | `7a93fc5ea7a1cb80c9e502320d45574b21eaed42bc2e44340f5bc20059e1d1ef` | `let n = subState != 3 \|\| lastVictim != attacker` -> `let n = true` | `a_repeat_hit_from_the_locked_victim_skips_the_charge` FAILED: `assertion left == right failed: same victim, no Charge` (left 4, right 3) |
| `src/sim/alligator_brain.rs` | `9314157ac958bf41a54736d6e19e7c9c17491106feb57c8c170eb3fc71ebe10c` | dropped the 200 px arm of the Charge gate (`if !chase && (...)`) | `a_close_target_charges_and_recruits_its_herd` FAILED: `assertion left == right failed` (left 0, right 4) |
| `src/sim/alligator_carry.rs` | `ed86a93014196d57cb025f0213cedf1030e815a0caf32c0dd52c89460f67eb85` | `v.pos.y = yi + 1.0` -> `v.pos.y = yi` | `a_held_victim_sits_at_the_snout_with_inherited_motion` FAILED: `assertion failed: (v.pos.y - 301.0).abs() < 1e-4` |
| `src/sim/alligator_bite.rs` | `6b2f260d35ec24086f464bbcb5901044d55c0bfcf57bfb69cc5d9b41ebdc9b41` | grab roll `>= JAWS_CHANCE` -> `>= 0.0` | `a_contact_bite_grabs_a_light_body_on_the_thirty_percent_roll` FAILED: `no seed grabbed a light body in 200 tries` |

After every restore the targeted tests were re-run green.

## Gates

`cargo fmt --check` clean, `cargo clippy --all-targets` zero warnings. The full gate and `scripts/gate.sh` were not run, per the brief.

## Line counts (`wc -l`)

```text
      92 src/sim/alligator.rs
      75 src/sim/alligator_bite.rs
     136 src/sim/alligator_brain.rs
      82 src/sim/alligator_carry.rs
     112 src/sim/alligator_carry_tests.rs
      68 src/sim/alligator_consts.rs
      33 src/sim/alligator_damage.rs
     162 src/sim/alligator_helpers.rs
     126 src/sim/alligator_hook_tests.rs
     111 src/sim/alligator_tests.rs
     358 src/sim/step.rs
     207 src/sim/damage.rs
     144 src/sim/voices.rs
     174 src/sim/battle_setup.rs
     267 src/sim/unit.rs
```

`step.rs`, `damage.rs` and `unit.rs` were already over the 200-line cap; their edits are minimal. Every new file is under 200 lines.

## Changed files

- New: `src/sim/alligator.rs`, `alligator_brain.rs`, `alligator_bite.rs`, `alligator_carry.rs`, `alligator_damage.rs`, `alligator_helpers.rs`, `alligator_consts.rs`, `alligator_tests.rs`, `alligator_hook_tests.rs`, `alligator_carry_tests.rs`, `docs/reports/2026-12-23-alligator-jaws.md`.
- Modified: `src/sim/mod.rs`, `unit.rs`, `unit_mk.rs`, `spawn_unit.rs`, `step.rs`, `damage.rs`, `voices.rs` (dropped the old Alligator-only Charge, now inside `on_damaged`), `battle_setup.rs`, `PARITY.md`.
- Pre-existing and untouched: `docs/reports/2026-12-14-hud-pass.md` (modified), `crops/` (untracked), the two briefs (untracked).
