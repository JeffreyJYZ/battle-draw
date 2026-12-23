//! Per-unit step: state transition, movement by state, and attack dispatch.

use super::attack;
use super::combat;
use super::defs::UNIT_DEFS;
use super::state;
use super::world::{Unit, UnitKind, World};
use crate::sim::fmath::Det;
use crate::types::Vec2;

#[path = "morale_pass.rs"]
pub mod morale_pass;
#[path = "perception.rs"]
pub mod perception;

/// Centre-to-centre reach at which Engage is entered.
///
/// A ranged brain compares centre distance against `range` alone
/// (`c3e6031.pretty.js:12958-12962`, applied `:12893`): Soldier 230, Archer 340,
/// Sniper 450. Adding both radii here made Soldier 247.26 and Sniper 467.26.
/// A melee brain has no `range`; it gates on the two radii plus its own constant
/// (Ape `+7`, Roman `+10`, Zombie `+3`, Boar `+4`, `:17635`, `:15768`, `:15307`,
/// `:22688`), not a flat 30 before the radii.
pub fn engage_range(u: &Unit) -> f32 {
    let def = &UNIT_DEFS[u.def];
    // A Giant carrying a tree measures its melee at `0.8 * (22 + 10)` rather
    // than `0.8 * 22` (`c3e6031.pretty.js:21633-21636`): the club adds 8 px.
    let club = if u.kind == UnitKind::Giant && u.giant.role > 0 {
        0.8 * super::giant_swing::CLUB_REACH
    } else {
        0.0
    };
    match def.attack_range {
        Some(range) => range + club,
        None => u.radius + def.radius + def.melee_reach_extra + club,
    }
}

/// Bundle `onDamaged` for the blind brain (`c3e6031.pretty.js:21847-21853`): a
/// blind body with no active sub-state re-aims `wander` at the attacker and arms
/// the 2.5 s charge timer. `damage::apply_cause` stamps `hit_at`/`last_attacker`;
/// the combat brain runs before projectile hits, so this fires the next tick.
pub fn blind_reaim(w: &mut World, i: usize) {
    let u = &w.units[i];
    if !u.blind || u.sub_state != 0 || u.last_attacker < 0 {
        return;
    }
    let a = u.last_attacker as usize;
    if a >= w.units.len() || w.time - u.hit_at > 1.5 / 60.0 {
        return;
    }
    let dx = w.units[a].pos.x - u.pos.x;
    let dy = w.units[a].pos.y - u.pos.y;
    w.units[i].wander = dy.det_atan2(dx) + 0.35 * w.rng.signed();
    w.units[i].timer = w.time + 2.5;
}

pub fn step(w: &mut World, i: usize, target: Option<usize>, goal: Option<Vec2>, dt: f32) {
    // A prop is scenery: the extracted hill's brain only zeroes its goal and
    // holds it `Idle` (`module527.txt:439-444`), so it is never steered and never
    // fights, though it can be hit and burned.
    if w.units[i].is_prop() {
        w.units[i].state = state::IDLE;
        return;
    }
    blind_reaim(w, i);
    // The bundle ticks reload at the top of the gun brain
    // (`c3e6031.pretty.js:12876-12878`, Grenadier `:4946-4948`, Flamethrower
    // `:4814-4816`), which the outer reaction-pause gate (`:6178-6181`) reaches
    // only after `react` has run out. The gate is read here, before
    // `tick_reaction` decrements `react`, so the transition tick (`react > 0`,
    // decremented to `<= 0`) still skips the tick exactly as the bundle's
    // `continue` does. A stunned gun keeps reloading because the bundle brain
    // ticks reload before its own stun return (`:12876-12882`), so this gate is
    // deliberately not moved past the stun arm.
    if w.units[i].react <= 0.0 {
        attack::tick_reload(w, i, dt);
    }
    w.units[i].state_time += dt;
    // The render-facing channels (mood, sway, walk phase, meal) step with the
    // body, before any early return, so a stunned or airborne unit still sways.
    let march = super::roman_march::stride_clock(w, i);
    let env = super::anim::fx::Env::of(w, i);
    super::anim::step_march_env(&mut w.units[i], dt, march, env);
    // The Dragon's own machine (`c3e6031.pretty.js:1555-2069`) owns the body
    // through a leap or a rear kick: its `V` zeroes the goal, the face and the
    // stun, and sets `z` itself, so neither the toss physics nor the stun pause
    // may run under it.
    if super::dragon::tick(w, i, target, dt) {
        return;
    }
    // Integrate the z axis every tick, land, and take the extracted fall damage
    // (`c3e6031.pretty.js:17029-17034`, `11434`). Landing also updates the stun.
    let landed = super::toss::integrate(w, i, dt);
    // The Ape's `onLanded` (`:17316-17372`) is the landing hook: a touchdown out
    // of the perch leap slams the ground instead of just stunning.
    if landed > 0.0 {
        super::ape::on_landed(w, i);
    }
    // The Cheetah's carry hook runs before the stun gate and the brain
    // (`c3e6031.pretty.js:6166-6168`): a leap that lands while stunned still
    // resolves.
    super::cheetah::carry(w, i);
    // The Ninja's carry hook is the same extracted pre-stun call
    // (`c3e6031.pretty.js:6166-6168`): the dash corridor resolves even when a
    // stun lands mid-leap.
    super::ninja::carry(w, i);
    // The Alligator's jaw hold is the same pre-stun call (`:6166-6168`,
    // `:2186-2217`): a grabbed body is pinned and mauled before any stun arm.
    super::alligator::carry(w, i);
    // The Snake's carry hook is the same pre-stun call (`:6166-6168`,
    // `:20982-21036`): it tracks the trail every tick and resolves a constricted
    // body even when a stun lands mid-swallow.
    super::snake::carry(w, i);
    if w.units[i].stun > 0.0 {
        w.units[i].stun -= dt;
        w.units[i].anim.fx.goal_vel = Vec2 { x: 0.0, y: 0.0 };
        // The Cheetah's brain stun arm (`:23200-23206`) aborts a long stun of a
        // pounce or a bite; the body itself is held by this block.
        if w.units[i].kind == UnitKind::Cheetah {
            super::cheetah::stunned(w, i);
        }
        // The Archer's stun arm (`c3e6031.pretty.js:22314-22316`) clears its
        // bow draw; the heading is already `facing`.
        if UNIT_DEFS[w.units[i].def].name == "Archer" {
            super::archer::stunned(w, i);
        }
        if w.units[i].kind == UnitKind::Ninja {
            super::ninja::stunned(w, i);
        }
        // The Piranha's stun arm (`:5296-5297`): a wet one keeps its heading,
        // while a dry one still drains and flops, since that arm returns first.
        if UNIT_DEFS[w.units[i].def].name == "Piranha" {
            super::piranha::stunned(w, i, dt);
        }
        // A stunned unit keeps its velocity but is not steered or allowed to act.
        super::step_move::integrate(w, i, dt);
        return;
    }
    // An airborne body has no ground goal: it sails through the arc until it
    // lands (`11322`, the `Et` guard the brain reads).
    if w.units[i].airborne() {
        w.units[i].anim.fx.goal_vel = Vec2 { x: 0.0, y: 0.0 };
        super::step_move::integrate(w, i, dt);
        return;
    }
    // The Giant's wind-up owns the body once started (`c3e6031.pretty.js:21467-21567`):
    // it lands the stomp or the second swing on its own timer.
    if super::giant_attack::tick(w, i, target, dt) {
        return;
    }
    // Perception and morale are their own whole-unit passes before this brain
    // (`c3e6031.pretty.js:6008-6146`): the think-tick scan caches `fear`,
    // `noise`, the threat vector and `odds`, and morale has already written any
    // Flee or rally. The brain only decides for a unit that is not routing.
    let engage = engage_range(&w.units[i]);
    // Extracted sight, not a multiple of the attack reach: a unit notices at
    // `sightRange`, or `alertSightRange` once its cohort is already alert
    // (`c3e6031.pretty.js:6044`).
    let alert = super::ai::sight_for(w, i).max(engage);
    let dist = target.map(|t| {
        let tp = w.units[t].pos;
        (tp.x - w.units[i].pos.x).det_hypot(tp.y - w.units[i].pos.y)
    });
    let cur = w.units[i].state;
    let timer = w.units[i].timer;
    let ctx = state::Ctx {
        hp_ratio: w.units[i].hp_ratio(),
        // No local target reads as a distant goal, never as Alert range.
        dist: Some(dist.unwrap_or(f32::INFINITY)),
        engage_range: engage,
        alert_range: alert,
    };
    // A routing unit keeps Flee; the morale pass owns the exit (`:6141-6143`).
    let next = if cur == state::FLEE {
        state::FLEE
    } else {
        state::decide(cur, &ctx, w.time, timer)
    };
    // Cavalry's own brain (`c3e6031.pretty.js:15664-15769`) has no Alert state:
    // it Advances outside the charge band, Charges inside it, and only Engages
    // when wet. The generic machine above is the ranged brain's, so its answer
    // is mapped here and only for Cavalry.
    let next = if w.units[i].kind == UnitKind::Cavalry {
        super::cavalry::next_state(
            cur,
            next,
            dist.unwrap_or(f32::INFINITY),
            super::damage::wet(w, i),
            w.units[i].burning > 0.0,
        )
    } else {
        next
    };
    // Extracted `:12898-12901`: a holds-ground unit with a target outside its weapon range goes to
    // `Alert` and holds there — it does not walk its target down. It still needs `Advance` to reach
    // its own `sightRange` in the first place, which is the `targetless` arm of `move_by_state`;
    // once the shared ranged no-target fallthrough runs (`:12938-12942`) that arm is overridden
    // to Idle below.
    let next = if super::step_move::holds_ground(&w.units[i]) {
        super::step_move::ground_state(
            next,
            target.is_some(),
            dist.unwrap_or(f32::INFINITY) <= engage,
        )
    } else {
        next
    };

    // The brain's reaction pause (`c3e6031.pretty.js:6178-6184`) sits before
    // `o.brain()` and so skips the brain's state write as well as movement and
    // attack. Running it after `decide_full` left the state label changing while
    // the unit stood still. A unit already fleeing (or breaking this tick)
    // ignores it: its rout belongs to morale, not the brain.
    let reacting = super::ai::tick_reaction(w, i, target, dt);
    if reacting && next != state::FLEE && w.units[i].state != state::FLEE {
        super::step_move::integrate(w, i, dt);
        return;
    }
    // The Cheetah's own brain (`c3e6031.pretty.js:23193-23333`) replaces the
    // generic state machine: it writes its own state and drives movement and
    // contact from its pounce/bite/leap sub-state, so it is dispatched at the
    // bundle's brain point and nothing after this line runs for it.
    if w.units[i].kind == UnitKind::Cheetah {
        super::cheetah::brain(w, i, target, goal, dt);
        return;
    }
    // The Archer's own brain (`c3e6031.pretty.js:22308-22416`) replaces the
    // shared ranged machine and shot: it writes its own state, faces its
    // smoothed aim, runs the group helpers and launches the arrow, so nothing
    // after this line runs for it.
    if UNIT_DEFS[w.units[i].def].name == "Archer" {
        super::archer::brain(w, i, target, dt);
        return;
    }
    // The Ninja's own brain (`c3e6031.pretty.js:22910-23080`) replaces the
    // generic machine: it writes its own state, sweeps its dash and throws its
    // shuriken fan, so nothing after this line runs for it.
    if w.units[i].kind == UnitKind::Ninja {
        super::ninja::brain(w, i, target, dt);
        return;
    }
    // The Boar's own brain (`c3e6031.pretty.js:22548-22716`) replaces the
    // generic machine: it owns its state, its role pivot, its water seek, its
    // trample and its gore, so nothing after this line runs for it.
    if w.units[i].kind == UnitKind::Boar {
        super::boar::brain(w, i, target, dt);
        return;
    }
    // The Alligator's shared brain `A` (`c3e6031.pretty.js:2219-2359`) replaces
    // the generic machine: it owns its sub-states, its herd recruit, its Charge
    // entry, its water seek and its bite, so nothing after this line runs for it.
    if UNIT_DEFS[w.units[i].def].name == "Alligator" {
        super::alligator::brain(w, i, target, dt);
        return;
    }
    // The Piranha's own brain (`c3e6031.pretty.js:5255-5434`) replaces the
    // generic machine: it clears its goal, writes its own state, searches the
    // water for prey, bites, charges or wanders, so nothing after this line
    // runs for it.
    if UNIT_DEFS[w.units[i].def].name == "Piranha" {
        super::piranha::brain(w, i, target, dt);
        return;
    }
    // The Ape's own brain (`c3e6031.pretty.js:17373-17656`) replaces the generic
    // machine: it owns its perch, chest beat, hurl, smash and Charge decision, so
    // nothing after this line runs for an Ape.
    if UNIT_DEFS[w.units[i].def].name == "Ape" {
        super::ape::brain(w, i, target, dt);
        return;
    }
    // The Rat's own brain (`c3e6031.pretty.js:13905-14118`) replaces the generic
    // machine: it owns carrion search and eating, group wander, idle pause,
    // Charge and the Engage bite with its plague arm, so nothing after this
    // line runs for a Rat.
    if UNIT_DEFS[w.units[i].def].name == "Rat" {
        super::rat::brain(w, i, target, dt);
        return;
    }
    // The Snake's own brain (`c3e6031.pretty.js:20873-21053`) replaces the
    // generic machine: it owns its lock, bite, constrict, orbit and chase, so
    // nothing after this line runs for a Snake.
    if UNIT_DEFS[w.units[i].def].name == "Snake" {
        super::snake::brain(w, i, target, dt);
        return;
    }
    if next != cur {
        w.units[i].state = next;
        w.units[i].state_time = 0.0;
        w.units[i].timer = state::entry_timer(next, w.time);
    }
    // Extracted Grenadier target branch (`c3e6031.pretty.js:4960`): a present
    // target drops a running reload while the magazine is not empty. The
    // shared ranged brain has no such line, so the helper is Grenadier-only.
    super::attack::cancel_partial_reload_on_target(w, i, target);
    // Extracted Roman brain target branch (`c3e6031.pretty.js:5616-5633`):
    // Charge emit and `markEngaged` are brain-side, after the stun/Flee and
    // reaction gates and before movement. `markEngaged` is consumed by the
    // next tick's `groups.update`.
    if w.units[i].state != state::FLEE {
        super::charge::drilled(w, i, dist);
        super::formation::formation_sync::mark_target_engaged(w, i, target);
    }
    // Extracted holds-ground group-contact reaction (`c3e6031.pretty.js:12918-12936`):
    // with no local target, a remembered cohort contact and an expired reaction,
    // the unit turns to Alert facing that point and stands instead of idling.
    // When the reaction declines, the shared ranged brain falls through to
    // `Idle` and its magazine reload gate (`:12938-12942`).
    if target.is_none()
        && w.units[i].state != state::FLEE
        && super::step_move::holds_ground(&w.units[i])
    {
        if super::step_move::hold_alert(w, i, dt) {
            return;
        }
        super::contact_reaction::hold_fallthrough(w, i);
    }
    // Re-recorded 2026-12-16 with the blind arm: with no target the brain
    // charges or advances along `wander` and returns (`c3:21611-21623`).
    if w.units[i].blind && target.is_none() {
        super::step_move::blind_wander(w, i, dt);
        return;
    }
    super::ai::face_enemy(w, i, target);
    // Extracted ant brain (`module527.txt:183-198`): a colony-owned ant that
    // finds a foe close to it — or close to its hill — drops what it was doing
    // and defends. That is the only way out of `Foraging`/`Returning` by threat.
    let colony_owned = w.units[i].colony > 0;
    if colony_owned
        && matches!(
            w.units[i].sub_state,
            state::ANT_FORAGING | state::ANT_RETURNING
        )
        && dist.is_some_and(|d| d < engage)
    {
        w.units[i].sub_state = state::ANT_DEFENDING;
    } // A colony-owned ant still out for food is moved by its colony
    // (`colony::tick`), not by the combat brain: the extracted brain has one
    // path that branches into the colony sub-states (`module527.txt:167-355`),
    // so the two never fight over its velocity. A `Carrying` hauler is driven by
    // `colony_carry::step` for the same reason.
    if matches!(
        w.units[i].sub_state,
        state::ANT_FORAGING | state::ANT_RETURNING | state::ANT_CARRYING
    ) {
        return;
    }
    // A Necromancer's brain is corpse-driven (`c3e6031.pretty.js:18240-18620`)
    // and steers its own body, so it replaces the generic movement and attack.
    if matches!(w.units[i].kind, UnitKind::Necromancer) {
        super::necromancer::brain(w, i, target, goal, dt);
        return;
    }
    // Extracted drilled formation branch (`c3e6031.pretty.js:5679-5710`): a
    // Roman cohort member that is not in close contact, charging or fleeing
    // follows its cohort front, standing or marching. It owns the body's
    // movement, so the generic per-state move is skipped.
    if super::roman_march::drilled(w, i, next, dt) {
        return;
    }
    super::step_move::move_by_state(w, i, target, goal, dt);
    if w.units[i].state == state::ENGAGE {
        if w.units[i].kind == UnitKind::Cavalry {
            // The bundle's wet Engage is the ordinary targeted melee `X`
            // (`c3e6031.pretty.js:15729-15743`), not the Toss trample the
            // generic dispatch would run for every mount.
            super::cavalry::engage(w, i, target);
        } else {
            attack::attack_ctx(w, i, target, dt, cur == state::ENGAGE);
        }
    } else if w.units[i].kind == UnitKind::Cavalry && w.units[i].state == state::CHARGE {
        // The bundle tramples inside the Charge, not only in Engage
        // (`:15763-15769`); a slow or wet charger at contact strikes instead.
        super::cavalry::strike(w, i, target);
    }
}

pub fn acquire(w: &World, i: usize) -> Option<usize> {
    let factor = if w.units[i].state == state::ENGAGE {
        state::DISENGAGE
    } else {
        1.0
    };
    let range = super::ai::sight_for(w, i) * factor;
    let best = combat::nearest_enemy_seen(w, i, range)?;
    // Extracted `:6074-6079`: a target farther than 50 px behind dense steam is
    // lost. `boss` is never set in the bundle's tables, so the `!boss` guard is
    // always true here.
    if w.steam.count() > 0 {
        let a = w.units[i].pos;
        let b = w.units[best].pos;
        let d2 = (b.x - a.x).det_powi(2) + (b.y - a.y).det_powi(2);
        if d2 > 2500.0 && w.steam.blocks(a.x, a.y, b.x, b.y, w.time) {
            return None;
        }
    }
    Some(best)
}

#[cfg(test)]
#[path = "reload_exactness_tests.rs"]
mod reload_exactness_tests;
