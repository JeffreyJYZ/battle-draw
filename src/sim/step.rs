//! Per-unit step: state transition, movement by state, and attack dispatch.

use super::attack;
use super::combat;
use super::defs::UNIT_DEFS;
use super::state;
use super::world::{Unit, World};
use crate::types::Vec2;

/// Attack range plus body radius: the reach at which Engage is entered.
pub fn engage_range(u: &Unit) -> f32 {
    let def = &UNIT_DEFS[u.def];
    def.attack_range.unwrap_or(30.0) + u.radius + def.radius
}

pub fn step(w: &mut World, i: usize, target: Option<usize>, goal: Option<Vec2>, dt: f32) {
    w.units[i].state_time += dt;
    // Integrate the z axis every tick, land, and take the extracted fall damage
    // (`c3e6031.pretty.js:17029-17034`, `11434`). Landing also updates the stun.
    super::toss::integrate(w, i, dt);
    if w.units[i].stun > 0.0 {
        w.units[i].stun -= dt;
        // A stunned unit keeps its velocity but is not steered or allowed to act.
        super::step_move::integrate(w, i, dt);
        return;
    }
    // An airborne body has no ground goal: it sails through the arc until it
    // lands (`11322`, the `Et` guard the brain reads).
    if w.units[i].airborne() {
        super::step_move::integrate(w, i, dt);
        return;
    }
    // Extracted ordering. The sim registers its systems as `strategy`, `morale`,
    // `brain` (`c3e6031.pretty.js:5817`, `6098`, `6146`), so morale breaks a unit
    // that has lost its nerve **before** the brain runs. The reaction pause is a
    // brain-level gate, so it belongs inside the brain step and must never
    // pre-empt a flee.
    let engage = engage_range(&w.units[i]);
    // Extracted sight, not a multiple of the attack reach: a unit notices at
    // `sightRange`, or `alertSightRange` once its cohort is already alert
    // (`c3e6031.pretty.js:6044`).
    let alert = super::ai::sight_for(w, i).max(engage);
    let dist = target.map(|t| {
        let tp = w.units[t].pos;
        (tp.x - w.units[i].pos.x).hypot(tp.y - w.units[i].pos.y)
    });
    let hp_ratio = w.units[i].hp_ratio();
    let cur = w.units[i].state;
    let timer = w.units[i].timer;
    let ctx = state::Ctx {
        hp_ratio,
        // No local target reads as a distant goal, never as Alert range.
        dist: Some(dist.unwrap_or(f32::INFINITY)),
        engage_range: engage,
        alert_range: alert,
    };
    let block = super::morale::for_unit(&UNIT_DEFS[w.units[i].def].name);
    let casualty = w.casualty_ratio(w.units[i].cohort);
    let fear = w.units[i].fear;
    let bravery = w.units[i].bravery;
    let target_morale = super::morale::target(
        &block,
        bravery,
        hp_ratio,
        odds(w, i, target),
        fear,
        casualty,
    );
    let next = state::decide_full(
        cur,
        &ctx,
        w.time,
        timer,
        &block,
        w.units[i].morale,
        w.units[i].state_time,
    );
    w.units[i].morale = super::morale::step(w.units[i].morale, target_morale, &block, dt);
    // Extracted `:12898-12901`: a holds-ground unit with a target outside its weapon range goes to
    // `Alert` and holds there — it does not walk its target down. It still needs `Advance` to reach
    // its own `sightRange` in the first place, which is the `targetless` arm of `move_by_state`.
    let next = if super::step_move::holds_ground(&w.units[i]) {
        super::step_move::ground_state(
            next,
            target.is_some(),
            dist.unwrap_or(f32::INFINITY) <= engage,
        )
    } else {
        next
    };

    if next != cur {
        w.units[i].state = next;
        w.units[i].state_time = 0.0;
        w.units[i].timer = state::entry_timer(next, w.time);
    }
    face_enemy(w, i, target);
    // The brain's reaction pause (`c3e6031.pretty.js:6175-6177`): a unit that
    // has only just noticed a target stands where it is for `reactionTime` and
    // does not close or swing. A unit already fleeing ignores it, because its
    // rout is the morale system's decision and not something to reconsider.
    if w.units[i].state != state::FLEE && super::ai::tick_reaction(w, i, target, dt) {
        super::step_move::integrate(w, i, dt);
        return;
    }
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
    }
    // A colony-owned ant still out for food is moved by its colony
    // (`colony::tick`), not by the combat brain: the extracted brain has one
    // path that branches into the colony sub-states (`module527.txt:167-355`),
    // so the two never fight over its velocity.
    if matches!(
        w.units[i].sub_state,
        state::ANT_FORAGING | state::ANT_RETURNING
    ) {
        return;
    }
    super::step_move::move_by_state(w, i, target, goal, dt);
    if w.units[i].state == state::ENGAGE {
        attack::attack(w, i, target);
    }
}

/// Enemy-to-self strength ratio inside sight, the extracted `odds` (`u.odds[i]`)
/// that the morale formula reads (`c3e6031.pretty.js:6090`). 1.0 when nothing
/// is nearby, so a quiet field carries no morale penalty.
fn odds(w: &World, i: usize, target: Option<usize>) -> f32 {
    let Some(t) = target else { return 1.0 };
    let me = w.units[i].strength.max(0.1);
    (w.units[t].strength / me).max(0.0)
}

fn face_enemy(w: &mut World, i: usize, target: Option<usize>) {
    let Some(t) = target else { return };
    let dx = w.units[t].pos.x - w.units[i].pos.x;
    let dy = w.units[t].pos.y - w.units[i].pos.y;
    if dx.abs() > 1e-3 || dy.abs() > 1e-3 {
        w.units[i].facing = dy.atan2(dx);
    }
}

pub fn acquire(w: &World, i: usize) -> Option<usize> {
    let factor = if w.units[i].state == state::ENGAGE {
        state::DISENGAGE
    } else {
        1.0
    };
    let range = super::ai::sight_for(w, i) * factor;
    combat::nearest_enemy(w, i, range)
}
