# 2026-12-16 — colony and flock audit: PARITY rows 11-21

Read-only audit of `PARITY.md` rows 11 through 21 against the bundled reference. Tree checked at `629fcba` (`fix: the AI sees, reacts and reaches as the bundle does (#133)`); the only working-tree files are the two untracked briefs. No source file, no build, no capture, no commit was touched. Bundle paths are relative to `docs/research/assets/`; `c3` is `c3e6031.pretty.js`, `m527` is `module527.txt`.

Method: for each row I read the row's claim, both cited bundle ranges and both cited source ranges line by line, then followed the helper functions each cited range calls. "Match" below means every item named in the claim agrees; unrecorded mismatches found in the cited code are listed separately even when they sit outside the claim sentence.

## Verdict summary

| Row | Claim items | Extra findings | Verdict |
|---|---|---|---|
| 11 | same-cohort, per-state weights | cohort scope and reach of separation, alignment baseline, latent `idleSpread` gap | claim matches; 3 unrecorded mismatches, 1 latent gap |
| 12 | hopper/airborne, depth, declared pace, swim clamp, formula, wake | none | clean |
| 13 | declared value only (Alligator 0.5) | `wet()` footprint test in place of `wetAt` | declared value matches; 1 unrecorded mismatch |
| 14 | 1.5 food/egg, 3 s, 0.2 share | inert first-hatch guard | clean |
| 15 | colony only at a drawn hill, one per cluster | none | clean |
| 16 | radius 7, hp 150, mass 1e3, burn 0.35/8 s | none | clean |
| 17 | soldiers first, radial 80, spread, four Dust puffs | none | clean |
| 18 | banks `3*mass`, waits for the hauler ring | none | clean |
| 19 | ignite hauler 4 s, `plague = 20` | none | clean |
| 20 | 5 s arm, 0.08 s burst, live cap | live cap absent in the bundle's alarm arm | 5 s and 0.08 s match; 1 unrecorded mismatch |
| 21 | validated foe, 450 px, 110+r arm | ant-damage foe record and alarm missing | validation and arm match; 1 unrecorded mismatch |

---

## Row 11 — Flock steering

### Bundle

`c3:16713-16945`, the `Z(t)` steer. The neighbour loop gathers cells, skips dead/leaping/climbing units (`:16780`, `:16834`), and applies these filters before accumulating anything:

- `:16777-16778` `$ = at[i]`, `wt = ct[i]`, where `at = u.group` and `ct = u.faction` (`c3:16727`, `:16730`).
- `:16836-16842` `$ >= 0 && at[c] === $` accumulates `It/Ht` (neighbour velocity), `Ct/Ft` (neighbour position) and increments `Gt`. This is the same-cohort gate, and it gates alignment and cohesion only.
- `:16843-16847` a different-faction neighbour is skipped only when one body is underfoot and the radius ratio exceeds `T = 6` (`:16710`). Other factions and other types therefore still reach separation.
- `:16849-16854` low-lying versus ordinary bodies are skipped, except props.
- `:16855-16862` same-colony neighbours are skipped when a hill or the indoors test `nt(mt,u,i)` is involved.
- `:16863-16865` `d = L + Z[c]` (own plus neighbour radius), `f = d * Rt` with `Rt = c.personalSpace` (`:16779`); a neighbour further than `f` is skipped.
- `:16877-16901` `s = 1 - m/f`, `Nt += e*s`, then `qt += Nt*c.separation` (`:16931`).
- `:16933-16941` `ce = c.flockByState[re]`, `le = re === Idle && c.idleSpread !== undefined ? c.idleSpread : 1` (`:16935`), `a = c.alignment*ce/(le*le)` and `c = c.cohesion*ce/(le*le)`; the terms are `(It/Gt - qt)*a` and `(Ct/Gt - h)*e`, where `qt` is the accumulator **after** separation (`:16931` runs first).
- `:16945` `t = charging ? 0 : c.formation * c.formationByState[re]`.

Per-def numbers: Soldier `personalSpace 1.25, separation 38, alignment 0.3, cohesion 0, flockByState [1,1,0.3,1,0.3,0.25]` (`c3:12380-12389`); Rat `[1,0.6,0.15,1,0.2,0.5]` with `idleSpread 1.8` (`c3:13864-13875`); Ape `[1,0.6,0.2,1,0.2,0.6]` with `idleSpread 2` (`c3:17274-17282`).

### Ours

`src/sim/flock.rs:25-97`, `src/sim/defs.rs:30-51`, `assets/data/unit-stats.json:2-23`.

- `flock.rs:54-56` `if w.units[k].def != own_type { continue }`; `:57-59` `if cohort >= 0 && w.units[k].cohort != cohort { continue }`. Both gates apply to every neighbour, separation included.
- `flock.rs:38-41` `reach = f.separation.max(f.personal_space * my_radius * 2.0).max(my_radius * 2.0)`.
- `flock.rs:67` `s = 1.0 - d/reach`, `:77-86` cap 1.5 then `out = goal + sep*f.separation`.
- `flock.rs:28` `weight = f.weight(state)`, `:87-95` `a = f.alignment*weight/(spread*spread)` and `c = f.cohesion*weight/(spread*spread)`, with `(align/n - goal)*a` and `(coal/n - me)*c`, where `goal` is the entry goal. `:88` `spread = DEFAULT_SPREAD = 1.0` (`flock.rs:16`).
- `defs.rs:44-50` indexes `flock_by_state` and `formation_by_state` by state; the JSON arrays equal the bundle's for Soldier, Rat, Ape and the other brushed units checked.

### Per-item comparison

- **Same-cohort gate:** match for alignment and cohesion. Both use `group >= 0 && neighbour.group == own group` and both accumulate mean neighbour velocity and mean neighbour position only over that set. Caveat below: ours also gates separation by cohort, the bundle does not.
- **Per-state weights:** match. `flockByState[state]` values are byte-equal where checked; `weight()` and `formation_weight()` index the same six-state order (`defs.rs:26-27`), and the state order is confirmed by row 10's audit.

### Unrecorded mismatch 1: separation is cohort- and type-gated, and its reach is the weight

Bundle separation reaches `personalSpace * (ownRadius + neighbourRadius)` (`c3:16863-16865`, `:16779`) and considers other types and factions subject to the size, low-lying and colony filters. Ours reaches `max(separation, personalSpace*2*ownRadius, 2*ownRadius)` (`flock.rs:38-41`) and drops every different-def or different-cohort neighbour (`flock.rs:54-59`).

Values for a Soldier (radius 8.63, `personalSpace 1.25`, `separation 38`): bundle reach `2*8.63*1.25 = 21.58 px`; ours `max(38, 21.58, 17.26) = 38 px`, 1.76x wider. At a neighbour 30 px away the bundle applies no separation at all; ours applies `dir*(1-30/38)*38` up to 8 px/s. At 5 px an Ape (radius 13.5) is a legal separation neighbour in the bundle (ratio 1.56 < `T=6`) but ours drops it outright. The existing pin `flock_ignores_a_different_unit_type` (`src/sim/ai_flock_tests.rs:37-55`) asserts an Ape 5 px from a Soldier changes the steer by zero, so it fails the moment this is corrected.

Normal-path branch: `step_move.rs:36` calls `ai::steer` inside `seek`, which runs for `ADVANCE|ENGAGE`, `CHARGE`, `FLEE` and expired-hold `ALERT` (`:45-133`). Behavioural size: crowding between brushes and cohorts is under-pushed past 21.6 px and over-pushed from 21.6 to 38 px; in a mixed army the difference is a few px/s per neighbour and accumulates over the approach.

### Unrecorded mismatch 2: alignment baseline

Bundle `(It/Gt - qt)*a` uses `qt` after `qt += Nt*separation` (`c3:16931`, `:16939`). Ours `(align.x/n - goal.x)*a` uses the entry goal before separation is added (`flock.rs:83-95`). With the separation cap of 1.5 and the Soldier's `separation 38`, the bundle's alignment baseline can be up to 57 px/s ahead of ours; at `alignment*flockByState = 0.3` the alignment term differs by up to 17.1 px/s. Same normal path as mismatch 1. Behavioural size: in a dense cohort the bundle's alignment partly cancels its own separation, ours does not, so ours holds a tighter, more jittery formation.

### Latent gap: `idleSpread` absent

Bundle `le = idleSpread` for `Idle` and divides both alignment and cohesion by `le^2` (`c3:16935`, `:16938`, `:16940`); values are Rat 1.8 (`c3:13873`), Ape 2 (`:17280`), Cheetah 2 (`:23156`), Giant 2.5 (`:21393`). Ours declares no `idle_spread` field and hardcodes 1.0 (`flock.rs:16`, `:88`). For an idle Rat that is 3.24x too much alignment and cohesion, 4x for Ape and Cheetah, 6.25x for Giant. **No normal-path branch reads it today:** `step_move.rs:134` sends `IDLE` to `brake` without calling `seek`, and `state.rs:101-108` promotes `IDLE` to `ADVANCE` on the first brain tick because `step.rs:97` passes `dist = infinity` when there is no target. So this is a latent code gap, not a behaviour change; it is not worth a row edit on its own.

### Proposed replacement row text (row 11)

> | 11 | Flock steering | differs | `sim/flock.rs:25-135` | `c3:16902-16941` | Same-cohort gate and the six-state `flockByState`/`formationByState` arrays match. Audited 2026-12-16 (`docs/reports/2026-12-16-colony-flock-audit.md`) and found three unrecorded differences in the cited steer: separation reach is `max(separation, personalSpace*2r, 2r)` here against the bundle's `personalSpace*(ownRadius+neighbourRadius)` (Soldier 38 px against 21.58 px), and separation drops different-type and different-cohort neighbours the bundle still feels (an Ape 5 px from a Soldier changes nothing here); alignment subtracts the entry goal here but the post-separation accumulator in the bundle (`c3:16931` before `:16939`), a difference of up to 17.1 px/s for a Soldier. The bundle's `idleSpread^2` divisor for `Idle` is also absent, but `IDLE` never calls `steer` here and promotes to `ADVANCE` on tick 1, so it is latent. |

### Test assertion that would fail on today's value

- Separation reach: assert `steer` on a Soldier with a same-cohort Soldier 30 px away produces no separation component. Today `s = 1 - 30/38 = 0.21` yields about 8 px/s.
- Separation scope: assert a same-cohort Ape 5 px from a Soldier bends the Soldier's steer away; `ai_flock_tests.rs:51-54` currently asserts the opposite and would have to be rewritten.
- Alignment baseline: assert an idle-Advance Soldier's alignment term equals `0.3 * (meanNeighbourVel - (goal + sep*38))`; today it uses `goal` alone.

---

## Row 12 — Per-unit water pace

### Bundle

`wade` (`c3:12131-12138`): `if (cells===0 || t.hopper || u.z[i]>0) return 1`; `e = depthAt(x,y)`; `if (e < f) return 1` (`f = 0.05`, the wet level); `if (waterPace !== undefined) return waterPace`; `t.swims && (e = min(e,l))` (`l = 0.45`, `c3:11953`); `n = min(1.3, max(0.45, 9.5/radius))`; `return max(0.35, 1 - 0.8*e*n)`. `wetAt` (`c3:12250-12256`): `!(cells===0 || z>0 || climb!==0)` and `(aquatic ? depthUnder : depthAt) >= f`.

### Ours

`src/sim/terrain_hazards.rs:30-45`, `:110-168`; `defs_table.rs:46-57`; `colony_consts.rs` not involved.

- `wade_pace`: `hopper_for(name) || depth < WET_DEPTH` gives 1.0 (`:32-34`); `water_pace()` returns the declared value (`:35-37`); swimmers clamp to `SWIM_DEPTH = SHALLOW_LEVEL` (`:38-42`, `:49`); `n = (9.5/radius.max(0.1)).clamp(0.45,1.3)` and `(1-0.8*depth*n).max(0.35)` (`:43-44`). `WET_DEPTH = WET_LEVEL` (`:51`).
- `apply_fluids`: `depth = if airborne { 0.0 } else { w.depth_at(p) }` (`:140`), so no grid, airborne and off-pond all read as dry (`:141-145`). Wake: `wakeless = airborne || climb > 0`, aquatic uses `depth_under`, others `depth_at`, splat only at `depth >= WET_DEPTH && speed >= 12` with depth `-max(0.12, 0.0012*speed)` over `max(3, 0.6*radius)` (`:152-167`), matching `c3:28039-28047`.
- `hopper_for` is Slime only (`defs_table.rs:55-57`); the bundle's two hoppers are Slime (`c3:18734`) and Frog (`c3:19605`, no Frog brush here). `swims_for` is Alligator, Piranha, Rat, Ant, SoldierAnt, Snake (`defs_table.rs:46-51`), matching the bundle's `swims: !0` blocks at `c3:2099`, `:5186`, `:13831`, `:14712`, `:15016`, `:20780` plus the absent Barrel and Frog. Declared paces match: Dragon 0.7 (`c3:1441`), Alligator 1.5 (`:2104`), Piranha 1 (`:5187`), Roman 0.55 (`:5524`), Rat 1.15 (`:13830`), Zombie 0.6 (`:15223`), Ape 0.5 (`:15905`, `:17242`), Snake 1.2 (`:20781`), against `unit-stats.json:2-23`.

### Per-item comparison

Every item in the claim matches: hopper and airborne early-outs, depth gate, declared-pace override, swim clamp, the `9.5/radius` clamp, the `0.35` floor, and the wake's `wetAt` reading. No unrecorded mismatch found in the cited ranges.

### Verdict

Clean. No replacement text proposed.

---

## Row 13 — Per-unit water armour

### Bundle

`c3:10990-11004`: `h = f.c[u.type[e]]`; `void 0 !== h.waterArmor && t.water.wetAt(u,e) && (n *= h.waterArmor)` (`c3:11000`) before `hp -= n*m`. Only Alligator declares it, `waterArmor: 0.5` (`c3:2101`). `wetAt` is `c3:12250-12256`: skips no-grid, `z>0` and `climb!==0`; aquatic bodies use `depthUnder`, others `depthAt`; both need `>= f = 0.05`.

### Ours

`src/sim/damage.rs:90-117`, `:44-47`, `:68-74`.

- `dmg *= UNIT_DEFS[def].water_armor.unwrap_or(WATER_ARMOR_DEFAULT)` under `if wet(w,target)` (`:111-115`), with `WATER_ARMOR_DEFAULT = 1.0` (`:47`) so undeclared units are unaffected. `defs.rs:93` holds the optional field; `unit-stats.json:14` gives Alligator 0.5.
- `wet(w,i)` (`:69-74`) is `w.terrains.iter().any(|tr| tr.kind == TerrainKind::Water && tr.contains(p))`.

### Per-item comparison

- **Declared value only:** match. Alligator 0.5 on both sides; no other brush declares water armour (`c3:2101` is the only `waterArmor:` in the bundle).
- **Wet predicate:** unrecorded mismatch. Bundle requires `wetAt`, ours uses terrain-footprint membership. Ours has no airborne gate, no climb gate, no aquatic `depthUnder` branch and no `0.05` depth threshold.

### Reachability and behavioural size

Normal-path branch is `damage::apply_cause` (`damage.rs:90`), reached from `explosion.rs:132` for blasts. Melee, projectile and blast triggers skip airborne targets (`attack.rs:30-32`, `projectile_hit.rs:25`, `blasts.rs:26`, `:55-60`), but `explosion.rs:119-132` itself does not, so an Alligator tossed over a pond and caught by a grenade while `z>0` takes 125*0.5 in ours where the bundle applies no reduction. Shallow water inside the drawn footprint with grid depth below 0.05 produces the same false reduction. Size: a single blast is halved (up to 62.5 damage on a Grenadier's 125), uncommon but large when it occurs. Climbing is moot for Alligator.

### Proposed replacement row text (row 13)

> | 13 | Per-unit water armour | differs | `sim/damage.rs:110-115`, `:69-74` | `c3:11000`, `:12250-12256` | Declared value matches (Alligator 0.5, the bundle's only declaration). Audited 2026-12-16 (`docs/reports/2026-12-16-colony-flock-audit.md`): the `wet()` guard here is a Water-terrain footprint test with no airborne, climbing, aquatic `depthUnder` or `0.05` depth gate, where the bundle calls `wetAt`. An Alligator hit by a blast while airborne over a pond takes half damage here and full damage in the bundle. |

### Test assertion that would fail on today's value

Place an Alligator at `z > 0` over a water terrain, call `explosion` with a blast it can reach, and assert the hp loss equals `damage*fall`. Today `damage::wet` returns true from footprint membership and the loss is half.

---

## Row 14 — Colony hatch, food and caps

### Bundle

`c3:4580-4589`: `for (; food >= 1.5 && n + eggs < 40;) { food -= 1.5; eggs++ }`; `if (eggs === 0) { nextHatch = time+3; return }`; `if (time < nextHatch) return`; `eggs--; nextHatch = time+3`; `n >= 16 && soldiers < 0.2*(n+1) ? soldiers++ : workers++`. Here `n = l = indoors + poured` (`c3:4566-4569`). `m527:262-355` is the ant brain that banks `0.3` food on a returning ant (`:348`) and digs `dug += (1/60)*2` (`:315`).

### Ours

`src/sim/colony_hatch.rs:19-49` with `colony_consts.rs:18-40`: `FOOD_PER_EGG 1.5`, `HATCH_INTERVAL 3.0`, `EGG_CAP 40`, `SOLDIER_FROM 16`, `SOLDIER_SHARE 0.2`. The loop at `colony_hatch.rs:20-23`, the empty-egg arm at `:24-27`, the timer at `:35-39` and the soldier/worker test at `:40-48` are the same expressions. `colony.rs:128` calls `hatch` every tick, so the extra `next_hatch <= 0` guard at `:31-34` can never fire on the normal path: the empty-egg arm arms the timer on every tick before food arrives. `LIVE_CAP 15` (`colony_consts.rs:23-25`) matches `Qt[e] < 15` (`c3:4664`).

### Per-item comparison

All claimed items match: 1.5 food per egg, 3 s cadence, 0.2 soldier share with the `n >= 16` gate, and the 40-egg backlog. The extra guard is inert. No unrecorded mismatch.

### Verdict

Clean. No replacement text proposed.

---

## Row 15 — Colony only at a drawn hill

### Bundle

`m527:127-153`, the Ant `init`: if `col.spawning > 0` the unit joins that colony; non-Ants return; otherwise scan colonies of the same team, prefer one with the same `group`, then the nearest inside `n = 150` (`:139`, `:148-149`); `e < 0` creates a colony at the ant's own position (`col.create(u.x[i], u.y[i], g, time, team)`, `:151`), falling back to the nearest overall (`:152`). `c3:4487-4509` spawns one `Y.e.AntHill` at the chosen site and stamps `col.hill`, `col.hillGen`, `col.hillHp` and `nextOut = time+0.6`.

### Ours

`src/sim/colony_hill.rs:23-73`: `JOIN_RADIUS 150` (`:25`), `is_ant` and `is_soldier_ant` (`:38-48`), `seed` scans one team's ants in spawn order, joins the first seed within the radius and otherwise pushes a new `Seed` at the ant's position (`:53-72`). `colony_seed.rs:48-55` creates one `Colony` per seed and calls `spawn_hill` (`hill.rs:56-76`) with the extracted aim `(0,1)` and owner slot.

### Per-item comparison

Claim matches: one colony per ant cluster, at the drawn ants, and none without an ant. Group preference and the `spawning` override are absent, but neither is reachable here: hatching increments reserve counters instead of spawning units that need `init`, and a team's cohorts are already per team.

### Verdict

Clean. No replacement text proposed.

---

## Row 16 — Hill as a real prop unit

### Bundle

`m527:400-424`: `G = 7`, `B = 5` (`:400-401`), `z = 150` (`:405`), `type AntHill`, `prop: !0`, `unpaintable: !0`, `radius G`, `radiusJitter 0`, `mass 1e3`, `density 99`, `conductivity 1`, `maxHp z = 150`, `flammability 0.35`, `burnTime 8`, `infectable !1`, `brushSpacing 40` (`:409-424`); `D(t) = (G+B*t)*l.o` (`:402-404`). Spawned by `t.spawnUnit(Y.e.AntHill, ...)` (`c3:4501`), found by unit type (`c3:6740`, `:3871`). The duplicate block at `c3:15038-15062` carries the same constants.

### Ours

`src/sim/defs_table.rs:81-90` defines `HILL "AntHill"`, `HILL_RADIUS 7`, `HILL_HP 150`, `HILL_MASS 1000`, `HILL_FLAMMABILITY 0.35`, `HILL_BURN_TIME 8`; `:147-178` builds the body from the Ant def, zeroes damage, speed, sight, hunt, reaction and flock, sets mass and strength to `HILL_MASS`, `brush_spacing 40`, and the two burn constants. `hill.rs:56-76` spawns it as `UnitKind::AntHill` with `aim (0,1)`, `cohort -1` and no perception (`next_think = u64::MAX`). `hill.rs:44-47` identifies it by unit kind. Tests `battle_tests_hill.rs:41-45` pin radius and max HP.

### Per-item comparison

All four claimed numbers match, as do prop, unpaintable, brush spacing and the lack of attack or sight. No unrecorded mismatch.

### Verdict

Clean. No replacement text proposed.

---

## Row 17 — Hill death releases the colony

### Bundle

`c3:4520-4562`, `re(t,e)`: when the hill is not current (`!isCurrent`) or its hp is 0, spawn `indoors` reserve ants at `col.x/y + cos(a)*r*0.6`, `sin(a)*r*0.4` with `r = Yt.n(col.size)` (`c3:4531`), type `s > 0 ? SoldierAnt : Ant` with `s` starting at `col.soldiers` and decrementing each spawn (`:4533-4545`), velocity `80*cos(a)`, `80*sin(a)` (`:4548-4549`), `colony = 0` (`:4547`). Then release all live units with `colony === e+1` (`:4552-4553`), drop every claim and clear its ghost (`:4554-4560`), set `alive = 0` and workers and soldiers to 0 (`:4561`). `m527:455-466` adds four `Dust` puffs at `x + signed()*radius`, `y + signed()*radius*0.5`, size `0.9`.

### Ours

`src/sim/hill_death.rs:39-67` does the release, claim drop and reserve clear; `:71-111` spills `workers+soldiers` ants with soldiers first (`saturating_sub` at `:90`), at `spill_radius(size) = (7+5*size)*1.1` (`:25-27`) times `0.6/0.4` (`:96-99`), velocity `SPILL_SPEED 80` (`:18`, `:101-104`), `colony = 0` (`:106`). `:115-126` adds `DEATH_PUFFS 4` at size `DEATH_PUFF_SIZE 0.9` with the same signed offsets. The `1.1` scale is the bundle's own: `m527:403` uses `l.o`, `l = n(380)` (`m527:51`), and module 380 exports `o = k` with `k = 1.1` (`c3:10846-10847`, `:10870`).

### Per-item comparison

Claim matches: soldiers first, radial 80, the size-based spread and four Dust puffs. No unrecorded mismatch.

### Verdict

Clean. No replacement text proposed.

---

## Row 18 — Corpse feeding banks `3*mass`

### Bundle

`c3:4419-4428`, `se(t,e,n,s)`: `col.food += Yt.g * (r ? r.mass : 1) * (c ? 0.5 : 1)` (`:4424`), `eaten = 1` (`:4425`), with `Yt.g` resolving to 3 (`m527:12-13`, `:74`; `m527:64` also declares `E = 3`). The bank waits for the crew at `c3:4621` (`if (Ut[q] < h) continue`), where `h = ae(t,s)` is `mass < 0.7 ? 1 : min(8, ceil(2*sqrt(mass)))` (`c3:4414-4418`) and `Ut[q]` counts haulers whose slot is within 14 px of the body (`c3:6760-6763`). The final reach is `v < 0.5*size + 6` (`c3:4627`).

### Ours

`src/sim/colony_consts.rs:80-109`: `CORPSE_FOOD 3`, `CORPSE_BURNED 0.5`, `CORPSE_MASS_FALLBACK 1`, `CARRY_REACH 6`, `HAULER_RING 14`; `:159-165` `hauler_count` is the `ae` expression. `colony_carry.rs:50` banks only at `gap <= reach && arrived >= wanted`, with `arrived` counting hauls inside `HAULER_RING` (`:127-136`) and `wanted` reading the corpse mass (`:140-146`); `bank_corpse` at `colony_hatch.rs:64-67` adds `3*mass*scale`. `colony_carry.rs:148-153` exposes the same worth formula.

### Per-item comparison

Claim matches: 3 times mass, half when burning, and the wait for every wanted hauler in the 14 px ring, with the same wanted-count law and the same `0.5*size+6` reach. No unrecorded mismatch.

### Verdict

Clean. No replacement text proposed.

---

## Row 19 — Corpse feeding side effects

### Bundle

`c3:4426-4427`: `c && B.m(t, n, W.a)` ignites the hauler for `W.a = 4` s (module 509, `f = 4`, `c3:13660-13674`), where `n` is the ant whose slot was within reach (`c3:4622`); `o.status[s] & Sick && (col.plague[e] = 20)`, with `Sick = 2` (`c3:15399`) set on death from `kt.e(u,i,time)` (`c3:6670-6677`), the plague-positive predicate (`c3:12488-12513`).

### Ours

`src/sim/colony_carry.rs:92-117`: `burning = u.burning > 0`, `sick = u.plague > 0` (`:98-99`); burning calls `fire::kindle(w, ant, fire::IGNITE_SECONDS)` (`:112-114`), with `IGNITE_SECONDS 4` (`fire.rs:47`); sick sets `colony.plague = CORPSE_PLAGUE 20` (`:115-117`, `colony_consts.rs:88-91`). `ant` is the haul whose gap satisfied the bank gate (`colony_carry.rs:45-51`), so it is the hauler in reach. Plague is cleared by burning (`plague.rs:91-93`), matching the bundle's death-time status snapshot.

### Per-item comparison

Claim matches: 4 s ignite on the banking hauler and `plague = 20` from a sick corpse. No unrecorded mismatch.

### Verdict

Clean. No replacement text proposed.

---

## Row 20 — Alarm pour window

### Bundle

`c3:4639-4659`: `y = hillHp[e] - hp[hill]`, `hillHp[e] = hp[hill]`, `y > 0.5 && alarmUntil[e] = v + Yt.a` (`Yt.a = N = 5`, `m527:375`). Then `if (v < alarmUntil[e]) { if (v >= nextPour[e]) { for (o=0, r=max(1, aimY[hill]); o<r && col.indoors(e)>0; o++) le(t,e,Defending,o); nextPour[e] = v + 0.08 } return }`. The pour helper `le` (`c3:4710-4733`) spends a reserve unit, increments the live count `Qt[e]++` and spawns; it does **not** check `Qt[e] < 15`. The `Qt[e] < 15` guard belongs to the forage and corpse arms at `c3:4665` and `:4670`, not to the alarm arm.

### Ours

`src/sim/colony.rs:141-143` gates on `time < alarm_until`; `colony_pour.rs:60-85` checks `time < next_pour` (`:61-63`), takes `width = hill.aim.y.max(1)` (`:64-66`), pours while indoors remain (`:67-70`), sets `next_pour = time + ALARM_POUR` (`:84`) with `ALARM_POUR 0.08` (`colony_consts.rs:56-57`) and `ALARM_ON_DAMAGE 5` (`hill.rs:25-27`). It also breaks when `ant::live_ants(w, colony) >= LIVE_CAP` (`colony_pour.rs:73-75`), citing `c3:4664`.

### Per-item comparison

- **5 s arm:** match (`N = 5`, `ALARM_ON_DAMAGE 5`).
- **0.08 s burst:** match (`c3:4657`, `ALARM_POUR 0.08`).
- **Live cap:** unrecorded mismatch. The bundle's alarm arm has no `Qt < 15` test; the citation at `c3:4664` is the forage arm. Ours stops pouring once 15 colony ants are alive, even with reserve left.

### Reachability and behavioural size

Normal-path branch: `colony.rs:141-142` calls `pour_alarm` for every tick inside the 5 s window. A colony with reserve above 15 can pour one defender per 0.08 s per width unit in the bundle, up to about 62 pours in the window at width 1, while ours stops at 15 live ants. With `aim.y` up to 4 (`hill.rs:34`, the `min(4, 1+floor(size))` entrance count) the bundle's ceiling is roughly 248 pours against our 15. Behavioural size: a large, alarmed colony fields up to four times the entrance width per burst in the bundle; ours can be outnumbered by a single defender wave.

### Proposed replacement row text (row 20)

> | 20 | Alarm pour window | differs | `sim/colony_pour.rs:85-131`, `:60-85` | `c3:4639-4659`, `:4710-4733` | 5 s arm and 0.08 s burst match. Audited 2026-12-16 (`docs/reports/2026-12-16-colony-flock-audit.md`): the claimed live cap does not apply here. The bundle's alarm arm (`c3:4651-4657`) tests only `indoors > 0`; `Qt[e] < 15` is in the forage and corpse arms (`:4665`, `:4670`) and `le` itself (`:4710-4733`) has no cap. Ours breaks at `LIVE_CAP 15` (`colony_pour.rs:73-75`), so a colony with reserve above 15 stops defending where the bundle keeps pouring. |

### Test assertion that would fail on today's value

Seed a colony with 20 reserve units and 15 live ants, arm `alarm_until = time + 5`, step one tick past `next_pour`, and assert the live count rises to 16. Today `colony_pour.rs:73-75` breaks before spending a reserve unit and the count stays 15.

---

## Row 21 — Alarm foe record and defence

### Bundle

Foe validation (`m527:177-182`, identical at `c3:14810-14815`): `w = foe`; `w >= 0 && (!isCurrent(w, foeGen) || hp[w] <= 0 || dist(foe, colony) > 450) && (foe = -1)`; then while it is current every defending ant charges it. Arm (`c3:14816-14830`): `r = dist(foe, colony) - foe.radius < M + (settled ? hill.radius : 40)` with `M = 110` (`m527:63`); `c = dist(foe, ant) - foe.radius - ant.radius < 30`; `r || c || foe === remembered || subState === Defending` sets `Defending`, `timer = time + T` with `T = 3` (`m527:75`). The foe is recorded by two hooks: the hill's `onDamaged` (`m527:445-452`, any hit) and every ant's `onDamaged` (`m527:356-371`), which arms the alarm and records the attacker when the ant is within `M + L = 170` px of the colony centre (`L = 60`, `m527:374`) or is already defending.

### Ours

`src/sim/hill.rs:155-163` `foe_target` checks alive, hp, generation and the 450 px cut; `colony.rs:112-121` clears `colony.foe` when it fails and stamps the current foe onto defending ants. `colony_defend.rs:28-44` implements `arm_reach = ANT_ARM(110) + hill.radius` or `110 + SCOUT_ARM(40)` (`colony_consts.rs:63-69`), `near_hill` and `adjacent` with `ADJACENT_REACH 30`, and `:48-70` arms on those plus the remembered foe and the already-defending state, with `DEFEND_HOLD 3`. The hill hook is `hill.rs:98-105`, `:136-147`.

### Per-item comparison

- **Validated foe:** match. `foe_target` uses the same generation, alive, hp and 450 px conditions and `colony.rs:114` clears it.
- **450 px:** match.
- **110+r arm:** match, including the 40 px no-hill branch, the 30 px adjacency and the 3 s defend timer.
- **Foe record on ant damage:** unrecorded mismatch. `damage.rs:191-198` routes an ant's `onDamaged` only to `ant::retreat_on_damage` (`ant.rs:148-161`), which handles the c3 retreat trigger but never arms `colony.alarm_until` and never sets `colony.foe`. The bundle's ant hook at `m527:356-371` does both.

### Reachability and behavioural size

Normal-path branch: `damage.rs:193-197` fires for every `UnitKind::Ant` or `SoldierAnt` hit. When an enemy hits a colony ant within 170 px of the hill (or one already defending) and the hill itself was not hit, the bundle sets a 5 s alarm and remembers that attacker; ours does neither. Consequence: the row-20 alarm pour never starts, and the remembered-foe charge (`colony.rs:116-121`) never fires for that attacker. Size: a skirmish in the 170 px ring around an ant hill that damages ants but not the hill loses the whole defensive response in ours; the bundle pours defenders every 0.08 s for 5 s. The `retreat_on_damage` branch still runs in both.

### Proposed replacement row text (row 21)

> | 21 | Alarm foe record and defence | differs | `sim/hill.rs:97-166`, `colony_defend.rs:27-70`, `damage.rs:191-198` | `m527:177-198`, `:356-371`, `c3:14810-14830` | Foe validation, the 450 px drop, the 110+hill-radius arm, the 30 px adjacency and the 3 s timer match. Audited 2026-12-16 (`docs/reports/2026-12-16-colony-flock-audit.md`): the bundle also records the foe and arms the alarm from any ant damaged within 170 px of the colony centre (`m527:356-371`, `M+L`); ours routes ant damage only to `retreat_on_damage` (`ant.rs:148-161`), so a hill-sparing skirmish near the ants raises neither alarm nor defender pour. |

### Test assertion that would fail on today's value

Field a settled colony, put an ant within 170 px of its hill, damage it with a known attacker while leaving the hill untouched, and assert `colony.foe == Some(attacker)` and `alarm_until == time + 5`. Today both stay unset because `damage.rs:193-197` only calls `retreat_on_damage`.

---

## Scope limits

No build, no test run, no GUI launch and no capture: every claim above is a reading of bundle and source lines. The `idleSpread` figure, the separation and alignment deltas, the airborne Alligator blast case, the alarm cap case and the ant-damage foe case are derived from the code paths named, not measured in play. The behavioural sizes are orders and arithmetic on the extracted constants, not frame captures.
