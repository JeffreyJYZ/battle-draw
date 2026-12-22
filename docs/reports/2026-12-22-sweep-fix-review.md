# Read-only review of the final sweep fixes

Date 2026-12-22. Tree `fix/final-sweep-nearest-enemy` at `01edc72`, containing
`702bc0b` (Cavalry), `eda6584` + `7afe176` (formation wheel), `e5fe95b`
(snapshot index) and `01edc72` (`nearest_enemy`). Strictly read-only: no code,
build, test, gate, GUI, commit or branch switch. Every bundle statement below
was read from `docs/research/assets/c3e6031.pretty.js` in this tree.

## Verdicts

| Commit | Area | Verdict |
| --- | --- | --- |
| `702bc0b` | Cavalry wet Engage | Directionally correct, but introduces a real defect: the new melee has no cooldown gate. |
| `eda6584` / `7afe176` | Formation wheel, contact, Det trig | Wheel math is faithful line by line. `marching` is computed and never consumed. Two recorded approximations are mischaracterized. |
| `e5fe95b` | Snapshot world index | Correct and complete. No defect found. |
| `01edc72` | `nearest_enemy` prop filter | Correct against the bundle, but changes only the no-grid path, which production never uses. |

## Ranked findings

### 1. HIGH: the wet Engage melee ignores the attack cooldown

`src/sim/cavalry.rs:130-141` (`engage`) calls `melee` every tick with no
`cooldown` check, and `melee` (`:145-165`) applies damage and sets
`cooldown = cd` without ever reading it back. The bundle gates the blow:
`u.cooldown[i] <= 0 && X(t, i, n, o / d, c / d)` (`c3e6031.pretty.js:15742`), and
`X` sets `u.cooldown[i] = 1 * t.rng.range(0.8, 1.25)` (`:15896`).

Both other attack paths gate it: `src/sim/attack.rs:12`
(`if w.units[i].cooldown > 0.0 ... return`) and `src/sim/cavalry.rs:120-123`
(`strike` checks before its melee fallback). The Engage route at
`src/sim/step.rs:264-272` replaces a cooldown-gated trample with an ungated
55-damage blow, so a wet Cavalry in contact lands about 60 hits per second
(Cavalry `damagePerHit` 55, `attackCooldownS` null so the intended cooldown is
1.0 s) instead of one per second. This is a new, user-visible balance defect,
not a recorded approximation.

Test gap: `wet_engage_lands_one_melee_blow_and_never_tramples`
(`src/sim/cavalry_strike_tests.rs:38-54`) runs one step against a 22 hp Rat,
which dies to the first blow, and never asserts the cooldown. A two-step test on
a high-hp target would catch it.

### 2. MEDIUM: `marching` is computed and never consumed

`src/sim/formation_wheel.rs:114` writes `Cohort::marching`, the charging branch
clears it (`src/sim/formation_sync.rs:72`), and no other code reads it: `rg`
finds only the writes, the struct field and tests. The bundle uses it in real
gameplay: the Roman brain's Advance/Idle choice and front facing
(`c3e6031.pretty.js:5683`), a heard-march skip (`:8421`), a Roman count
(`:8622`), the stamp timing (`:23838-23845`) and the walk stride phase
(`:23938`).

The wheel itself is correct, so this is an incomplete port rather than a wrong
one: the new field is dead state and the marching behaviours are still absent.
It is not a regression, but the commit message's "marching" reads as delivered.

### 3. LOW-MEDIUM: a live trample hold is not honoured by Engage movement

`engage` returns during a live hold (`src/sim/cavalry.rs:134-139`), which
matches the bundle's early return, but movement already ran first in
`move_by_state` at the Engage walk speed
(`src/sim/step_move.rs:121-135`). The bundle's hold branch sets the goal along
the heading at full speed `N` (`:15704-15711`) and returns before the wet
branch (`:15729`). The state flip is reachable: a Cavalry that armed a hold on
land (`sub_state = 1`) and then enters water gets `Engage` from
`next_state` (`src/sim/cavalry.rs:52-54`, wet check precedes the Charge check),
so for the rest of the hold it walks at 75 toward the target instead of running
at full speed along its heading. The hold test (`src/sim/cavalry_tests.rs`)
calls `strike` directly and does not cover this path.

### 4. LOW-MEDIUM: `ai::threat` still excludes props, unlike the bundle's `zt`

`src/sim/ai.rs:196` skips `u.is_prop()`. The bundle's strength/odds sum
`zt` walks the whole faction mask with no prop test
(`c3e6031.pretty.js:4356-4381`), which the nearest-enemy report itself cites as
evidence that hills are ordinary bodies. After `01edc72` a hill can be the
acquired target, but it still contributes nothing to `threat`, `threat_x/y` or
`odds`, so morale and the flee vector ignore it. Pre-existing, not a
regression, but it is the same prop question left half-applied.

### 5. LOW: `inContact` is not "slightly" earlier, it is roughly twice the range

`src/sim/formation_sync.rs:20` uses `charge::CHARGE_RANGE` (90,
`src/sim/charge.rs:16`) as `in_contact`. The bundle's `markEngaged` fires at
`d <= radius[i] + radius[n] + 14 + 10` (`c3e6031.pretty.js:5631-5633`), which is
about 41 px for two 8.63 radii. The 90 px ring is the Charge *emit* distance
(`:5620-5623`), a different test. The formation report calls it "slightly
earlier"; it is more than double, and it moves the wheel to the slow 0.4 rate
and suppresses `marching` across that whole band. It is a recorded
approximation, but the report's size description is wrong.

### 6. LOW: `reportContact`'s `contactSince` is not ported

`src/sim/formation_wheel.rs:51-65` documents itself as "Extracted
`reportContact` (`:2850-2862`)" but omits `:2851`
(`contactAge > 2 && (contactSince = n)`), which the bundle reads for reaction
timing (`:11858`, `:12926`). No `contact_since` exists in `src/`. This is a
partial port described as complete.

### 7. LOW: the nearest-enemy report's faction sentence is self-contradictory

`docs/reports/2026-12-22-final-sweep-nearest-enemy.md:13-16` first says the hill
is `faction: h.c.Ants` (`:15045`), then that "spawnUnit gives a body its team as
faction ... The hill is therefore an ordinary `Ants`-faction body carrying its
colony's team." Both cannot hold: `:6920` overrides the definition faction with
the team value whenever the predicate at module 524 (`:14220-14223`) is true,
and for the hill it is true (its faction is not Props/Strays). The conclusion,
that the hill is targetable because the mask excludes only Props/Strays
(`:10595-10599`), is correct either way; only the wording is wrong.

## Verified correct

- **`nearest_enemy` (`01edc72`).** `findNearest` (`c3e6031.pretty.js:3370-3419`)
  checks only `alive` and the id exclusion; `Ft` (`:4225-4316`) has no prop
  test; the enemy mask excludes only Props and Strays (`:10595-10599`); the
  hill's faction is not Props (`:15042-15046`, overridden at `:6920`). Removing
  the no-grid filter aligns the two paths with the bundle. The three new tests
  run the production function on one world through both paths and are not
  tautological.
  Impact note, not a defect: every battle world rebuilds its grid before
  perception (`src/sim/battle.rs:53`), so production always took the grid path;
  this change affects tests and the bench only. Exact-distance ties are still
  resolved by iteration order, which the two paths can order differently, and
  no test covers a tie.
- **Snapshot world index (`e5fe95b`).** `unit_world` is cleared and pushed for
  every published row, in lockstep with `units`, while props are skipped
  (`src/sim/snapshot_rebuild.rs:12-71`). Every production snapshot comes from
  `rebuild` (`src/battle/view.rs:24-25`, `:104-105`). The per-unit effect arrays
  are written by world index (`src/battle/effects/spawn.rs:172-178`,
  `src/battle/effects/squash.rs:52-60`), and the only reads of `flash`/`squash`
  outside tests are the two at `src/battle/field.rs:143-159`, now resolved
  through `world_index`. `motion` stays row-keyed, correctly. The new tests
  drive `rebuild` and `field::shape`, and the fail-on-old pairing (row 1 hit vs
  hill slot 0 hit) is a real discriminator.
- **Formation wheel math (`eda6584`).** I compared `formation_wheel.rs` with
  `c3e6031.pretty.js:5916-5953`, `:2850-2862` and `:10776-10795` line by line:
  object choice, smoothing factor, pressure magnitude and NaN branch,
  hysteresis thresholds, wheel rates, turn clamp and `marching` formula all
  match. `wrap_angle` reproduces the bundle's nested branch plus the
  `(a + PI) % TAU` fallback exactly.
- **NaN rewrite (`7afe176`).** `matches!(partial_cmp(..), None | Some(Less))` is
  exactly `!(mag >= threshold)`, including either operand NaN; the truth table
  in the addendum is correct.
- **Contact aging.** The port ages `contact_age` only when no point was
  accepted (`src/sim/formation_sync.rs:59-65`). The bundle's `groups.update`
  (`:2917`) runs at the start of `step()` (`:6841`), before the perception pass
  that resets the age (`:6085-6088`), so the end-of-tick value is 0 after a
  report. The port matches, and the `< 0.5` assertion at `dt = 1.0` in
  `formation_contact_bundle_tests.rs` is therefore faithful, not a weakened
  test.

## Other checks

- Line caps: every file touched by the four commits is at or under 200 except
  the already-over `world.rs` (278, was 256) and the pre-existing over-cap
  `step.rs`/`step_move.rs`. `formation.rs` is exactly 200 and
  `battle/field.rs` 199, both at the boundary but not over.
- Determinism: the wheel and Det trig only affect drilled cohorts, and Roman is
  the only drilled brush (`assets/data/unit-stats.json`), so a golden with no
  Roman is unaffected. The formation Det conversion also runs in
  `layout_cohort` for every cohort, so a non-Roman cohort in the golden could in
  principle move a last bit; the reports record `determinism` passing and the
  digest unchanged, which I could not re-measure read-only.
- Warnings: clippy could not be run here. The `7afe176` rewrite introduces no
  new lint shape I can see, and the addendum records a clean
  `cargo clippy --all-targets`.
- `crops/` (untracked) and the modified `docs/reports/2026-12-14-hud-pass.md`
  are unrelated to these commits and were not read as evidence.

## Limits

No build, test or gate was run, so every "passed" reference above is a report's
recorded run, not a re-measurement. Behavioural conclusions come from source
and bundle reading, which is enough to prove the missing cooldown gate and the
unconsumed `marching` field, both of which are visible in the code itself.
