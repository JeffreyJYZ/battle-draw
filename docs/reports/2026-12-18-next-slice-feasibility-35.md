# Next-slice feasibility audit 35

Base `9c4764a` (PR #195) + `c8fb565` (PR #196). Static source + bundle only.

## Findings

### 1. `water_life.rs` emits an extra 0.8 Steam puff and gates AntHill drown damage behind burning (medium)

`src/sim/water_life.rs:97-118`: the `if burning && !(giant && depth < DEEP_LEVEL)` block does two things the bundle does not.

- Emits a second 0.8 Steam puff (`KINDLED_PUFF_SIZE`) at `p.y - 1.5*radius` for every burning+kindled body entering water. Bundle `c3:856-868` quench branch emits only the burn puff `1 + radius/12` at `S - radius`; the 0.8 puff lives only in the kindled-clear branch (`c3:873-881`). Port doubles the hiss puff whenever a burning kindled body is quenched.
- Nests the AntHill drown damage + splash (`HILL_DROWN_PER_SEC`, `HILL_SPLASH_SIZE`) inside that burning gate. Bundle `c3:882-884` runs the AntHill damage every wet tick, independent of burn/kindled. A wet AntHill that is not currently burning takes no drown damage and never splashes in the port.

Fix: delete the kindled puff from the burning branch (lines 100-108); move the AntHill block out of the burning condition so it runs for any wet AntHill. ~10 lines. Add a test: wet AntHill with `burning=0`, `kindled=false` loses HP at `HILL_DROWN_PER_SEC*min(1,depth)*dt`.

### 2. `unit.rs` is 225 lines, 25 over the repo cap (hygiene, non-blocking)

`src/sim/unit.rs` grew 221 -> 225 with `kindled`. Pre-existing over-cap (221). Not a correctness defect; split if a future edit lands. No functional impact.

## Verified clean

- Arrow ignite: `projectile_arrow.rs:77-80` calls `fire::kindle(w,j,IGNITE_SECONDS)` exactly when `p.alight`, matching `c3:3863` (`l>=0 && p.alight[e] && B.m(t,l,W.a)`); `IGNITE_SECONDS=4.0` = `W.a`. Good.
- `fire::kindle`: wet gate returns before `kindled=true` (`fire.rs:114-116`), matching `c3:11066`; `kindled` set at `:117` before timer, matching `:11069`; burn-time override and `rng.range(0.5,1)` match `:11068`/`:11081`. Good.
- Giant deepen condition: `water_life.rs:98,125` uses `giant && depth < DEEP_LEVEL`, matching `c3:871` (`j && !(E >= y.a)`). Good.
- Steam puff: burn puff origin `p.y - radius`, size `1 + radius/12` matches `c3:861-863`; kindled-clear puff origin `p.y - 1.5*radius`, size `0.8` matches `c3:876-878`. Good.
- `kindled` clearing: `water_life.rs:125-134` clears with 0.8 puff unless Giant in deep water, matching `c3:870-881` (oil `burningAt` has no port counterpart, treated false). Good.
- Shooter def detection: `attack_fire.rs:136-142` uses `def.name` of the shooter (`UNIT_DEFS[w.units[i].def]`), Flamethrower always true, Archer copies `w.units[i].kindled`, others false, matching `c3:1986` and `c3:22397`. Good.
- Hat draw: `hats.rs:47` `yh = mm - xh`, shadow on `mm` with `*2.2` at `:50`, matching `c3:27166-27188` and `:27170`/`:25190`. Good.
- Eye stroke: `eye_close.rs:40` `0.065 * f.body_radius()`, matching `c3:22213` `0.065*s`. Good.
- Peel toss: `peel_pool_runtime.rs:163` calls `toss(w,r,ux,uy,70.0,260.0)` before stun floor, matching `c3:119-123`. Good.

## Report factual errors

- `docs/reports/2026-12-18-audit34-fixes.md` line 18: `hat_chance` roll is `explosion.rs:176`, not 183. Confirmed. No other factual errors in audit-34 report.
- `docs/reports/2026-12-18-full-alight.md`: `SnapProjectile` lacks `alight` (sim-only) is accurate; no factual errors found.
- `docs/reports/2026-12-18-next-slice-feasibility-34.md`: duck-eye bundle cite `c3:22213` is correct but that line is a 203 KB minified string; cite as range. No other factual errors.

## Recommended next action

Apply the two water_life.rs edits (remove extra kindled puff from burning branch; ungate AntHill drown damage/splash), add a regression test for a wet non-burning AntHill, then run `cargo test --lib water_life`. No other concrete defects found.