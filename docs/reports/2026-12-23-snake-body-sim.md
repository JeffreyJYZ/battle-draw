# Snake body state, brain, constrict carry and dead FIFO

Branch `fix/snake-body-sim`, cut from `b8c2f2b` (main content plus the Rat brain). One tree, no worktree.
Bundle `docs/research/assets/c3e6031.pretty.js`; every line below was read in place.

## What landed

### Trail body and registry (`:21064-21309`)

`src/sim/snake_body.rs` is `class m` (`:21140-21255`): a 218-slot ring (`ceil(640/3)+4`, `:21134-21139`), spacing 3, length cap 640, `head`/`count`/`length`, four `mealAt`/`mealSize` slots, `travelled`/`weave`/`sidle`, and `layOut`, `push`, `track`, `pointX`/`pointY`, `sample`. `src/sim/snake_body_meal.rs` holds `copyFrom` and `swallowed` so each file stays under the repo cap.

`src/sim/snake_bodies.rs` is `class v` (`:21256-21309`) plus `N` (`:21065-21091`):

- `of(u,i)` resets `count`, `length`, `mealAt`, `travelled`, `weave` and `sidle` when the unit generation changed, so a reused slot keeps its identity (`:21260-21274`).
- `peek` requires the current generation and a non-empty ring; `living` fills a caller buffer with live, positive-HP bodies; `died` copies the body into a 32-entry FIFO with `x`/`y`/`girth`/`role`/`time`; `clear` empties both.
- `repel(w,x,y,reach,out)` is the exact segment repulsion sum. No production body query consumes it yet, so it is exposed for the body renderer lane.

`World::snakes` carries the registry, matching the field-state clear at `:7089`. `Unit::snake` carries `link`, `linkGen`, `linkAt`, `aimY`, `lastVictim`, `aimX` and `role`.

### Init, stroke facing, damage and death (`:20845-20872`)

- `init` (`:20845-20851`): `link = -1`, `role = 0`, `cooldown = 0.7*rng.next()`, then `layOut(x,y,heading,70,7)`. Appended after every other brush's spawn draws so no other stream moves.
- `faceStroke` (`:20852-20855`): re-lays the same 70-long wave-7 trail on the final heading. Wired right after `init`, matching `spawnUnit` then the stroke walk (`:8847-8853`, `:8877`).
- `onDamaged` (`:20864-20872`): ignores `e < 0`, a dead attacker and a non-hostile one; sets `lastVictim = e`, `aimX = gen[e]`, `timer = time + 6`. Called from `damage` beside the other brush hooks.
- `onDeath` (`:20856-20863`): releases a constricted body when the sub-state is `A` and the link is current, clears the sub-state, and records the trail in the dead FIFO when the corpse was not eaten.

### Brain and carry (`:20873-21053`)

The full Snake brain replaces the weave-only fallback. Every branch is ported: the goal/face clear, the constrict `A` return to `Engage`, the stun return, `lastVictim` retention with the generation/alive/HP check and `r.z` fallback, the `r.u` re-mark, both `hurled` filters, the `y.a` second chance, the `m` contact branch (`Advance` + `O`), the `Idle` 0.6-walk 40-reach wander (`O`), the target Charge with the radius-subtracted distance, the `l <= 12` arm, and the far chase.

The `l <= 12` arm: with `cooldown <= 0` it sets the attack pose and `0.7*rng.range(0.85,1.15)`, flips `sidle`, bites for `14*j` (`j = radius/5.5`), and either arms the constrict (soft target plus the exact eligible predicate) or lands the redirected blow with `40*f` push, 0.1 stun and the Strike sound at magnitude `j`. With `cooldown > 0` it runs the sidle-relative orbit at `0.4*walkSpeed` with `d = edge < 3 ? -1 : clamp((edge-7)/4, -1, 1)` plus `O`. The far chase is the direct `d.c` goal at `runSpeed` plus `O` (no nav grid here).

The carry hook runs before the stun gate (`:6166-6168`): `track` first every tick, then for `A` it resolves the link, releases on an invalid/dead link or a dead/hurled/airborne attacker, pulls the victim in over 0.8 s (`radius = aimY*(1-0.6n)`, placed ahead at the heading with the `+1` y offset, `z = 7`, zero velocity and spin, stun 0.3), and at `n = 1` grows the trail by `min(640, length+12+0.15*maxHp)`, adds `0.5*maxHp` to max HP and HP, grows the radius by `1.04 + maxHp*8e-4` under `3*def radius` and 46, records the meal, runs the swallow side effects, and clears `A`.

## Recorded divergences

- `u.pz` has no field here, so the carry writes one `z`.
- `u.mass` is a definition property (`motion_for`), so the swallow's `0.3*victim mass` gain is not applied.
- No Frog brush exists: `index_of("Frog")` falls back to 0, so `y.a` and the Frog-only second chance are implemented but normally unreachable.
- `c.B` (perch redirect) and `c.r` (perch clear) resolve to the plain body because trees are terrain.
- The `r.h` nav branch has no nav grid; the direct goal is the bundle's own non-nav arm.

## Render API for the later lane

The state a dead/live body renderer needs is exposed: the ring and `head`/`count`/`length`, `pointX`/`pointY`, `sample` (step walk with the per-point distance), `mealAt`/`mealSize`, `travelled`/`weave`/`sidle`, `SnakeBodies::peek`/`living`/`dead` and `DeadSnake { body, x, y, girth, role, time }`, plus `repel`. No render geometry is invented here, and `writeDeadSnakes` (`:27480-27508`) stays unported.

## Brief and report check

- Correct: the Snake brain range `:20775-21053`, the helper range `:21054-21062`, the constants `S = 8e-4` (`:20772`), `A = 1` (`:20771`), the `died` FIFO shape and the `0 === eaten` gate.
- `SnakeBodies` classes `m`/`v` and constants are not all in `:21121-21309`: the module runs `:21093-21310`, `class m` starts at `:21140`, and the constants are `:21134-21139`.
- `y.a` is not a generic target search: it is the nearest dry, living, non-undead **Frog** (`:13611-13630`). The brief's "second chance via helper `y.a(t, x, y, sightRange)`" is exact only in that Frog-limited sense.
- `y.c` (`:13646-13658`) is confirmed as the swallow side-effects helper: kindle a burning body, infect an undead/infected one, plague a carrier, clear `hurled`/infection, mark `eaten`, apply `hp + 1000` damage, clamp HP to 0.
- The earlier lid/dead report's `SnakeBodies :21256-21309` range is the class range and is correct; its statement that no trail state exists was true before this lane and is now stale for the simulation.

## Verification

Run on the final tree, foreground, raw output:

- `cargo test snake`: 63 passed, 0 failed.
- `cargo test contact`: 79 passed, 0 failed.
- `cargo test battle`: 402 passed, 7 ignored (lib) and 10 passed (main).
- `cargo test damage`: 42 passed, 0 failed.
- `cargo test demo`: 3 passed.
- `cargo test app_view`: 3 passed.
- `cargo test determinism`: 2 passed.
- `cargo fmt --check`: clean.
- `cargo clippy --all-targets`: zero warnings.
- The full gate and `scripts/gate.sh` were not run, as instructed.

Fail-on-old, sequential, with a byte-identical restore: HEAD source was restored (new source modules removed) and the new brain test module was force-declared against it. `cargo test --lib snake` exited 101 with `error[E0432]: unresolved import super::SUB_CONSTRICT` and `cannot find function brain in module super`. After restoring from the backup, `sha256sum` of all 25 files diffed empty against the before list, and `cargo test --lib snake` exited 0 with 63 passed.

## PARITY

`PARITY.md` gained one dated paragraph for this lane. No row, status count or bucket moves. The dead-snake renderer remains the only unported Snake item.

## Files

New: `src/sim/snake.rs`, `snake_helpers.rs`, `snake_hooks.rs`, `snake_brain.rs`, `snake_bite.rs`, `snake_carry.rs`, `snake_body.rs`, `snake_body_meal.rs`, `snake_bodies.rs`, `snake_body_tests.rs`, `snake_registry_tests.rs`, `snake_brain_tests.rs`, `snake_carry_tests.rs`, `snake_hook_tests.rs`.

Modified: `src/sim/{mod,unit,unit_mk,spawn_unit,world,step,damage,battle,battle_setup}.rs`, `src/sim/{alligator,alligator_helpers}.rs`, `src/sim/{contact_reaction,contact_false,contact_wander,contact_snake_tests,contact_wander_tests}.rs`, `PARITY.md`.

Untouched: the HUD report, `crops/`, both other briefs, the audit report, Cargo files and vendor.
