# 2026-12-17 — fifth residual slice feasibility (read-only)

Implementation of `docs/briefs/2026-12-17-next-slice-feasibility-5.md`. One tree, no worktree.
HEAD `ad1572ced37361208150225020ca55faf1425108` on `post-153`; `origin/main` is the same commit.
Bundle citations are lines in `docs/research/assets/c3e6031.pretty.js` (`c3`). No source, test,
PARITY, asset, brief or existing report was edited; no build, gate, capture, commit or push was run.

## 0. Factual checks and corrections

1. Brief lines 3 and 7 check out. `git log -12` gives #148 touch fuse, #149 shot-puncture fuse,
   #150 chain-arm jitter, #151 per-def `iceGrip`, #152 flame damage halving, #153 flame push gate.
   Brief line 26 checks out: `PARITY.md:11-18,194` gives 81 match / 36 differs / 1 missing / 6
   invented, buckets 23 accepted divergence / 10 accepted by rule / 4 deliberate additions, **Open:
   none**. 36 + 1 = 37 = 23 + 10 + 4. No status or count may move.
2. **Brief line 11 misattributes the liveness guard.** `u.hp[n] > 0` at `c3:3647` is recorded in
   the landed PR #153 report (`docs/reports/2026-12-17-flame-alight-push-gate.md:26-33`), not in
   feasibility-4. The underlying guard is real and still unimplemented; the source label is wrong.
3. **Material error in feasibility-4 (`:85-87`) and the PR #153 report (`:27-33,138`): `B.j` is
   not a stun or fling helper.** Module 399 exports `j` as function `N` (`c3:10892-10894`),
   defined at `c3:11057-11060`: `r = f.c[type].flammability; r > 0 && rng.next() < o*r &&
   I(t,e,n)`. `n` is burn seconds, `o` the chance multiplier. `I` at `c3:11062-11083` sets
   `kindled`, applies the wet/prop/`burnsOnce` gates and raises `burn` to `n * rng.range(0.5,1)`.
   So `c3:3645` is the **alight kindle arm**: chance `2.5*flammability`, base `1.6*W.a` seconds;
   `c3:3656` is the non-alight arm: chance `1*flammability`, base `W.a`. `W.a = 4` (module 509
   `f = 4`, `c3:13674`), so the two bases are 6.4 s and 4 s. The local `j` at `c3:102` really is a
   peel fling, but that is a different binding. The PR #153 reasoning "leave the stun term 0.0 and
   defer `B.j` as a stun" rested on a misread; stun 0.0 remains correct for `B.p`, but `B.j` has no
   stun term to map.
4. **Second error in the PR #153 report (`:21-25`): the push vector is not fully faithful.** The
   bundle discards `B.h`'s return at `c3:3644` (comma expression) and pushes `0.35*p.damage[e]` at
   `c3:3653` with no shield multiplier. The port at `src/sim/projectile_flame.rs:69` pushes
   `ALIGHT_PUSH * p.damage * blocked`, where `blocked = 1 - shield_block`
   (`src/sim/damage.rs:100-106,195`). A shield-facing flammable body is pushed less than the bundle
   pushes it. The report's "only the gate was wrong" is therefore too strong.
5. The kindle comment at `src/sim/projectile_flame.rs:53` (`// c3:3656, chance 1`) is not merely a
   stale citation, as PR #153 `:37-39` recorded: it names the non-alight branch, while every port
   flame is alight (`c3:1986`). The port runs the wrong branch's probability and duration.
   `source/sim/fire.rs:47,104-138` already transcribes `I` correctly; only the caller's arguments
   are wrong. Feasibility-4 `:84` line drift is already recorded in PR #153 `:35-36`; not re-raised.

## 1. Assessment

The `c3:3644-3655` remainder after PR #153 is productive, not empty. Three small, code-reachable
mismatches remain in one file: the alight kindle arguments (`c3:3645`), the `u.hp[n] > 0` push
guard (`c3:3647`) and the extra `blocked` factor on push (`c3:3653`). All are reachable because
every port flame comes from the Flamethrower spawn (`src/sim/attack_fire.rs:113-136`), which the
bundle marks `alight = 1` (`c3:1986`); the non-alight branch at `c3:3656` is unreachable here.
Damage halving (`c3:3661`) and the push predicate are already landed (#152, #153) and are not next
slices. The full `Projectile.alight` field, arrow kindled arm (`c3:3863`) and draw-side flame trail
(`c3:28130`), row 28 phases 2/3, blind face, peels, flying hats, Barrel full trigger set, oil and
flock filters still lack a write path, a published channel or a permitted capture; they stay
infrastructure. One further bounded mismatch was found outside this file: `I` sets
`wander = heading` for a non-prop body on first ignition (`c3:11080`), while
`src/sim/fire.rs:131-137` only counts the ignition and emits sound. It is a real one-line gap in a
shared helper and must get its own lane after the flame work; it is not ranked below because it
touches every kindle caller, not just the flame path.

## 2. Ranked next three candidate slices

### 1. Use the alight kindle branch for flame hits (recommended)

- Bundle: `c3:3645` `B.j(t,n,1.6*W.a,2.5)` -> chance `2.5*flammability`, base `1.6*4 = 6.4` s;
  helper `B.j` = `N` at `c3:11057-11060`; base constant `W.a = 4` at `c3:13674`; draw `P = 0.5`
  at `c3:11061`, `c3:11081`. The wrong branch is `c3:3656`.
- Production: `src/sim/projectile_flame.rs:52-54`. Replace the chance and duration arguments with
  two named constants (for example `ALIGHT_KINDLE_CHANCE = 2.5` and
  `ALIGHT_KINDLE_SECONDS = 1.6 * fire::IGNITE_SECONDS`), keeping the existing `fire::kindle` call
  and its one RNG draw per flammable hit. No new state, no new draw count, no other file.
- Live change: a flammable body hit by a flame ignites with probability `2.5*flammability`
  (guaranteed for Ant 0.8, Rat 1, Ape 0.7, Zombie 0.6, Snake/Necromancer 0.5; 0.75 for
  Soldier/Giant 0.3) instead of `flammability`, and burns for a 6.4 s base instead of 4 s, still
  scaled by `rng.range(0.5,1)` or a def's `burnTime`.
- Tests: extend `src/sim/projectile_flame_alight_tests.rs` (hook at `projectile_flame.rs:97-99`).
  (a) Pin a seed whose first `Rng::next_f32()` (`src/sim/rng.rs:17-19`) is in `[0.8,1.0)`; drive
  production `step` on an Ant (`assets/data/unit-stats.json:12`, flammability 0.8) and assert old
  leaves `burning == 0` while the fix ignites. (b) Pin a seed whose kindle draw is near 1 and assert
  `burning > 4.0`, the old maximum. No hand-set `burning`, no production bypass.
- Fail-on-old: compiles against `ad1572c`; `step`, `Projectile`, `World::new`, `mk_unit`,
  `index_of`, `Rng` and `Unit::burning` all exist. Case (a) is red on old (draw >= 0.8 fails the
  old `< 0.8` gate) and case (b) is red (old timer <= 4.0). Save the test file plus the module hook,
  restore `projectile_flame.rs` from HEAD, record red, restore, record green, then run
  `scripts/gate.sh` unpiped.

### 2. Guard the alight push on the target surviving the hit

- Bundle: `c3:3647` `u.hp[n] > 0 && B.p(...,0.35*p.damage[e],0)` inside the alight arm.
- Production: `src/sim/projectile_flame.rs:61-71`; wrap the `explosion::knockback` call in
  `if w.units[j].hp > 0.0` after `damage::apply_cause` (`src/sim/damage.rs:178-182` zeroes hp and
  clears `alive` on a lethal hit).
- Live change: a body killed by a flame hit is no longer pushed; a surviving body keeps the
  current push and the `0.0` stun term.
- Tests: same test module; an Ant with hp below the flame's damage, assert `vel` unchanged after
  one hit, plus a surviving control that still moves. Fail-on-old compiles; red on old because
  knockback runs after death.
- One writer owns this file: queue behind rank 1, never dispatch concurrently.

### 3. Drop the extra `blocked` factor from the alight push

- Bundle: `c3:3644` discards `B.h`'s return; `c3:3653` pushes `0.35*p.damage[e]` unscaled.
- Production: `src/sim/projectile_flame.rs:69`; change `ALIGHT_PUSH * p.damage * blocked` to
  `ALIGHT_PUSH * p.damage`. Keep `blocked` for the ricochet/impact sound choice at `:73-79`.
- Live change: a shield-facing flammable body takes the bundle's full flame knockback instead of
  a reduced one. Unshielded bodies are unchanged because `blocked == 1`.
- Tests: same test module; a shield-facing flammable target (or a direct `blocked < 1` fixture)
  with velocity asserted against the unscaled value. Fail-on-old compiles; red on old.
- Same file as ranks 1 and 2; strictly sequential under one writer.

## 3. Recommendation

Dispatch rank 1 alone. One writer owns `src/sim/projectile_flame.rs` and the new cases in
`src/sim/projectile_flame_alight_tests.rs`; no second writer, no worktree, no new state or asset.
Line-cap estimate: about 4 changed production lines plus two named constants, and 30-45 added test
lines; both files stay well under the 200-line cap (`projectile_flame.rs` is 99 lines, the test
module 158). Proof before any completion claim: the pinned-seed red-then-green log with
unchanged HEAD production, an unpiped `scripts/gate.sh` log with its `test result:` lines, and a
note that the ignitions counter changes for most flammable targets. No GUI capture: ignition and
burn duration are sim-visible. PARITY rows 4 and 58 get wording only; counts stay 81/36/1/6 and
buckets 23/10/4 with Open none.

## 4. Blockers and facts for the coordinator

- Every residual row is an accepted bucket. Rank 1 narrows row 4's `alight` arm; it does not close
  a row or move a status.
- The rank-1 oracle is the verified invariant that every port flame is spawned alight
  (`c3:1986`, `src/sim/attack_fire.rs:113`). If a future wave adds a real `alight` field, replace
  the unconditional constants with that field's two branches; keep the constants named.
- RNG draw count must not change: one `next_f32()` for the chance and one `range(0.5,1)` inside
  `fire::kindle`. The bundle's `2.5*flammability` can exceed 1; `next_f32() < 2.5` is always true
  and that is faithful, not a clamp to invent.
- Do not use the old "stun/fling deferred" wording when recording rank 1. `B.j` is the kindle
  helper, now resolved; the only deferred arm in `c3:3644-3655` after rank 1-3 is none.
- The shared `fire::kindle` `wander = facing` arm (`c3:11080`, `src/sim/fire.rs:131-137`) is a
  separate lane with its own tests; it will change AI wander on ignition across all kindle callers.
- Row 28 phases 2/3, blind face, barrel burn/hp/landing/ram, peels, flying hats, meat ramp, flock
  filters, oil, `face`/`heading`, arrow alight and pose channels still lack a write path, a
  published channel or a permitted capture. Do not dispatch them under this brief.
- No gate, test suite, build or capture was run in this lane, per the brief. No completion claim
  about any implementation is made here.

Report path: `docs/reports/2026-12-17-next-slice-feasibility-5.md`.
Summary: the `c3:3644-3655` remainder is not empty. `B.j` was misread as a stun; it is the kindle
helper, and the port runs the non-alight branch's chance and duration for alight flames. The
smallest next slice is the alight kindle arguments in `src/sim/projectile_flame.rs:52-54`, with a
pinned-seed fail-on-old test that compiles against `ad1572c`. The push liveness guard and the
extra `blocked` factor are sequential follow-ons in the same file.
