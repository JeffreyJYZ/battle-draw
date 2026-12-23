# Brush brain audit: bundle vs production

Read-only audit, 2026-12-23. Bundle `docs/research/assets/c3e6031.pretty.js` (currently checked out), production `src/sim`. Every line range below was read directly by the audit lane. No source changed.

## Cross-cutting

- `src/sim/unit_kind.rs:7-25` names only Ant, SoldierAnt, AntHill, Boar, Cavalry, Grenadier, Giant, Zombie, Necromancer, Dragon. Every other brush is `UnitKind::Other` and runs the generic state machine (`src/sim/state.rs:91-136`).
- No generic leap, dash, spell-slot, volley or snake-body machinery exists. `leaping` appears only for Slime and Dragon (`src/sim/slime.rs`, `src/sim/dragon.rs:71-73`). `swallow` exists only for Giant (`src/sim/giant_hurl.rs`), `jaws` only for Dragon pose (`src/sim/dragon_pose.rs`).
- `src/sim/contact_reaction.rs` and `contact_false.rs` port the shared no-target branch `m` per brush, so idle wander often exists even when combat brain does not.

## Per brush

### Cheetah: missing (all behaviour)
- Bundle def `:23114-23357`; `init` `:23186-23192`, `brain` `:23193-23333`, `carry` `:23334-23348`, `holdsNerve` `:23349-23352`, `onDamaged` `:23353-23356`; helpers `O` `:23358-23367`, `_` `:23368-23410`, `T` `:23412-23437`, `R` `:23438-23440`, `L` `:23441-23448`.
- Charge entry with aim jitter (`aimY` 0.35), pounce leap at 45..95 px on light bodies, mid-leap corridor sweep, engage maul, stunned-target maul, flanking Alert, dynamic `holdsNerve` in sub-states 1/2/4, damage abort of maul.
- Production has data, morale, flock, visuals and audio only. No `src/sim/cheetah*`.
- Next unit: add `src/sim/cheetah.rs` for jump state + carry + damage/abort and dispatch from `step.rs`; include dynamic `holdsNerve` and `onDamaged`.

### Ninja: missing (most behaviour)
- Bundle def `:22791-23081`; `init` `:22835-22842`, `carry` `:22843-22909`, `brain` `:22910-23080`.
- Smoke hop under 40% HP (`:22843-22909`), dash leap with corridor sweep (`:22983-23018`), 3-shuriken fan at 115..190 px with 0.12 spread and zero penetration (`:23024-23058`), melee bite (`:23063-23079`), `aimX`/`aimY` timers, cooldown jitter.
- Production: morale block, contact idle, katana visuals only. No shuriken projectile, dash or smoke hop.
- Next unit: shuriken fan alone (projectile kind + 115..190 spawn branch); dash is a second lane.

### Archer: partial
- Bundle def `:22265-22417`; `init` `:22305-22307`, `brain` `:22308-22416`, aim helper `O` `:22418-22427`.
- Ported: arrow shot/lead/apex 0.35/alight/Bow sound/damage 45+6 jitter (`src/sim/attack_fire.rs:104-108`, `:141-145`, `src/sim/projectile_def.rs:63-64`).
- Missing: volley coordination (`groups.volleyAt`/`volleyReady`, `:22405-22415`), aim smoothing over 0.3 s (`:22344-22355`), draw timer and `BowDraw` (`:22357-22415`), Archer scatter `1 - morale + 1 + speed/walkSpeed` (`:22367-22374`), init cooldown (`:22305-22307`).
- `Cohort` has no volley fields.
- Next unit: add `volley_at`/`volley_ready` to `Cohort` and the `:22405-22415` branch, then draw timer.

### Mage: missing spell machine (ordinary plasma shot ported)
- Bundle def `:19142-19480`; `init` `:19184-19190`, `brain` `:19191-19479`, cast helper `W` `:19481-19488`, targets `K` `:19489-19492`, pond shock `J` `:19497+`.
- Four `spellReady` slots, 0.5 s wind-up per cast, plasma bolt with blast (`:19277-19310`), chain lightning up to 5 links (`:19312-19377`), curse to Frog (`:19378-19408`), Flee blink teleport (`:19201-19256`).
- Production: plasma projectile and min falloff, water shock size/sound. No spell slots, chain lightning, curse or blink.
- Next unit: one slot plus plasma cast through `W`, storing `spell_ready` on the unit; chain lightning later.

### Snake: partial (weave only)
- Bundle def `:20775-21037`; `init` `:20845-20851`, `onDeath` `:20856-20863`, `onDamaged` `:20864-20872`, `brain` `:20873-20981`, `carry` `:20982-21036`, `O` `:21038-21047`, `_` `:21048-21053`, `T` `:21057+`.
- Ported: weave `O` and rotation `_` (`src/sim/contact_wander.rs:124-147`, wired at `contact_reaction.rs:88-115`, `contact_false.rs:77-81`).
- Missing: body segments and layout (`snakes.of`, `layOut`, `track`), swallow carry with length/HP/mass gain (`:20982-21035`), link maul state, `onDamaged` target stamp (`:20864-20872`), `onDeath` release (`:20856-20863`), melee bite sub-state (`:20911-20960`).
- Next unit: constrict carry (link, 0.8 s pull-in, swallow gain), leaving segment FIFO later.

### Boar: partial
- Bundle def `:22467-22728`; `init` `:22538-22547`, `brain` `:22548-22716`, `onDamaged` `:22717-22727`, helpers `N` `:22733-22739`, `P` `:22740-22743`, `H` `:22745-22760`.
- Ported: noise snap to Alert and cohort alarm (`src/sim/state.rs:182-195`, `src/sim/step.rs:172-190`), trample toss/slow/stun (`src/sim/attack.rs:42-45`, `src/sim/trample.rs`), water heal (`specials_apply.rs:69+`), non-breaking morale.
- Missing: Idle water seek when hurt (`j = 0.85`, `:22565-22580`), `role` RNG and flanking Advance/Alert pivot (`:22538-22715`), Charge gore 30% toss 380/110 (`:22693-22701`), burn-to-Flee with trample (`:22553-22557`), `onDamaged` cohort alarm plus Charge from Idle/Alert (`:22717-22727`), `infectChance 0.5` in trample profile (`:22462`), `role`/`timer`/`subState` init (`:22543-22546`).
- Next unit: `onDamaged` charge plus water seek (`:22565-22580`, `:22717-22727`).

### Ape: missing brain (idle wander only)
- Bundle def `:17239-17657`; `init` `:17310-17312`, `onDamaged` `:17313-17315`, `onLanded` `:17316-17372`, `brain` `:17373-17656`, helpers `U` `:17658-17660`, `Q` `:17677-17691`, `$` `:17692-17712`, `et` `:17719+`.
- Ported: no-target wander (`contact_false.rs:72-76`), melee reach 7 (`defs_flags.rs:106`), morale, flock.
- Missing: rage timer, smash wind-up, ground-slam trample on landing (`:17316-17372`), hurl of light enemies (subState 3, `:17692-17712`), barrel preference (`:17621`), perch checks, Engage/Charge decision.
- Next unit: landing slam (`:17316-17372`), self-contained trample plus blast.

### Alligator: partial
- Bundle def `:2094-2218`; `init` `:2167-2169`, `onDamaged` `:2170-2184`, `brain` `:2185` (shared brain `A`), `carry` `:2186-2218`.
- Ported: water armour 0.5, swims, non-breaking morale, `onDamaged` Charge sound only (`src/sim/voices.rs:55-79`).
- Missing: `onDamaged` state writes (`M`/`E`, forced charge), jaws hold and maul carry (`:2186-2218`), init wander.
- Next unit: jaws carry, since shared brain already drives movement.

### Piranha: partial
- Bundle def `:5180-5435`; `init` `:5251-5254`, `brain` `:5255-5434`.
- Ported: splash bite, 0.5 chance and 0.6 size (`src/sim/attack.rs:118-139`), aquatic flags.
- Missing: water-only target search (`:5323`), stranded HP drain `maxHp/7 * dt` and hop to water (`:5263-5295`), schooling alignment/separation helpers, charge/flee arms.
- Next unit: stranded drain and hop (`:5263-5295`).

### Rat: partial
- Bundle def `:13827-14118`; `init` `:13900-13904`, `brain` `:13905-14118`.
- Ported: plague carrier, non-breaking morale, no-target wander (`contact_false.rs:67-71`).
- Missing: carrion search, eating and 1.5 HP heal (`:13918-13990`), group wander, idle pause (`:14079-14096`).
- Next unit: carrion find, eat, heal (`:13918-13990`).

### Zombie: ported for its own behaviour
- Bundle def `:15218-15405`, no brain override in range. Shared mindless brain.
- Ported: infect on bite, `turnsWhenKilled`, mindless water rule, idle wander.
- Gap: risen type always Zombie def, documented row 22 accepted divergence.

### Ant / SoldierAnt / AntHill: mostly ported
- Bundle defs `:14710-15100`; Ant hooks `init` `:14760`, `brain` `:14788+`, `onDamaged` `:14989-15005`. SoldierAnt starts `:15014`. AntHill `:15042-15100` (`init` `:15066-15071`, `brain` `:15072-15077`, `onDamaged` `:15078-15085`, `onDeath` `:15088-15099`).
- Ported: colony, forage, carry, pour, hatch, alarm, hill body/death (`src/sim/colony*.rs`, `hill.rs`, `hill_death.rs`).
- Missing: Digging branch (`module527.txt:303-330`), moves to hill, strikes it and feeds `col.dug`. `src/sim/hill.rs:114-116` states no digging ants, so `dug` has no source. `ANT_DIGGING` exists only as constant (`state.rs:57`, `colony_consts.rs:9`).
- Next unit: digging ant sub-state walking to hill, adding `2/60` to `col.dug`, gated by hill size.

### Soldier: ported
- Bundle def `:12351-12421`; shared ranged brain `c.f`; no brush-specific gap.

### Flamethrower: partial (small)
- Bundle def `:4768-4879`; `init` `:4808-4811`, `brain` `:4812-4879`.
- Ported: flame projectile, 0.22 scatter, 2.2 reload, ammo 90.
- Missing: wet gate `:4843-4844`, a wet Flamethrower does not fire. No wet check in `attack_fire.rs`.
- Next unit: one guard in `fire()` for Flamethrower plus wet.

### Sniper: ported
- Bundle def `:20467-20726`; perch/holds ground/contact branches ported.

### Roman: ported
- Bundle def `:5521-5728`; `roman_march.rs`, `roman_reaction.rs`, formation/wheel ported.

### Grenadier: ported
- Bundle def `:4900-5126`; `grenadier.rs`, death drop in `specials_blast.rs`, reload cancel in `attack.rs` ported.

### Cavalry: partial (brain ported, death hook missing)
- Bundle def `:15606-15821`; `init` `:15661`, `brain` `:15664-15770`, `onDeath` `:15772-15820`.
- Ported: `cavalry.rs`, trample, wet Engage, recoil.
- Missing: `onDeath` `:15772-15820`, 25% survive else spawn unmounted body at 75% HP and toss it. No rider/horse split or Knight brush, so nothing dismounts.
- Next unit: decision needed, add unmounted body or record accepted divergence.

### Giant: ported
- Bundle def `:21350-21855`; ported in `giant*.rs`.
- `holdsNerve` is not Giant's (see contradictions).

### Dragon: ported
- Bundle def `:1435-1548`; module helpers `:1555-2069`; `dragon*.rs` ported. PARITY row 88 records drawn-pose differences.

### Necromancer: ported
- Bundle def `:18317+`; hooks `init` `:18152`, `brain` `:18155`, `onDamaged` `:18220`, `onDeath` `:18224`, `onPunctured` `:18235`, `onLanded` `:18245`; `necromancer*.rs` ported.

### Slime: ported
- Bundle def `:18703-19032`; `slime.rs`, `specials_split.rs` ported; row 85 records squash difference.

## Props
- AntHill, Barrel, Mine ported. Tree terrain/canopy/fire ported; missing leaf-puff `onDamaged`/`onPunctured` (`:23525-23528`, helper `:23465-23486`); `projectile_arrow.rs:100-101` admits no punctured state.

## Contradictions with prior claims
1. `holdsNerve` belongs to Cheetah (`:23349-23352`, sub-states 1/2/4), not Giant. `morale_table.rs:29-31`, `:114-121` and `morale.rs:69` wrongly set it on Giant and omit Cheetah.
2. The "ant retreat on carry damage" is Cheetah `onDamaged`/`L` (`:23353-23356`, `:23441-23448`), not Ant. `damage.rs:188-194`, `state.rs:67-74`, `ant.rs:142-161` and `SIM.md:360-375` misattribute it. Ant's real `onDamaged` is colony alarm (`:14989-15005`), ported.
3. `SIM.md:111-112` says every other unit is non-breaking STEADY, contradicted by `morale_table.rs:125-149` breakable blocks (and `SIM.md:377-390` later).
4. `SIM.md:114-116` says no groups or fields exist, contradicted by `world.rs:67+` and live weights.
5. `SIM.md:147-150` says eaten corpse not implemented, contradicted by `corpse.rs` and `colony_carry.rs`.
6. `SIM.md:104` says flee below half HP regardless of morale, contradicted by `state.rs:15-23`, `:86-90`.
7. Stale ranges in the audit brief: Ninja `:22791-23081` (not `22940-23090`), Archer `:22265-22417` (not `22360-22500`), Boar `:22467-22728` (not `22580-22850`), Snake `:20775-21037` (not `21256-21330`). Cheetah/Mage ranges match; `:14079-14096` is Rat idle pause, not Mage.

## Suggested order
1. Cheetah pounce plus dynamic `holdsNerve` plus `onDamaged`.
2. Archer volley fields plus draw timer.
3. Ninja shuriken fan.
4. Mage one spell slot with plasma cast.
5. Snake constrict carry.
6. Boar `onDamaged` charge and water seek.
7. Ape landing slam.
8. Alligator jaws carry.
9. Rat carrion eat.
10. Piranha stranded flop.
11. Ant digging.
12. Flamethrower wet gate.
13. Cavalry dismount decision.
