# Grenadier launch exactness: distance flight, cluster aim, gates

Branch `fix/grenadier-launch`, one tree, no worktree. Bundle `docs/research/assets/c3e6031.pretty.js`; every cited line was read in this session. Task 2 of `docs/reports/2026-12-23-sniper-grenadier-fixes.md` is now ported instead of flagged.

## Summary

The Grenadier no longer fires through the shared ranged shot. Its own brain tick now runs the bundle's aim pass and launch closure: cluster-averaged aim with velocity lead, aim smoothing, range/heading/friendly gates, triangular spread with the bundle's draw order, a muzzle one radius along the heading, and a lob whose flight time is `0.45 + distance/420`. The JSON `speed: 190` was the blast descriptor's `tossSpeed` (`:4889`), never a launch speed, and is now recorded as `tossSpeed`.

## Bundle lines verified

- Blast descriptor `Ee` `:4881-4892`: radius 50, damage 125, minFalloff 0.2, push 220, stun 0.5, noiseRadius 380, tossUp 480, **tossSpeed 190** (`:4889`), tossFrom 0.35, hatChance 0.6.
- Module constants `:4894-4898`: `_e = 200` (weapon reach), `je = 0.45`, `Te = 1/420`, `Re = Ee.radius + 8 = 58`, `Le` scratch aim.
- Grenadier def `Ne` `:4899-4943`: no `projectile`, `magazine`, `reloadTime`, `range` or `projectileSpeed` field. `init` `:4940-4943` sets ammo 6 and cooldown `1.7 * rng.next()`.
- Aim helper `:4977-5013`: `queryRadius(units, target.x, target.y, 42, x.e[faction], scratch, 24)`; centroid of live bodies; mean velocity; `v = je + dist(centroid, shooter) * Te`; `Le = centroid + meanVel * v`; empty query falls back to the target as one sample.
- Smoothing `:5014-5020`: `c = state === Engage` read before the Engage write; if `c`, `t = min(1, dt/0.35)` and `aimX/aimY += (Le - aim) * t`; otherwise direct assignment; `Le` is then read back from `aimX/aimY`.
- Face `:5024`: `face[i] = atan2(Le.y - y, Le.x - x)`.
- Launch closure `:5028-5085`: cooldown/reload return; empty magazine sets `reload = 4 * rng.range(0.9, 1.15)`; range `80..1.15*200`; heading tolerance 0.25; friendly congestion query at `Le` with `Re` and the shooter's faction bit, cap 1; `c = 1 - morale + 1 + speed/walkSpeed`; `spread = (0.07*o + 4) * c`; `h/d = Le + rng.tri() * spread`; muzzle `y/w = pos + radius * (cos, sin)(heading)`; `x = je + dist(h-y, d-w) * Te`; spawn velocity `((h-y)/x, (d-w)/x)` and life `x`; damage `125 + 12 * rng.signed()`; apex `0.3 * dist`; blast `Oe`; bounces `rng.int(4)`; `B.A(t, h, d, 50, x)`; `Throw`; ammo--, attack 1, cooldown `1.7 + 0.5 * rng.next()`, shots++.
- `B.A` is the dodge-warning setter `:11206-11227`, already ported as `specials_blast::warn_dodge`, now called from the launch.

## Factual corrections

1. The brief's `:4880-4943` range for "def/init/blast" starts at `var Me = n(621);`. The descriptor is `:4881-4892` and the def is `:4899-4943`; `:4893-4898` are module constants.
2. `x.e[u.faction[i]]` is not the shooter's own faction mask. Module 367 builds `d[t] = all & ~(1 << t) & ~Props & ~Strays` (with the Rats/Undead exception), i.e. the **enemy** mask. This port has two teams and no Strays faction, so the port filters `team != shooter.team` and excludes props. That is an interpretation, recorded here.
3. The prior report's item 2 correctly identified 190 as `tossSpeed`, but its "remains an existing divergence" is now closed.
4. The existing `muzzle_offset` table carried `Grenadier => (1.18, -0.81)`, which contradicts `:5054-5058` (radius along heading, no height). That row was dead once the launch became Grenadier-specific and is removed, with a doc note.
5. The aim cluster's cap-24 order in the bundle is grid-cell order. The port gathers in ascending unit index, sorts and caps; the sum is the same unless more than 24 bodies share the 42 px circle.

## Production changes

- `src/sim/attack.rs`: declares `grenadier` (`#[path = "grenadier.rs"]`), splits `attack_ctx(w, i, target, dt, engaged_before)` from the context-free `attack` wrapper, dispatches the Grenadier to its own launch, keeps the cooldown check out of the early return for the Grenadier only (its closure checks it after the aim pass, `:5030`), and lets the Grenadier set the attack pose on a successful launch only (`:5082`).
- `src/sim/step.rs`: calls `attack_ctx(..., dt, cur == ENGAGE)`, so the aim smoothing sees the pre-write state (`:4974`).
- `src/sim/ai.rs`: `face_enemy` skips the Grenadier, whose brain writes its own face from the smoothed aim (`:5024`); the generic lead-at-target write would overwrite the heading the gate measures.
- `src/sim/grenadier.rs` (new): aim, smoothing, engage, launch.
- `src/sim/grenadier_query.rs` (new): the grid-aware, capped unit query.
- `assets/data/unit-stats.json`: Grenadier `projectile.speed:190` replaced by `tossSpeed:190`; notes cite the launch model. No other unit changed.

## Tests

- New `src/sim/grenadier_aim_tests.rs`: cluster centroid/velocity/lead, empty-cluster fallback, smoothing gates.
- New `src/sim/grenadier_tests.rs` drives `attack`/`attack_ctx`: exact flight time, velocity, life, damage and bounce count against a control-RNG replay (pins `tri, tri, signed, int(4)`), near and far; range/heading/friendly gates; blast fields unchanged; smoothing through the production context; no launch speed in the data; Soldier control.
- Updated existing tests that drove the old generic Grenadier shot: muzzle position is now one radius along the heading at feet height; the Grenadier left the "spawns above the feet" list; empty-shot and magazine tests go through `attack`; the generic speed/no-spread pins now use Soldier and Archer.

## Fail-on-old (sequential, byte-identical restore)

1. Launch dispatch reverted to `fire(w, i, t, p, cd)` in `src/sim/attack.rs`, with `grenadier` still compiled.
   - `cargo test sim::attack::grenadier`: 4 failed, 5 passed. Failures: `the_aim_smoothing_runs_through_the_production_step_path` (`first aim not direct`), `blast_fields_and_damage_jitter_are_unchanged` (`life 0.83461535 want 0.9033166`), `flight_time_and_velocity_are_the_distance_model_near_and_far` (`life 0.6230769 want 0.6406922`), `launch_gates_block_range_heading_and_friendly_congestion` (`range 160 fired`).
   - `cargo test the_grenadiers_muzzle`: 1 failed, `Vec2 { x: 209.9409, y: 295.21878 }` instead of one radius along the heading.
   - Restored: `sha256 src/sim/attack.rs` = `e92d0221c1a1b1b2ab772877ec4f5424dc09ca7feba6263f7bf3d27d2b8b63f4` before and after.
2. `assets/data/unit-stats.json` restored from `HEAD` (`08ee06a18783bd6746fa1d607f600e01a3e16aafbcae4acffd7ae730f1d77fd7`).
   - `cargo test the_grenadier_declares_no_launch_speed`: failed, `left: Some(190.0) right: None`.
   - Restored: `sha256` = `29ab02c68e9702bb81df5ee75d79bf4a57fd0087385193791deefc6b5d7215d5`, matching the pre-revert file.

## Gates run

`cargo fmt --check` clean. `cargo check --all-targets` clean. `cargo clippy --all-targets` zero warnings. Targeted suites all green: `grenadier`, `projectile`, `attack_fire`, `muzzle`, `empty_shot`, `magazine`, `determinism` (golden passed without re-recording), `demo`, `contact`, `face`, `step::`. The full gate was not run, per the brief.

## Remaining divergences

- `apex` (`:5076`, `:3712`, `:3797`) has no field on the port's `Projectile`, so the grenade's drawn arc and bounce-apex lifetime scaling stay unported. This is a projectile-step/draw gap, not a launch one.
- The port has no separate `heading` from `face`; the launch uses `facing` as the body heading, and the bundle's turn-rate lag is not modelled.
- `rng.int(4)` is `floor(next()*4)` in the bundle while the port uses `next_i32_range(0, 3)`. Both consume one draw in the same slot; the value mapping differs by design elsewhere in the port too.
