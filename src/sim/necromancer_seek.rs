//! The Necromancer's feet: the hop, the walk to a corpse and the push-away.
//!
//! Extracted `c3e6031.pretty.js:18526-18585`: a far corpse is hopped to
//! (`:18530-18536`), a corpse farther than 320 is walked to (`:18541-18550`),
//! and the goal is then bent away from the nearest enemy (`:18560-18585`).

use super::super::defs::UNIT_DEFS;
use super::super::necromancer_consts::{
    EVADE_ANGLES, EVADE_CLEAR, EVADE_DISTANCE, EVADE_PAD, EVADE_QUERY_PAD,
};
use super::super::terrain::{Shape, blocks};
use super::super::world::World;
use super::{ENEMY_SIGHT, HOP_GAP};
use crate::sim::fmath::Det;
use crate::types::Vec2;

/// The extracted `D(t, i, x, y, r)` (`c3:18655-18668`): the nearest live,
/// non-prop enemy body within `range + r.h` of a point, where `r.h = 46`.
/// Unlike [`super::super::combat::nearest_enemy`] the point is not the unit's
/// own. The 46 px pad widens the evade scan to 346 and the landing clearance
/// to 166 px; 2026-12-16 audit finding 23.1.
pub(super) fn nearest_enemy(w: &World, i: usize, at: Vec2, range: f32) -> Option<usize> {
    let team = w.units[i].team;
    let reach = range + EVADE_QUERY_PAD;
    let mut best = None;
    let mut best_d2 = reach * reach;
    for (j, v) in w.units.iter().enumerate() {
        if j == i || !v.alive || v.hp <= 0.0 || v.team == team || v.is_prop() {
            continue;
        }
        let d2 = (v.pos.x - at.x).det_powi(2) + (v.pos.y - at.y).det_powi(2);
        if d2 < best_d2 {
            best_d2 = d2;
            best = Some(j);
        }
    }
    best
}

/// The extracted hop (`c3:18530-18536`): land 28 px from the corpse, on the
/// Necromancer's side, when that spot is inside the field and out of a wall.
pub(super) fn hop_to(w: &mut World, i: usize, s: usize) {
    let c = w.units[s].pos;
    let p = w.units[i].pos;
    let (dx, dy) = (p.x - c.x, p.y - c.y);
    let d = dx.det_hypot(dy).max(0.001);
    let clr = w.units[i].radius;
    teleport(w, i, c.x + dx / d * HOP_GAP, c.y + dy / d * HOP_GAP, clr);
}

/// The extracted enemy-evade hop (`c3:18376-18395`): try the ten directions
/// around the vector away from `enemy`, at [`EVADE_DISTANCE`], and take the
/// first whose landing spot has no enemy within [`EVADE_CLEAR`] and clears the
/// field by radius + [`EVADE_PAD`]. Returns true when the body hopped.
pub(super) fn evade_hop(w: &mut World, i: usize, enemy: usize) -> bool {
    let p = w.units[i].pos;
    let q = w.units[enemy].pos;
    let away = (p.y - q.y).det_atan2(p.x - q.x);
    let clr = w.units[i].radius + EVADE_PAD;
    for off in EVADE_ANGLES {
        let a = away + off;
        let at = Vec2 {
            x: p.x + a.det_cos() * EVADE_DISTANCE,
            y: p.y + a.det_sin() * EVADE_DISTANCE,
        };
        if nearest_enemy(w, i, at, EVADE_CLEAR).is_some() {
            continue;
        }
        // Bundle `P` (`c3:18611-18630`) raises no blast: the two `water_fx`
        // calls removed 2026-12-16 belonged to the Mage's flee blink, not to
        // this hop. Puffs and the Teleport voice stay in `teleport`.
        if teleport(w, i, at.x, at.y, clr) {
            return true;
        }
    }
    false
}

/// The extracted `P(t, i, x, y, r)` (`c3:18611-18630`): a hop only lands with
/// the body's clearance `clr` inside the field and off a solid wall. It drops
/// the velocity and restamps `hopStart`, so the 6 s gap starts at the landing.
/// Both ends of the hop raise the extracted six-puff ring (`I`, `:18631-18634`)
/// and the landing plays the `Teleport` voice (`:18627`).
fn teleport(w: &mut World, i: usize, x: f32, y: f32, clr: f32) -> bool {
    if x < clr || y < clr || x > w.w - clr || y > w.h - clr || solid_at(w, x, y) {
        return false;
    }
    let now = w.time;
    puffs(w, w.units[i].pos);
    let u = &mut w.units[i];
    u.pos = Vec2 { x, y };
    u.vel = Vec2 { x: 0.0, y: 0.0 };
    u.necro.hop_start = now;
    puffs(w, Vec2 { x, y });
    let who = super::super::voices::who(&w.units[i]);
    w.sounds
        .emit_source(crate::audio::Sfx::Teleport, 1.0, x, w.w, who);
    true
}

/// The extracted `I(t, e, n)` (`c3:18631-18634`): six puffs round a point, one
/// per sixth of a turn, size `0.7`.
fn puffs(w: &mut World, at: Vec2) {
    use super::super::dust::DustKind;
    for k in 0..6u8 {
        let angle = f32::from(k) / 6.0 * std::f32::consts::TAU;
        w.dust.add(at.x, at.y, angle, 0.7, DustKind::Dust);
    }
}

/// The extracted `walls.isSolidAt(x, y)` (`c3:18619`): a point inside a wall.
fn solid_at(w: &World, x: f32, y: f32) -> bool {
    w.terrains.iter().any(|tr| {
        if !blocks(tr.kind) {
            return false;
        }
        let (dx, dy) = (x - tr.pos.x, y - tr.pos.y);
        match tr.shape {
            Shape::Circle => dx.det_hypot(dy) < tr.radius,
            Shape::Box { aspect } => {
                dx.abs() < tr.radius && dy.abs() < tr.radius / aspect.max(0.01)
            }
        }
    })
}

/// The walk to the corpse (`c3:18541-18550`): close at `walkSpeed`.
pub(super) fn walk(w: &mut World, i: usize, s: usize) -> Vec2 {
    let speed = UNIT_DEFS[w.units[i].def].walk_speed.unwrap_or(50.0);
    super::super::step_move::toward(w, i, w.units[s].pos, 1.0, speed)
}

/// The extracted goal bend (`c3:18560-18585`): drop the goal's component into
/// the nearest enemy, add a run away from it, slide along a field edge, and
/// face the enemy while doing it.
pub(super) fn push_away(w: &mut World, i: usize, e: Option<usize>, goal: &mut Vec2) {
    let Some(e) = e else { return };
    let p = w.units[i].pos;
    let q = w.units[e].pos;
    let (mut nx, mut ny) = (p.x - q.x, p.y - q.y);
    let r = nx.det_hypot(ny).max(0.001);
    nx /= r;
    ny /= r;
    let inward = -(goal.x * nx + goal.y * ny);
    if inward > 0.0 {
        goal.x += nx * inward;
        goal.y += ny * inward;
    }
    let run = UNIT_DEFS[w.units[i].def].run_speed.unwrap_or(100.0);
    let away = run * ((ENEMY_SIGHT - r) / 75.0).min(1.0);
    goal.x += nx * away;
    goal.y += ny * away;
    let edge = w.units[i].radius + 30.0;
    let near_x = (p.x < edge && goal.x < 0.0) || (p.x > w.w - edge && goal.x > 0.0);
    let near_y = (p.y < edge && goal.y < 0.0) || (p.y > w.h - edge && goal.y > 0.0);
    if near_x {
        goal.x = 0.0;
        goal.y = if p.y >= q.y { 1.0 } else { -1.0 } * run;
    }
    if near_y {
        goal.y = 0.0;
        goal.x = if p.x >= q.x { 1.0 } else { -1.0 } * run;
    }
    face(w, i, q);
}

/// Face a point, the extracted `u.face[i] = atan2(dy, dx)`.
pub(super) fn face(w: &mut World, i: usize, p: Vec2) {
    let dx = p.x - w.units[i].pos.x;
    let dy = p.y - w.units[i].pos.y;
    if dx.abs() > 1e-3 || dy.abs() > 1e-3 {
        w.units[i].facing = dy.det_atan2(dx);
    }
}

/// Turn a goal velocity into this tick's motion, the extracted locomotion plus
/// the shared integration (water pace, bounds, cooldown).
pub(super) fn move_with(w: &mut World, i: usize, goal: Vec2, dt: f32) {
    super::super::motion::apply(w, i, goal, dt);
    super::super::step_move::integrate(w, i, dt);
}

/// The extracted flee move (`c3:18397`, `c.l(t, i, e, runSpeed)`): away from
/// the nearest enemy, else from the enemy centroid.
pub(super) fn flee(w: &mut World, i: usize, target: Option<usize>, goal: Option<Vec2>, dt: f32) {
    let away = target.map(|t| w.units[t].pos).or(goal);
    let want = match away {
        Some(p) => {
            let speed = super::super::step_move::step_speed(&w.units[i]);
            super::super::step_move::toward(w, i, p, -1.0, speed)
        }
        None => Vec2 { x: 0.0, y: 0.0 },
    };
    move_with(w, i, want, dt);
}
