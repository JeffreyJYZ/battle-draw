# 2026-12-16 - PARITY rows 58 through 63, read against the bundle

Read-only. No source edits, no captures, no build, no test run, no commit and no push. Every citation below
was read this turn from this checkout. Bundle is `docs/research/assets/c3e6031.pretty.js` (`c3`) at the
committed extraction; ours is `src/` at this checkout (HEAD `6892961`). Row text reviewed is `PARITY.md:81-86`.
The mode gate landed in rows 26 and 30 is treated as live code, not as a pending change.

## Verdict summary

| Row | Claim | Verdict |
|---|---|---|
| 58 | Grenadier death-drop | constants match; five unrecorded mismatches (gate, damage jitter, dodge warning, infected-death skip, blast toss and hat); citation stale |
| 59 | Zombie bite infects and raises | timers and raising team match; four unrecorded mismatches (shield-scaled chance, infectable gate, skeleton gate, stat counter); raised type is a documented row-22 divergence; citation stale |
| 60 | Slime split, 3 generations | generation cap, HP, radius and mass halving match; four unrecorded mismatches (trigger, cooldown, max-HP formula, spawn offset and velocity); citation stale |
| 61 | Boar/Cavalry toss, slow, heal | every stated item matches; citations incomplete after the split into new files |
| 62 | Win conditions and grace | match, including the team-only gate; citation incomplete after the mode gate |
| 63 | Outcome bands | thresholds, labels, draw and sub line match; one unrecorded mismatch in the ratio denominator; citations stale |

## Row 58 - Grenadier death-drop

**Bundle.** The blast descriptor is `Ee` at `c3:4881-4892`: radius 50, damage 125, minFalloff 0.2,
push 220, stun 0.5, noiseRadius 380, tossUp 480, tossSpeed 190, tossFrom 0.35 and hatChance 0.6. The
death hook is `c3:5092-5124`:

- gate `u.ammo[i] <= 0 || u.attack[i] > 0.5 || t.rng.next() >= 0.25` (`:5094-5095`);
- yaw `rng.next()*2*PI` and speed `30*rng.range(0.5,1)` (`:5096-5097`);
- fuse `0.9*rng.range(0.85,1.15)` (`:5098`), yaw scatter eight bits and `bounces = 0` (`:5115-5117`);
- projectile damage `Ee.damage + 12*rng.signed()` (`:5107`), so 113 to 137, not a fixed 125;
- `apex = 5` (`:5115`), then `B.A(t, x+cos(a)*e*n, y+sin(a)*e*n, Ee.radius, n)` (`:5118-5124`).
  `B.A` is the dodge warning in module 399 (`c3:11206-11227`): bodies whose `reactTime` is shorter than
  the fuse get `dodgeX/dodgeY`, `dodgeDelay = reactTime` and `dodgeTime = fuse - reactTime + 0.25`.

The blast applier is `Q` (`c3:11103-11163`). It reaches `radius + victim radius` (`:11125`, `:11133`),
uses `falloff = max(minFalloff, 1 - dist/(radius+victim radius))` (`:11137`), multiplies by the shield
multiplier `w` (`:11138`), and tosses a living victim when `falloff*w >= tossFrom 0.35` at tossSpeed 190
and tossUp 480 (`:11147-11158`), otherwise it knocks back (`:11159`). A hat is knocked off with chance
`hatChance 0.6` whenever a toss or a corpse is hit (`:11160-11163`). A non-plasma blast centred in deep
water deals 0.4 times damage and push (`Y = 0.4`, `c3:11095`, applied at `:11109-11119`).

The lifecycle pass calls `onDeath` for every death, including one caused by an expiring infection, and
only then calls the raise `Ot` (`c3:6606-6639`, `onDeath` at `:6622-6624`, `Ot` at `:6639`).

**Ours.** `sim/specials.rs:69-82` holds the extracted constants: radius 50, damage 125, minFalloff 0.2,
push 220, stun 0.5, noise 380, fuse 0.9, jitter 0.15 and drop chance 0.25. `sim/specials_blast.rs:17-50`
spawns the projectile. Speed, fuse, radius, bounces and 25 percent all match. The only gate in
`grenadier_death_drop` is the chance (`:18-20`); the projectile's damage is the fixed constant (`:32`),
there is no apex, no dodge warning and no toss or hat fields. `sim/projectile_expire.rs:78-91` builds a
`Blast`, and `sim/explosion.rs:119-146` matches reach, falloff, shield multiplier, deep-water 0.4 factor
and knockback, but `Blast` (`explosion.rs:35-44`) has no toss fields, so every close victim is shoved
instead of thrown and no hat can be knocked off.

**Unrecorded mismatch 58a, death gate.** Bundle requires `ammo > 0 && attack <= 0.5` in addition to the
25 percent roll (`c3:5094`); ours checks only the roll (`specials_blast.rs:18`). Normal path:
`sim/battle.rs:176-184` calls the drop once for a corpse whose `hit_at` is within 1.5 ticks of death.
A Grenadier killed with an empty magazine or mid-swing drops a grenade here but not in the game. Size:
small to medium, an extra blast on a reachable subset of deaths.

**Unrecorded mismatch 58b, damage jitter.** Bundle `125 + 12*rng.signed()` (`c3:5107`); ours fixed 125
(`specials_blast.rs:32`), read by `projectile_expire.rs:83` and `explosion.rs:99-104,132`. Size: small,
the blast varies by up to 24 points in the game and never varies here.

**Unrecorded mismatch 58c, dodge warning.** Bundle schedules `B.A` at the predicted landing point
(`c3:5118-5124`, definition `c3:11206-11227`); ours has no dodge state anywhere under `src/`, so the
same units stand still until the grenade bursts. Normal path: the drop in `specials_blast.rs:17-50`
emits only a projectile. Size: medium, the game gives nearby units a reaction window before the blast.

**Unrecorded mismatch 58d, infected deaths.** Bundle fires `onDeath` before the infection raise
(`c3:6622-6624` before `:6639`); ours has `continue` at `sim/battle.rs:172-175`, so an infected Grenadier
corpse never reaches the drop block at `:176-184`. Size: small, a missing grenade on a bitten Grenadier.

**Unrecorded mismatch 58e, blast toss and hat.** Bundle tosses at `falloff*w >= 0.35` with tossUp 480 and
tossSpeed 190 and rolls hatChance 0.6 (`c3:11147-11163`); ours always calls `explosion::knockback`
(`explosion.rs:145`) because `Blast` has no toss fields (`explosion.rs:35-44`). Normal path: grenade
expiry at `projectile_expire.rs:55-56,78-91`. Size: medium, close victims are launched and take fall
damage in the game but only slide here; there is no hat state in this port.

**Stale citations.** `PARITY.md:81` cites `sim/specials_apply.rs:133-163`, but that file ends at line 91.
The drop now lives in `sim/specials_blast.rs:17-50` and its numbers in `sim/specials.rs:69-82`. Bundle
`c3:5092-5100` stops before the damage jitter (`:5107`), the apex (`:5115`) and the dodge call
(`:5118-5124`), and omits the `Ee` descriptor (`:4881-4892`) and the blast applier (`:11103-11163`).

**Proposed row text:**

```
| 58 | Grenadier death-drop | differs | `sim/specials_blast.rs:17-50`, `sim/specials.rs:69-82`, `sim/explosion.rs:35-44,119-146` | `c3:4881-4892`, `:5092-5124`, `:6606-6639`, `:11103-11163`, `:11206-11227` | 25% chance, yaw, speed and 0.9 s jittered fuse match, as do radius 50, damage 125 floor 0.2, push 220, stun 0.5 and noise 380. Divergences: bundle also requires ammo>0 and attack<=0.5, damages 125+-12, warns nearby units with `B.A` before the burst, fires `onDeath` on infection deaths and tosses victims at falloff*shield>=0.35 with tossUp 480, tossSpeed 190 and hatChance 0.6. Ours has none of those; its blast always knocks back. No hat state exists in this port. |
```

**Failing assertions.**

```
#[test]
fn grenadier_death_gate_and_jitter_match_the_bundle() {
    // Use a seed known to drop with a healthy Grenadier.
    let mut w = World::new(400.0, 400.0, seed);
    w.units.push(mk_unit(0, 0, index_of("Grenadier"), Vec2 { x: 200.0, y: 200.0 }));
    w.units[0].ammo = 0.0;
    grenadier_death_drop(&mut w, 0);
    assert!(w.projectiles.is_empty(), "empty magazine still dropped a grenade");
    w.units[0].ammo = 10.0;
    w.units[0].stance.attack = 1.0;
    grenadier_death_drop(&mut w, 0);
    assert!(w.projectiles.is_empty(), "a live attack pose still dropped a grenade");
    // Across seeds that drop, the damage must spread over 113..137.
    let mut damages = Vec::new();
    for seed in 0..100 { /* replay the drop and collect p.damage where a drop occurs */ }
    assert!(damages.iter().any(|d| (*d - 125.0).abs() > 1e-3), "no +-12 jitter");
}

#[test]
fn a_grenade_blast_tosses_a_close_victim() {
    // Spawn a grenade projectile at rest over a living Soldier 10 px away, step past the fuse.
    assert!(w.units[1].vz > 0.0 || w.units[1].z > 0.0, "blast never tossed the victim");
}
```

## Row 59 - Zombie bite infects and raises

**Bundle.** The bite path is `c3:15316-15320`: `c = T(t,e,16,i)` deals 16 damage and returns the shield
and water multiplier; the knockback uses `45*c`; the infection call is `r.n(t,e,i,0.8*c,0)`, so the
chance is scaled by the same multiplier. `L` is `c3:11041-11056`: it returns when
`!infectable`, when `infectType` is undefined, when the target is already infected, when the attacker is
a skeleton (`skeleton[n] === 1`, `:11047`) or when `rng >= o`. On success it sets `infection` to infinity
for `turnsWhenKilled`, stores `infectType = f.b[type[target]]`, `infectGroup`, `infectTeam` and
increments `stats.infections` (`:11049-11055`). Non-infectable examples are Dragon (`c3:1468`),
Piranha (`c3:5212`), Snake (`c3:20805`), Necromancer (`c3:18345`), Zombie (`c3:15247`) and risen units
(`c3:5153`). Grenadier is infectable (`c3:4926`).

The timer and conversion are `c3:6606-6639`: a finite infection drains by the fixed step only while the
body is alive (`:6606-6609`), and a body with infection still positive raises on death (`:6637-6639`).
The raise `Ot` (`c3:4071-4089`) uses `infectType`, `infectGroup` and `infectTeam` and copies `subState`
when the base and risen brains match.

**Ours.** `sim/attack.rs:47-53` applies `damage::apply` and then calls `specials_apply::infect`; the
returned damage multiplier is discarded. `sim/specials_apply.rs:26-35` gates only on `alive` and
`infection > 0`, rolls a flat 0.8, and stores infinity and `infect_team`. There is no `infectable`,
skeleton or multiplier gate and no `stats.infections` increment, though that counter exists
(`sim/stats_counters.rs:13`). `sim/specials_apply.rs:39-52` raises every infected corpse as
`mk_unit(0, team, Zombie, pos)` with cohort 0. `sim/battle.rs:160-162,172-174` handles the timer and the
corpse pass. The stats data notes `infectable:false` only inside free-text `special` strings
(`assets/data/unit-stats.json:16,22,23`), never as a parsed field.

**Match.** Infinity for `turnsWhenKilled`, finite-timer drain while alive, raising an infected corpse on
the infecting team, and `stats.turned` all agree (`c3:11049-11055`, `:6606-6609`; ours
`specials_apply.rs:33,47-51`, `battle.rs:160-162`). The per-kind risen type and cohort are already
recorded as an accepted divergence in row 22: one Zombie def and two faction teams cannot express them.

**Unrecorded mismatch 59a, chance scale.** Bundle `0.8*c` with `c` the bite's shield and water multiplier
(`c3:15318-15320`); ours a flat `ZOMBIE_INFECT = 0.8` (`specials.rs:35`, `specials_apply.rs:30`).
Normal path: `attack.rs:49-51`. A shielded target is less likely to turn in the game and equally likely
here. Size: medium.

**Unrecorded mismatch 59b, infectable gate.** Bundle rejects Dragon, Piranha, Snake, Necromancer, Zombie
and risen bodies (`c3:11044`, with the def flags above); ours infects any living target with no infection
(`specials_apply.rs:27-35`). Normal path: `attack.rs:47-53`. Size: large for those brushes, a bitten
Dragon rises here and stays down in the game.

**Unrecorded mismatch 59c, skeleton attacker.** Bundle skips infection when the attacker carries the
skeleton bit (`c3:11047`); ours has no such gate, and a raised Zombie uses the same infect special
(`specials.rs:84-91`). Size: small to medium.

**Unrecorded mismatch 59d, stat counter.** Bundle increments `stats.infections` (`c3:11055`); ours only
increments `stats.turned` on the raise (`specials_apply.rs:48`). Normal path: `attack.rs:47-53`. Size:
small, the result statistics undercount bites.

**Stale citations.** `PARITY.md:82` cites `sim/specials_apply.rs:31-70`, which starts inside the raise,
covers the Boar heal and misses the infect function at `:26-35`. Bundle `c3:15320` and `:11049` omit the
`0.8*c` call setup (`:15318`), the full `L` gates (`:11041-11056`), the lifecycle (`:6606-6639`) and the
raise (`:4071-4089`).

**Proposed row text:**

```
| 59 | Zombie bite infects and raises | differs | `sim/attack.rs:47-53`, `sim/specials_apply.rs:26-52`, `sim/battle.rs:160-174`, `sim/stats_counters.rs:13` | `c3:11041-11056`, `:15316-15320`, `:4071-4089`, `:6606-6639` | Infinity for `turnsWhenKilled`, timer drain, team on raise and `stats.turned` match; per-kind risen type is the accepted row-22 divergence. Divergences: the bundle scales the 0.8 chance by the bite's shield multiplier, refuses non-infectable targets and skeleton attackers, and increments `stats.infections`; ours uses a flat 0.8 on every live target and never increments that counter. |
```

**Failing assertions.**

```
#[test]
fn zombie_bite_respects_infectable_and_skeleton_gates() {
    for brush in ["Dragon", "Piranha", "Snake"] {
        // bite many seeds with that target alive
        assert!(target.infection <= 0.0, "{brush} was infectable");
    }
    // a risen zombie as attacker must not infect either
}

#[test]
fn zombie_bite_counts_infections() {
    let before = w.stats.infections;
    // roll until one bite lands
    assert_eq!(w.stats.infections, before + 1, "bite did not count");
}

#[test]
fn a_shielded_target_is_harder_to_infect() {
    // Same seed set, Roman facing the Zombie versus Roman turned away.
    assert!(shielded_infections < unshielded_infections);
}
```

## Row 60 - Slime split, 3 generations

**Bundle.** `onDamaged` at `c3:18982-19030` skips only `hp <= 0`, `subState >= 3`, `time < wander[i]`
and `look.undead` (`:18984-18987`). There is no half-HP gate. The split at `:18990-19022` uses
`e = radius*SQRT1_2`, spawns the child at `x + n*e, y + o*e` where `n = -sin(heading)` and
`o = cos(heading)`, sets `hp = hp/2`, `mass = mass/2`, `h = subState+1`, `maxHp = R.maxHp * 0.5^h`
from the definition's base `maxHp`, `subState = h`, `wander = time + 0.25`, `vx/vy = n*f*T, o*f*T`
with `f = -1` for the parent and `+1` for the child, `timer = time + 0.25 + 0.2*rng`, `flash = 1`, and
copies `target` and `targetGen`. The sound is at the parent's position with size
`(e*SQRT2)/R.radius` (`:19023-19029`). `wander` is seeded from the spawn heading at `c3:6930`.

**Ours.** `sim/specials_split.rs:13-53` gates on `!alive`, `ratio >= 0.5`, `split >= 3` and the name
`Slime` (`:18-22`). It computes `generation = split+1`, `hp*0.5`,
`max_hp * 0.5f32.det_powi(generation)` from the unit's current `max_hp`, `radius*FRAC_1_SQRT_2`
and `strength*0.5` (`:25-29`), then spawns a child at the same position with no velocity, no wander or
timer gate, no flash and no target copy (`:31-50`). The sound at the parent with the pre-split radius
ratio matches (`:36`, `:51-52`). `strength` is the mass analogue (`sim/defs_table.rs:115`, `unit.rs:32`).
`sim/battle.rs:163-165` calls the split once per living unit every tick.

**Match.** Halving HP, radius and mass, the three-generation cap and the sound size agree.

**Unrecorded mismatch 60a, trigger.** Bundle splits on any nonlethal hit once `time >= wander`
(`c3:18982-18990`); ours requires `hp/max_hp < 0.5` (`specials_split.rs:19`). Normal path: a Slime at
90 percent HP takes a light hit. Size: large, the game splits a nearly healthy Slime and ours does not.

**Unrecorded mismatch 60b, cooldown.** Bundle sets `wander = time + 0.25` and `timer = time + 0.25 +
0.2*rng` on both bodies (`c3:19014,19019`); ours sets neither, so the next tick can split the parent
again. Three generations take 0.75 s in the game and can complete in three ticks here. Size: large.

**Unrecorded mismatch 60c, max HP formula.** Bundle `maxHp = R.maxHp * 0.5^h` from the definition, so
generations 1, 2 and 3 are 1/2, 1/4 and 1/8 of base (`c3:19012`). Ours multiplies the already-halved
`max_hp` by `0.5^generation` (`specials_split.rs:27`), compounding to 1/2, 1/8 and 1/64. Normal path:
`specials_split.rs:27,46`. Size: medium, a third-generation Slime has one eighth of its intended HP.

**Unrecorded mismatch 60d, spawn offset and impulse.** Bundle offsets the child by one halved radius
along the perpendicular to the heading and pushes parent and child apart with `n*f*T, o*f*T`
(`c3:18990-18999,19015-19016`); ours copies the position and leaves velocity alone
(`specials_split.rs:31,38-43`). Size: medium, the game separates the two bodies immediately.

**Stale citations.** `PARITY.md:83` cites `sim/specials_apply.rs` with the function name, but the
function now lives in `sim/specials_split.rs:13-53` and is only re-exported at
`specials_apply.rs:16`. Bundle `c3:18998-19030` starts after the guard and after the child-spawn lines;
the guard is at `:18982-18990` and the spawn at `:18993-19000`.

**Proposed row text:**

```
| 60 | Slime split, 3 generations | differs | `sim/specials_split.rs:13-53`, `sim/battle.rs:163-165` | `c3:18982-19030`, `:6930` | HP, radius, mass (our `strength`) and the three-generation cap match, as does the sound size. Divergences: the bundle splits on any nonlethal hit after `time >= wander`, imposes a 0.25 s cooldown, computes max HP from the definition as `base*0.5^h`, offsets the child by a halved radius perpendicular to the heading and gives parent and child opposite impulses. Ours requires HP below half, can split every tick and compounds max HP to one sixty-fourth by generation three, with no offset or impulse. |
```

**Failing assertions.**

```
#[test]
fn slime_splits_on_a_light_hit_after_wander() {
    let mut w = World::new(400.0, 400.0, 1);
    w.units.push(mk_unit(0, 0, index_of("Slime"), Vec2 { x: 100.0, y: 100.0 }));
    w.time = 10.0;
    w.units[0].hp = w.units[0].max_hp * 0.9;
    split_slime(&mut w, 0);
    assert_eq!(w.units.len(), 2, "a 90 percent HP slime did not split");
}

#[test]
fn slime_split_has_a_quarter_second_cooldown() {
    // First split with HP below half, then immediately call again on the parent.
    let n = w.units.len();
    split_slime(&mut w, 0);
    assert_eq!(w.units.len(), n, "second split before 0.25 s");
}

#[test]
fn slime_third_generation_max_hp_is_one_eighth_of_base() {
    let base = u.max_hp;
    u.split = 2;
    u.max_hp = base * 0.25; // the bundle's second-generation value
    u.hp = u.max_hp * 0.4;
    split_slime(&mut w, 0);
    assert!((w.units[1].max_hp - base * 0.125).abs() < 1e-3);
}

#[test]
fn slime_children_start_apart() {
    u.facing = 0.0; // perpendicular is +y
    split_slime(&mut w, 0);
    assert!(w.units[1].pos.y > w.units[0].pos.y, "children overlap at spawn");
}
```

## Row 61 - Boar/Cavalry toss, slow, heal

**Bundle.** The trample `v` is `c3:307-364`: reach `radius + 1.5 + query pad 46`, front half-plane
filter `A*w + _*x >= 0` (`:319-330`), `j = min(1, speed/fullSpeed)` (`:331`), damage `p.damage*j` and
shield multiplier `T` (`:332`), toss only when `T >= 0.6` at `tossSpeed*j*T`, `tossUp*j*T` (`:338-339`),
otherwise `knockback*j*T` and `stun*T` (`:340`), brace recoil `T < 1 && brace > 0` with `brace*j`
(`:341-350`), `slowdown` on velocity and local speed, `cooldown = 0.35`, `lastVictim` and `minSpeed`
break (`:351-361`). Both profiles agree with ours: Boar `fullSpeed 255, minSpeed 112.5, knockback 150,
stun 0.55, tossChance 0.25, tossUp 450, tossSpeed 170, slowdown 0.6` (`c3:22449-22462`) and Cavalry
`290, 130, 180, 0.6, 0.3, 470, 190, 0.72` (`c3:15575-15586`). The undead infect branch at `:334` is
keyed on `look.undead`; neither of our two mount defs is undead, and this port has no ZombieBoar def.

The heal is `c3:850,893-906`, inside a pass gated by `wetAt && !frozenAt` (`:850`). It requires `E <
0.75` (`y.a`, `c3:11955`), `state === Idle`, `hp < maxHp*0.85` (`d.b = 0.85`, `c3:22729`) and a Boar or
ZombieBoar (`:893-896`). It adds `I * r.a = 6 * 1/60 = 0.1` HP per tick (`c3:813`, `:10858`) and puffs
Dust size 0.6 every 30 ticks at `x + 4*rng.signed()` with a random angle (`:897-906`).

**Ours.** `sim/trample.rs:83-171` implements the same sweep: `minSpeed` gate (`:97-102`), grid pad 46
and reach pad 1.5 (`:106,117`), front half-plane (`:120-122`), `scale = min(1, speed/fullSpeed)` (`:123`),
toss at `m >= 0.6` with `toss_chance` (`:138-146`), knockback otherwise (`:148`), brace recoil on
`m < 1 && brace > 0` (`:151-157`), slowdown and `minSpeed` break (`:159-165`), `cooldown = 0.35`
(`:168`). `sim/specials.rs:36-66` holds the profile and heal constants. `sim/specials_apply.rs:57-87`
gates the heal on Idle, the Boar name, HP below 85 percent and depth in `[0.05, 0.75)` (`:62-74`), then
adds `BOAR_HEAL_RATE*dt` (`:75`) and puffs Dust size 0.6 every 30 ticks with the same offsets and random
angle (`:76-86`). `WET_LEVEL 0.05` and `DEEP_LEVEL 0.75` are `sim/terrain_mask.rs:30,34`, and
`depth_at` returns zero under live ice (`sim/world_lattices.rs:59-65`), which is how the frozen gate is
met without a separate `frozen_at` call.

**Verdict.** Match on every item in the row: full per-victim sweep with the front-half-plane filter,
`brace*j` recoil on `T < 1`, heal in `[0.05, 0.75)` with frozen ponds excluded, 30-tick size 0.6 Dust
puff, 6 HP per second and all ten profile constants. The bundle's `lastVictim` skip
(`c3:326`) and `attack = 1` (`:356`) are inert or already present: `sim/attack.rs:12` refuses a new
attack while the 0.35 s cooldown runs, and `sim/trample.rs:158` sets the attack pose. "Full radial sweep"
in the current delta is imprecise, because both sides exclude the rear half-plane; use "front-half-plane
radial sweep".

**Stale or incomplete citations.** Ours `sim/trample.rs:100-169` is inside the correct function but omits
the profile at `:53-80` and the constants at `sim/specials.rs:36-66`. `sim/specials_apply.rs:52-85`
starts at the tail of the raise and misses the heal's opening gates at `:57-64`; add
`sim/terrain_mask.rs:30,34` and `sim/world_lattices.rs:59-65` for the depth gate. Bundle
`c3:307-364`, `:893-906` and `:341-350` are correct; add `:850`, `:22449-22462`, `:15575-15586`,
`:813`, `:10858`, `:11955` and `:22729` for the gates and constants.

**Proposed row text:**

```
| 61 | Boar/Cavalry toss, slow, heal | match | `sim/trample.rs:53-171`, `sim/specials.rs:36-66`, `sim/specials_apply.rs:57-87`, `sim/terrain_mask.rs:30,34`, `sim/world_lattices.rs:59-65` | `c3:307-364`, `:341-350`, `:850`, `:893-906`, `:22449-22462`, `:15575-15586`, `:813`, `:10858`, `:11955`, `:22729` | Front-half-plane radial sweep with 1.5 px reach pad and 46 px grid pad, `min(1,speed/fullSpeed)` damage, toss at hit strength 0.6, `brace*j` recoil on `T<1`, slowdown and 0.35 s cooldown all match, as do both profiles. Heal is Idle only, in `[0.05,0.75)` depth, below 85% HP, 6 hp/s, frozen ponds excluded through zero `depth_at`, with a 30-tick size 0.6 Dust puff. The unused undead infect branch and the `lastVictim` skip are inert here. |
```

**Failing assertion.** None. Every read item matches; keep the existing production tests in
`sim/battle_tests_boar.rs:48-82` and `sim/battle_tests_trample.rs` as the regression pins.

## Row 62 - Win conditions and grace

**Bundle.** `watchRound` is entirely inside `if (t.teams && !t.holding)` (`c3:10443-10446`). Inside it,
both sides must have fielded a unit (`:10449-10450`), a side at zero must stay there from `overSince`
for 1.2 s (`:10451-10454`), both at zero is `draw` (`:10454`), and `else this.overSince = -1`
(`:10455`). The `else` of the outer gate also clears `overSince` (`:10456`). A result event fires only
when the string changes (`:10457-10461`).

**Ours.** `sim/battle_watch.rs:32-62` has the same fielded pair, grace and draw. It is gated by
`Mode::Team && started` at `:36-38`, and the call site repeats the team gate at
`sim/battle.rs:143-147`. `WIN_GRACE = 1.2` is `sim/result.rs:6-8`. The mode gate is the 2026-12-16 change
recorded in row 30: a normal round never resolves a winner and never produces a result card. This is a
correct port of `teams && !holding`, because `started` is set by Start, which clears the hold
(`app.rs:65-75`), and `start_battle` sets `started = !teams` (`app.rs:109-116`). The only structural
difference is that ours returns early without clearing `over_since` in a normal or held round, while the
bundle clears it; it is inert here because `over_since` starts `None`
(`sim/battle_setup.rs:81`) and a mode switch rebuilds the battle through `start_battle`.

**Verdict.** Match. The row's "1.2 s grace, draw" is still true, but the current text omits the now
load-bearing winner gate. After the mode gate, that omission reads as if a normal round can end with a
result.

**Stale or incomplete citations.** `PARITY.md:85` cites `sim/battle_watch.rs:27-64`, which covers the doc
comment and the clamp function but omits `sim/result.rs:8` and the call-site gate at
`sim/battle.rs:143-147`. Bundle `c3:10446-10457` is correct; add the enclosing `watchRound` at
`c3:10443-10462`.

**Proposed row text:**

```
| 62 | Win conditions and grace | match | `sim/battle_watch.rs:32-62`, `sim/result.rs:6-8`, `sim/battle.rs:143-147` | `c3:10443-10462` | Winner resolution only when `teams && !holding`, here `Mode::Team && started`; a normal round never gets a result. Both sides must field, a side at zero must stay there 1.2 s, and both at zero is a draw. The bundle's `overSince` clear on a non-team or held tick is inert here because those rounds start with `over_since = None` and a mode switch rebuilds the battle. |
```

**Failing assertion.** None. The normal-mode and team-mode branches are already pinned in
`sim/battle_tests_bands.rs:108-143` and by row 30's tests.

## Row 63 - Outcome bands

**Bundle.** `jt()` is `c3:9938-9947`: null result gives `Ongoing`, `draw` gives `Mutual destruction`,
otherwise `r = (total[side] - lost[side])/total[side]` and `r >= 0.5` is Decisive, `r < 0.15` is
Pyrrhic, else Victory. `total` and `lost` are the per-team counts built at `c3:9888-9909` and returned
at `:9920,9924-9925`; `total` counts every unit ever spawned on the side, and `lost` counts every one
not currently alive and current. The page composes `summary.outcome + " in " + inWords(duration)`.

**Ours.** `sim/result.rs:16-35` holds the same 0.5 and 0.15 thresholds and labels.
`sim/battle_watch.rs:94-102` computes `survivor_ratio()` as `alive_of(side)/start_counts[side]`;
`sim/battle_watch.rs:104-117` maps done and winner to `Band`, with `None` becoming
`MutualDestruction`. `sim/world.rs:221-226` counts live units, and `sim/battle_setup.rs:70` snapshots
`start_counts` at battle creation. `src/ui/result_text.rs:40-47` composes the sub line. Tests at
`sim/battle_tests_bands_ratio.rs:18-37` pin the thresholds and labels.

**Match.** Thresholds, inclusivity at 0.5 and 0.15, the draw label, `Ongoing` for an unfinished round
and the `<band> in <time>` sub line all agree.

**Unrecorded mismatch 63a, ratio denominator.** Bundle `total` counts every unit the side ever fielded,
including split children, raised corpses and colony births (`c3:9888-9894`, used at `:9942`). Ours divides
by a snapshot taken at setup (`battle_setup.rs:70`, `battle_watch.rs:96`), while the numerator counts all
currently live units (`world.rs:221-226`). Normal path: a Slime split or a Necromancer raise adds a live
unit after setup; `survivor_ratio()` then reads a denominator that is too small and can exceed 1,
pushing the band to Decisive when the bundle would report a lower band. Size: small to medium, confined
to the result band caption and the strength statistic, but reachable from an ordinary drawing.

**Stale citations.** `PARITY.md:86` cites `sim/battle_watch.rs:70-79`, which is the tail of the held-clamp
function, not the band code. Use `sim/battle_watch.rs:94-117`, `sim/result.rs:16-35`,
`sim/battle_setup.rs:70`, `sim/world.rs:221-226` and `src/ui/result_text.rs:40-47`. Bundle `c3 jt()` is
not a line citation; use `c3:9938-9947` plus `:9888-9909,9920,9924-9925`.

**Proposed row text:**

```
| 63 | Outcome bands | differs | `sim/battle_watch.rs:94-117`, `sim/result.rs:16-35`, `sim/battle_setup.rs:70`, `sim/world.rs:221-226`, `src/ui/result_text.rs:40-47` | `c3:9888-9909`, `:9920`, `:9924-9925`, `:9938-9947` | Thresholds `r>=0.5` Decisive, `r<0.15` Pyrrhic, draw to Mutual destruction and the `<band> in <time>` sub line match. Divergence: the bundle's denominator counts every unit the side ever fielded, including late splits, raises and births; ours snapshots the starting count, so a side with mid-round births reads a ratio that is too high and can be banded Decisive where the game is not. |
```

**Failing assertion.**

```
#[test]
fn survivor_ratio_counts_late_births_in_the_denominator() {
    let d = army(defs::index_of("Soldier"));
    let mut b = battle::Battle::new_normal(&d, &d, 11);
    b.started = true;
    b.fielded = [true, true];
    // Simulate a mid-round birth on team 0 by adding one live late unit.
    let late = mk_unit(b.world.units.len() as u32, 0, defs::index_of("Slime"), Vec2 { x: 100.0, y: 100.0 });
    b.world.units.push(late);
    // Leave one survivor on team 0 and wipe team 1.
    b.done = true;
    b.winner = Some(0);
    let alive = b.world.alive_of(0) as f32;
    let born = b.world.units.iter().filter(|u| u.team == 0).count() as f32;
    assert!((b.survivor_ratio() - alive / born).abs() < 1e-6,
        "ratio used the setup snapshot instead of all fielded units");
}
```

## Cross-row note on the 2026-12-16 mode gate

Only row 62 is affected. The gate is live in `sim/battle_watch.rs:36-38` and `sim/battle.rs:143-147`, and
it matches `c3:10446`. Rows 58 through 61 and 63 have no branch that depends on `Mode` or `started`, so
their verdicts are unchanged. Row 30 already records the companion changes to `kills.enabled` and the
held clamp; this report does not repeat them.
