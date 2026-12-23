# Concealment and steam field

Branch `fix/conceal-steam`, cut from `c453e19`. Bundle `docs/research/assets/c3e6031.pretty.js`. No commits, no pushes, no GUI, one tree, no worktree.

## What landed

- `src/sim/steam.rs` plus `steam_tests.rs`: the bundle's `Rt` steam field (`c3:4119-4211`).
- `src/sim/conceal_state.rs`: the per-unit `hidden`, `unseen`, `unseenBySeers` and `targetGen` slice, grouped in one `Unit::conceal` field.
- `src/sim/conceal.rs` plus `conceal_test_util.rs`, `conceal_tests.rs`, `conceal_acquire_tests.rs`: the `conceal` system (`c3:5957-6005`), run in `Battle::tick` after `shape_cohorts` and before `perception`.
- `src/sim/combat.rs`: `nearest_enemy_seen`, the acquisition scan that honours the concealment radius; `nearest_enemy` keeps its old unfiltered behaviour for every other caller.
- `src/sim/step.rs`: `acquire` uses `nearest_enemy_seen` and applies the 50 px steam sight block (`c3:6074-6079`).
- `src/sim/perception.rs`: records `targetGen` when a target is acquired.
- `src/sim/stance_perch.rs`: writes `hidden` for the Sniper (`90`/`350`/`0`) and the Ape (`80`/`0`).
- `src/sim/water_life.rs` and `src/sim/projectile_flame.rs`: steam adds for a burning body quenched in water (`c3:867`) and a flame over deep water (`c3:3602`).
- `src/sim/defs_flags.rs`: `stalk_for`, `lurk_for`, `water_stealth_for`, `sees_lurkers_for`.
- `src/sim/world.rs`, `unit.rs`, `unit_mk.rs`, `spawn_unit.rs`, `mod.rs`: the `steam` field on `World`, the `conceal` field on `Unit`, and module registration.
- `PARITY.md`: one section 4 bullet. No audit row moved, so the counts and buckets are unchanged.

## Bundle facts, read directly

- `Rt`: `Tt = 48` (`:4119`), `Lt = 0.15` and `Nt = 6` (`:4210-4211`). `add` merges within `0.6 * existing radius`, sets `l = max(remaining, life) / (1 - Lt)`, `radius = min(70, max(old, radius) + 0.1 * radius)`, `born = time - l * Lt`, `life = l` (`:4130-4143`). At cap it replaces the oldest `born` (`:4145-4149`). `step` compacts expired entries and does `y -= 6 * dt` (`:4156-4169`). `thickness` ramps up over `Lt` then down (`:4170-4177`). `at` takes the maximum of `thickness * (1 - (r / radius)^2)` (`:4178-4189`). `blocks` projects the puff onto the segment, clamps `s` to 0..1, and requires coverage `> 0.35` (`:4190-4205`).
- Registration order: `conceal` sits between `formation` and `perception` (`:5957`, `:6008`). The port runs it at that point.
- Conceal body: steam is stepped only when non-empty, and `n` is re-read after the step (`:5962-5963`). `hidden` is the starting radius (`:5967`). Steam `at > 0.35` gives `min(hidden, 50)` or `50` (`:5969-5971`). Only with water cells: an aquatic body on a frozen cell becomes `0.001`, and `waterStealth` applies while `wetAt` (`:5972-5981`). A Cheetah's `stalk` applies only in `Alert`, halves when the target faces away (`dot <= -0.25`), and floors at 25 behind a wall with no line of sight (`:5982-5998`). `unseenBySeers` is captured after stalk and before `lurk` (`:5999-6003`).
- Perception: `L = seesLurkers ? unseenBySeers : unseen` (`:6060`), `findNearest(..., L)` (`:6061`), and the steam block for a target over 50 px (`:6074-6079`). `findNearest` skips a candidate when `unseen[t] > 0 && dist^2 > unseen[t]^2` (`:3423`).
- `hidden` writers: Ape perch `climb < 0.5 ? 0 : 80` (`:17877`) and resets on timer/exit (`:17871`, `:20566`, `:20586`, `:20601`); Sniper perch `climb < 0.5 ? 0 : firedAt > 0 && time - firedAt < 1.2 ? 350 : 90` (`:20633-20638`); `Mt` zeroes perch, climb and hidden (`:11320`). `hidden` is read by a brain's own nearest check at `:17673`. `unseen` is read by the flow-field seeding at `:3076` and the cohort hunt filter at `:5839`.
- Per-def values: `waterStealth` Alligator 70 (`:2100`), Piranha 60 (`:5188`); `lurk` Necromancer 60 (`:18344`); `seesLurkers` Mage (`:19169`); `stalk` Cheetah 90 (`:23144`).
- `wetAt` (`:12250-12256`) is `!(no cells || z > 0 || climb != 0)` and `(aquatic ? depthUnder : depthAt) >= wet level`. `frozenAt` (`:12019-12027`) needs a live ice cell over water at least the wet level.

## Brief corrections

- The brief calls `:834` a "water/life" steam add. It is the oil-fire steam (`t.steam.add(..., M = 34, E = 3, ...)` inside the burning-oil block at `:820-848`). This port has no oil field, so it is unreachable and not wired. `:867` is the reachable burning-body add, with radius `26 + radius` and life `3.5`.
- The brief says to record a blocker for Ape climb "if Ape climb is not yet ported". It is ported (`stance_perch.rs`), so both the Ape and Sniper `hidden` values are implemented.
- "Exclusion of steam/lurk from unseenBySeers" is half right: `lurk` is excluded because the capture is before it, but steam and stalk are included because the capture is after them.
- The renderer steam draw is `writeSteam` at `:27978-28008`, not `:27960-28020`. It is visual only and not ported, per the no-unrelated-visuals scope.
- `boss` is never assigned anywhere in the bundle, so `O.c[type].boss` is always falsy and `bosses()` is always empty. The port needs no boss model, and the `!boss` guard on the steam block is always true.
- The Ninja brush exists in `unit-stats.json`, but its low-hp hop brain is not ported, so the `:22935` smoke has no caller. `SteamField::add` is the public API a later Ninja port will call with `add(x, y, 48, 3.5, time)`.

## Tests and results

Targeted, foreground, raw output redirected to files and read back:

- `cargo test --lib steam`: 19 passed (steam formulas, flame steam arms, water life steam, audio steam).
- `cargo test --lib conceal`: 12 passed.
- `cargo test --lib water_life`: 10 passed.
- `cargo test --lib battle`: 399 passed, 0 failed, 7 ignored.
- `cargo test --lib app_view`: 3 passed.
- `cargo test --lib golden_trajectory`: passed, digest still `e844a4a87d904471`. The golden drawing has no Necromancer, Cheetah, Sniper, Ape or steam, so concealment leaves it unchanged.
- `cargo fmt --check`: clean. `cargo clippy --all-targets`: zero warnings.

## Fail-on-old evidence

Each behaviour was disabled in place, the targeted test run, then the file restored from a saved copy and hashed. Sequential, one at a time.

| Experiment | Old behaviour | Result | Restore sha256 |
|---|---|---|---|
| conceal pass | `pass` returns before stepping or writing | 7 failed, 5 passed | `7b4adfcf3a7e00f09bce64b939387959272b8774b41691f2d94744c24acb99c7` |
| perch hidden | hidden forced to 0 | 2 failed (Sniper, Ape) | `b0fb7a3555f3411c46fd5965d2090a7247323d8cdff86239a189d619809f0851` |
| acquisition | `nearest_enemy_seen` falls back to the unfiltered scan | 1 failed (hidden skip) | `20e2756a0223a4a36e441fdf1dbf27000105a516dd7b16a8ee22904fde971dba` |
| flame steam | `steam.add` skipped | 1 failed (deep-water steam) | `fb90abd9bb7f19b29958ee35edc241b6b18bed31452b3747890c8d65b5888615` |
| water steam | `steam.add` skipped | 1 failed (burning body on water) | `f18116660ce4a4a64cd385a8e5c325e164686941be70aa82af45aa8fb4140175` |

The steam field module itself cannot exist at HEAD, so its tests fail on old by construction, not only by a disabled line.

## Known consequence: the `skeleton-boar` demo stalls

`cargo test --lib demo` is red on one test, `the_skeleton_boar_scene_reaches_a_result_with_a_risen_boar_row`: the round never reaches the card in 18000 frames. Cause is measured, not guessed: with the lurk floor disabled the same test passes (`NO_LURK=1`, a temporary experiment, removed again). The Necromancer declares `lurk 60` (`:18344`), so both teams' Necromancers stay concealed beyond 60 px and the survivors never close. The diagnostic run at 21599 ticks left live Necromancers on both teams while the rest of team 0 clustered near the team 1 centroid, which is the midpoint between two hidden Necromancers. The bundle has no round time limit either (`watchRound`, `:10443-10461`), so the reference would also never end that round. The demo scene needs a re-tune, but `demo.rs` and `demo_tests.rs` are out of this brief's file scope, so nothing there was touched. Recommended: put both Necromancers on one side, or drop them from that scene, or add a bounded draw.

## Divergences and gaps

- Renderer steam draw is not ported (visual scope).
- The flow-field seed filter and the cohort hunt lurk filter read `unseen` in the bundle; this port has no unit-type cohorts and no enemy flow field, so those two consumers are not wired. The existing `cohort_intel.rs` note already records the deferred lurk filter.
- The `Ft` target-refinement function (`:4225-4330`) is a bounded port here: `acquire` picks the nearest visible enemy, as before, and now applies the conceal mask and steam block. The `H` retention arm is not modelled because the port has no separate remembered-target argument.
- No world reset exists to clear steam on: a battle builds a fresh `World` and `SteamField::clear` is available for any future reset path.

## Process notes

- Two early test runs were piped through `tail`, which is banned for a test run. Every later run redirected to a file and read the file.
- No `sed`, no shell `read`, no `rg -rn`, no `python3`, no background shell, no commit or push.
