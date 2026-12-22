# Cavalry behavior audit (read-only)

Base `273a562`, branch `fix/perfection-pass`. Scope: static source + bundle comparison. No code changed.

## Summary

Cavalry is not special-cased in the combat/AI path except trample; it reuses the generic state machine and vehicle motion. The likely "stands there" causes are (1) trample only fires when speed >= 130 px/s and only in `ENGAGE`, while the approach state that should build speed (`Charge`) is never entered by production's state machine, and (2) non-holds-ground units that land in `ALERT` brake for the whole 0.4 s hold and can re-enter `ALERT` every perception tick, plus cohort-intel/goal handling that can keep them stationary when no target is acquired. Ranked below.

## Bundle authority (c3e6031.pretty.js)

Cavalry def at lines 15606-15654: `locomotion Vehicle`, `walkSpeed 75`, `runSpeed 150`, `maxSpeed 300`, `turnRate 3`, `turnSpeedFalloff 70`, `sightRange 380`, `alertSightRange 420`, `reactionTime 0.25`, `huntRange unlimited`, `minDistance 0`, `drilled false`, `intelligence Animal`, `special charge/trample`, `init cooldown = 1*rng`. Brain at 15624-15720: burn -> flee; startle (`y.a`) -> flee; near fire (`W`) -> flee or smoke; `role D` random -> smoke; if fleeing -> walk runSpeed; subState 1/2 handling; if `n < 0` -> idle-wander (`h.a`) else Idle; water wet + d <= 380 -> Engage; if `(!m && d > 240) || d > 380` -> Advance; else Charge with lead goal and subState 1, timer +0.8*rng.

## Production mapping

- `src/sim/defs_table.rs` / `assets/data/unit-stats.json`: Cavalry row matches speed/turn/sight values. `melee_reach_extra_for` defaults Cavalry to 6.0 (`src/sim/defs_flags.rs`).
- `src/sim/unit_kind.rs:42`: `Cavalry`.
- `src/sim/motion.rs:65`: `vehicle: matches!(... "Cavalry")`.
- `src/sim/specials.rs:133`: `Cavalry => Special::Toss(1)`.
- `src/sim/trample.rs:run`: speed < 130 returns 0; attack only in `ENGAGE` (`src/sim/step.rs:251`).
- `src/sim/step.rs:19` `engage_range`: Cavalry = 13.5 + 13.5 + 6 = 33.
- `src/sim/step.rs:53-253`: state machine; no Cavalry-specific branch; `holds_ground` false (`src/sim/step_move.rs:364`).
- `src/sim/state.rs:90-144`: `IDLE -> ALERT` when dist <= alert_range (420) but > engage (33); `ALERT -> ADVANCE` after 0.4 s.
- `src/sim/step_move.rs:14-138`: `ALERT` for non-holds-ground falls to `_ => brake` (line ~133), so an Alert Cavalry brakes.
- `src/sim/step.rs:74-109`: target acquisition every 4-8 ticks; goal = cohort intel or team centroid.
- `src/sim/cohort_intel.rs`: Cavalry huntRange unlimited => cohort has_intel true if enemy centroid within 1e9, so goal = enemy centroid.

## Ranked root causes

1. **Charge state never entered (high impact).** Bundle enters `Charge` for 33 < d <= 240 with a lead goal and 0.8 s subState timer; production collapses this into `ADVANCE`/`ENGAGE` only. While `ADVANCE` does move, it loses the Charge approach speed (290 vs 150) and the subState lead, so contact/trample timing differs and Cavalry can spend long stretches not trampling. Fix: implement Cavalry Charge handling in `step`/`move_by_state` matching bundle lines 15695-15712, including subState 1 goal `cos/sin heading * 290` and timer. Estimate 0.5-1 day.

2. **ALERT brakes non-holds units (medium).** `src/sim/step_move.rs:60-90`: `ALERT if holds_ground` only; Cavalry in ALERT brakes. Combined with perception re-acquire every 4-8 ticks and `react` pauses, this can make Cavalry appear to stand. Fix: add a generic ALERT movement arm (walk toward target/goal at walkSpeed) or ensure Cavalry never stays ALERT beyond 0.4 s; bundle's Alert is a brief stand. Estimate 0.5 day.

3. **Trample gate too strict / attack only in ENGAGE.** `trample.rs:run` returns 0 if speed < 130; `step.rs:251` calls attack only in ENGAGE. In ADVANCE, no trample even if speed high. Bundle tramples during Charge/Engage. Fix: allow trample in Charge state or lower approach threshold. Estimate 0.5 day.

4. **Missing bundle brain branches.** Burn/startle/fire/idle-wander (`h.a`) branches at bundle 15660-15690 are not ported; Cavalry under fire or startled may not flee as bundle. Lower priority for "stands there" but affects reactivity. Estimate 1-2 days.

5. **Cohort intel goal can be stale.** `cohort_intel.rs` uses cohort centroids; if a cohort has no enemy centroid within huntRange (should be true with unlimited), goal may be None and `team_centroid` fallback. Usually fine; verify in mixed teams. Estimate 0.5 day.

## Test plan (fail-on-old)

- Deterministic 2-team Cavalry lines: assert positions change over 60 ticks and at least one trample impact (`stats.impacts > 0`) before 120 ticks.
- Unit test: Cavalry in ALERT with target beyond engage moves (velocity magnitude > 0) after one tick.
- Bundle citation checks: speed thresholds 130/290, subState timer 0.8, engage 33.

## Factual errors in prior reports

None found specific to Cavalry; prior audits note Cavalry as vehicle/trample but not AI state. This report flags missing Charge state as the main likely cause.

## Exact fix recipe

### 1. Exact production state machine for Cavalry (current tree)

Cavalry is not special-cased in `src/sim/step.rs` except trample. Relevant path:
- `step::step` (src/sim/step.rs:53) runs morale, then `state::decide_full` (src/sim/state.rs:145), then `state::boar_alert` (boar only), then reaction pause `ai::tick_reaction` (src/sim/ai.rs:86), then if `blind && target.is_none()` blind wander (false for Cavalry), then `step_move::move_by_state` (src/sim/step_move.rs:14), then `attack::attack` only if `state == ENGAGE` (src/sim/step.rs:251).
- `engage_range` (src/sim/step.rs:19): Cavalry = `radius 13.5 + def.radius 13.5 + melee_reach_extra 6.0` = 33.0.
- `sight_for` (src/sim/ai.rs, top): Idle Cavalry uses `sightRange 380` (not alert 420).
- `state::decide` (src/sim/state.rs:90): IDLE -> ENGAGE if dist <= 33, else ALERT if dist <= alert (380), else ADVANCE.
- `state::decide` ALERT branch: ENGAGE if dist <= 33, else ADVANCE if `now >= timer`, else ALERT.
- `state::decide` ENGAGE branch: ADVANCE if dist > `disengage_range(33)` = `1.1*33+6` = 42.3, else ENGAGE.
- `step_move::move_by_state` (src/sim/step_move.rs:14): ADVANCE|ENGAGE with target Some -> move toward target at `step_speed` = runSpeed 150 (src/sim/step_move.rs:440). ALERT for non-holds-ground falls to `_ => brake` (src/sim/step_move.rs ~133). CHARGE arm exists but is only reachable if state already CHARGE.
- `attack::attack` (src/sim/attack.rs:11): if cooldown > 0 or stun > 0 return; trample if `Special::Toss`; trample returns 0 if speed < 130 (src/sim/trample.rs:~86); cooldown set only if hit > 0.

Thus a Cavalry can look idle in these exact conditions:
- In `ALERT` for up to 0.4 s, it brakes (src/sim/step_move.rs ~133). Repeated perception cycles can re-enter ALERT if target distance stays 33 < d <= 380.
- In `ENGAGE` with speed < 130, trample does nothing, but movement still runs; visually it may "stand" until speed builds.
- If no target and cohort intel false, goal = team centroid; if centroid equals position (single side or symmetric), `_ => brake` in IDLE path? Actually IDLE with target None -> ADVANCE via decide, then move_by_state ADVANCE with goal Some moves. So not idle.
- `react` pause: `ai::tick_reaction` (src/sim/ai.rs:86) blocks movement for up to 0.25 s only when target changes.

### 2. Exact bundle Charge implementation (c3e6031.pretty.js:15695-15712)

Bundle brain branch after water check:
- if `(!m && d > 240) || d > 380`: state Advance, path to target at walkSpeed.
- else (d <= 240 and not wet): state Charge; lead prediction `w = min(d / N, 0.4)` where N = 290 (fullSpeed); `x = o + u.vx[n]*w`, `k = c + u.vy[n]*w`, `A = hypot(x,k)`; goalX/Y = `(x/A)*N`, `(k/A)*N` (N=290); if speed >= minSpeed (130) and not wet: `v.a(...)` (trample? actually speed check) > 0 and set `subState=1`, `timer = t.time + 0.8 * rng.range(0.8, 1.25)`; else if cooldown <= 0 and d <= radius+radius+10: trample `X`.
- subState 1 handling earlier: while `timer` not expired, goalX/Y = `cos/sin(heading)*N` (290) (walk along heading), then trample if speed >= minSpeed.

So Charge is an approach state for 33 < d <= 240 (actually d <= 240 and not wet), moving at up to 290 px/s along a lead vector, with a 0.8-1.0 s subState timer.

### 3. Exact minimal production edits

Add Cavalry Charge handling without changing other units:

A. In `src/sim/step.rs`, after `state::decide_full`, detect Cavalry close-range approach and set state to CHARGE when `target.is_some() && dist <= 240.0 && dist > engage (33.0)` and not wet (or always for Cavalry in this range). Use `state::CHARGE`. Set timer `w.time + 0.8 * rng.range(0.8, 1.25)` and subState 1. But `step` doesn't have rng? It does: `w.rng`. Use `w.rng.range(0.8, 1.25)`.

But `state::decide` doesn't know Charge entry. Better: in `step::step`, after `next` computed, if Cavalry and target Some and 33 < dist <= 240, override `next = state::CHARGE` and set timer/subState. Then state transition sets timer.

B. In `step_move::move_by_state`, add CHARGE arm for Cavalry (or generic): if target Some, compute lead goal as bundle: `w = min(d/290.0, 0.4)`; `x = dx + vx_target*w`; `k = dy + vy_target*w`; `A = hypot(x,k)`; goal = `(x/A)*290`, `(k/A)*290`; if subState 1, goal = `(cos heading, sin heading)*290`. Use `motion::apply` + integrate. Also trample if speed >= 130 and cooldown <= 0 and d <= radius+radius+10.

C. Trample in Charge: in `step::step`, after move, if state == CHARGE and Cavalry, call `attack::attack`? Currently attack only if ENGAGE. Add `|| state == CHARGE` for Cavalry. Or in move_by_state CHARGE arm call trample. Minimal: in step.rs after move, `if w.units[i].state == state::ENGAGE || (w.units[i].kind == UnitKind::Cavalry && w.units[i].state == state::CHARGE) { attack::attack(...) }`.

D. ALERT braking: for Cavalry specifically, in ALERT state, move toward target/goal at walkSpeed instead of brake. Minimal edit in move_by_state: handle `state::ALERT` for Cavalry (or generic) like ADVANCE but at walkSpeed 75, with 0.4 s timer. Or change `_ => brake` to move if goal exists. Safer: add `state::ALERT` arm for Cavalry.

### 4. Tests (fail-on-old)

- Add to `src/sim/battle_tests_trample.rs` or new module: deterministic two-line Cavalry battle, assert `w.units` positions change and `stats.impacts > 0` by tick 120.
- Add unit test in `src/sim/motion_tests.rs` or step tests: Cavalry in ALERT with target at distance 100 moves (velocity magnitude > 0) after one tick.
- Add test for Charge goal vector: given target at (100,0) with velocity (10,0), goal ≈ (290*min(100/290,0.4)/...) etc. Not necessary.

### 5. Files/line counts and splits

- `src/sim/step.rs` is 276 lines; adding ~15 lines keeps under 200? Actually 276 > 200 already (existing violation). New logic should go in `step_move.rs` (465 lines) or new module `cavalry.rs` to stay under 200. Create `src/sim/cavalry.rs` (~120 lines) with `charge_goal`, `enter_charge`, `move_charge`, and `#[cfg(test)]` module. Register in `mod.rs`.
- `src/sim/trample.rs` is 200 lines; no change needed.
- `src/sim/step_move.rs` 465 lines; add small ALERT arm for Cavalry or generic.

No day estimates. No code changes in this turn. Append only. Done.

## Stall trace verification

Exact production trace for a Cavalry unit with a live enemy target (no morale break, no stun, no airborne, no colony, no blind), using `src/sim/state.rs:90-160`, `src/sim/step.rs:53-276`, `src/sim/step_move.rs:14-150`:

- d=20 px: `engage_range` 33.0 (`src/sim/step.rs:19`), so `decide` IDLE->ENGAGE. State ENGAGE. `move_by_state` ENGAGE arm moves toward target at runSpeed 150. `attack` runs trample; speed likely <130 on first tick, returns 0, no cooldown set. Visually moving, not stuck.
- d=50 px: IDLE->ALERT (dist <= 380, >33). ALERT timer = now+0.4 (`state::entry_timer`, `src/sim/state.rs:170`). `move_by_state`: ALERT for non-holds-ground falls to `_ => brake` (`src/sim/step_move.rs` ~133), so velocity decays to 0 for up to 0.4 s. After timer, ALERT->ADVANCE, then moves. Repeated perception cycles can re-enter ALERT if distance remains 33<d<=380, causing intermittent braking.
- d=100 px: same as 50: ALERT then ADVANCE after 0.4 s.
- d=250 px: IDLE->ADVANCE (dist > 380? 250 <= 380 actually ALERT). Wait 250 <= 380, so ALERT then ADVANCE. For d=500 (>380): IDLE->ADVANCE immediately, moves toward target.
- `state::CHARGE` (src/sim/state.rs:12) exists but is only entered if current==CHARGE (`state::decide` line 93) or via `melee.rs`/`giant` paths; `step::step` never sets it for Cavalry. So Charge arm in `step_move.rs:138` is dead for Cavalry.
- `trample.rs` fails to apply in ENGAGE only if speed < 130; movement still occurs, so not a hard stall.
- Target acquisition: `acquire` (src/sim/step.rs:254) uses sight_for 380; if no enemy within 380, target None, goal = cohort intel or team centroid. Cavalry does not stand unless goal equals position.

Conclusion: Cavalry can look like it stands during ALERT braking windows (up to 0.4 s, repeatable) and when speed < 130 (no trample but moving). The missing Charge state is a speed/feel gap, not the sole stall. The ALERT braking is the real stall-like behavior. Recipe correction: prioritize fixing ALERT movement for Cavalry (or all non-holds units) before Charge; Charge is secondary for reactivity.
