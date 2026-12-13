//! The shot leaves the drawn muzzle, not the feet: the first projectile
//! position sits at the weapon layer's foremost point, and the velocity keeps
//! the aim the sim computed before the offset existed.

use super::fire;
use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::world::{World, mk_unit};
use crate::types::{BrushId, Vec2};
use crate::visuals::Pose;

fn world_with(shooter: &str, target: Vec2) -> (World, usize, usize) {
    let mut w = World::new(640.0, 480.0, 7);
    let a = mk_unit(0, 0, index_of(shooter), Vec2 { x: 200.0, y: 300.0 });
    let b = mk_unit(1, 1, index_of("Giant"), target);
    w.units.push(a);
    w.units.push(b);
    (w, 0, 1)
}

fn fire_one(w: &mut World, i: usize, t: usize) -> crate::sim::world::Projectile {
    let p = UNIT_DEFS[w.units[i].def].projectile.clone().expect("block");
    fire(w, i, t, &p, 1.0);
    *w.projectiles.last().expect("no projectile was fired")
}

/// The foremost point of a brush's weapon layer, in world px for a unit
/// standing at `feet` facing right: drawn geometry read straight off the
/// painter's own layer loops, in body radii from the feet.
fn drawn_tip(name: &str, tag: &str, pose: Pose, feet: Vec2, r: f32) -> Vec2 {
    let id = crate::data::BRUSHES
        .iter()
        .find(|b| b.name == name)
        .map_or(BrushId(0), |b| b.id);
    let layer = crate::visuals::layers_pose(id, pose)
        .iter()
        .find(|l| l.tag == tag)
        .unwrap_or_else(|| panic!("{name} has no {tag} layer"));
    let tip = layer
        .loops
        .iter()
        .flat_map(|l| l.pts.iter())
        .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap())
        .expect("empty weapon layer");
    Vec2 {
        x: feet.x + tip.0 * r,
        y: feet.y + tip.1 * r,
    }
}

fn dist(a: Vec2, b: Vec2) -> f32 {
    ((a.x - b.x) * (a.x - b.x) + (a.y - b.y) * (a.y - b.y)).sqrt()
}

#[test]
fn a_snipers_shot_starts_at_the_drawn_rifle_tip() {
    let (mut w, i, t) = world_with("Sniper", Vec2 { x: 380.0, y: 300.0 });
    let feet = w.units[i].pos;
    let r = w.units[i].radius;
    let shot = fire_one(&mut w, i, t);
    let tip = drawn_tip("Sniper", "rifle", Pose::Rest, feet, r);
    // Sniper spread is 0.012 rad, so the spawn tracks the tip to a fraction
    // of a body radius; 0.15r is the stated tolerance.
    assert!(
        dist(shot.pos, tip) < 0.15 * r,
        "spawn {:?} is {} px from drawn tip {:?} (r {r})",
        shot.pos,
        dist(shot.pos, tip),
        tip
    );
}

#[test]
fn a_prone_snipers_shot_starts_at_the_prone_rifle_tip() {
    let (mut w, i, t) = world_with("Sniper", Vec2 { x: 380.0, y: 300.0 });
    w.units[i].stance.prone = 1.0;
    let feet = w.units[i].pos;
    let r = w.units[i].radius;
    let shot = fire_one(&mut w, i, t);
    let tip = drawn_tip("Sniper", "rifle", Pose::Prone, feet, r);
    assert!(
        dist(shot.pos, tip) < 0.15 * r,
        "spawn {:?} is {} px from prone tip {:?} (r {r})",
        shot.pos,
        dist(shot.pos, tip),
        tip
    );
}

#[test]
fn a_soldiers_shot_starts_at_its_rifle_tip_within_spread() {
    let (mut w, i, t) = world_with("Soldier", Vec2 { x: 380.0, y: 300.0 });
    let feet = w.units[i].pos;
    let r = w.units[i].radius;
    let shot = fire_one(&mut w, i, t);
    let tip = drawn_tip("Soldier", "rifle", Pose::Rest, feet, r);
    // Soldier spread is 0.16 rad: the spawn swings along the aim by up to
    // forward*r*sin(0.16) ≈ 0.26r, so the tolerance is 0.4r.
    assert!(
        dist(shot.pos, tip) < 0.4 * r,
        "spawn {:?} is {} px from drawn tip {:?} (r {r})",
        shot.pos,
        dist(shot.pos, tip),
        tip
    );
}

#[test]
fn the_offset_does_not_rotate_the_shot() {
    // The Grenadier declares no spread, so its velocity direction is the aim
    // itself: feet to feet, before the muzzle offset existed.
    let (mut w, i, t) = world_with("Grenadier", Vec2 { x: 380.0, y: 340.0 });
    let from = w.units[i].pos;
    let to = w.units[t].pos;
    let shot = fire_one(&mut w, i, t);
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let len = (dx * dx + dy * dy).sqrt();
    let speed = (shot.vel.x * shot.vel.x + shot.vel.y * shot.vel.y).sqrt();
    assert!(
        (shot.vel.x / speed - dx / len).abs() < 1e-6,
        "vel x {} off aim {}",
        shot.vel.x / speed,
        dx / len
    );
    assert!(
        (shot.vel.y / speed - dy / len).abs() < 1e-6,
        "vel y {} off aim {}",
        shot.vel.y / speed,
        dy / len
    );
    // And the spawn moved: forward of the feet and above them.
    assert!(shot.pos.x > from.x, "spawn not forward of the feet");
    assert!(
        shot.pos.y < from.y + dy / len * 20.0,
        "spawn not at weapon height"
    );
}

#[test]
fn every_ranged_brush_spawns_above_the_feet_inside_hit_reach() {
    // A flat shot's path must stay within one body radius of the feet-centred
    // hit circles it crosses, or no shot from that brush could ever land.
    for name in [
        "Soldier",
        "Flamethrower",
        "Sniper",
        "Grenadier",
        "Archer",
        "Mage",
    ] {
        let (mut w, i, t) = world_with(name, Vec2 { x: 380.0, y: 300.0 });
        let feet = w.units[i].pos;
        let r = w.units[i].radius;
        let shot = fire_one(&mut w, i, t);
        assert!(shot.pos.x > feet.x, "{name}: spawn not forward");
        assert!(shot.pos.y < feet.y, "{name}: spawn not above the feet");
        assert!(
            feet.y - shot.pos.y < r,
            "{name}: spawn height {} outside hit reach {r}",
            feet.y - shot.pos.y
        );
    }
}
