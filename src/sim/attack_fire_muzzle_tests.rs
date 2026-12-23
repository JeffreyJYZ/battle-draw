//! The shot leaves the drawn muzzle, not the feet: the first projectile
//! position sits at the weapon layer's foremost point, and the velocity keeps
//! the aim the sim computed before the offset existed.

use crate::sim::defs::index_of;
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
    w.units[i].cooldown = 0.0;
    crate::sim::attack::attack(w, i, Some(t));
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
fn the_grenadiers_muzzle_is_one_radius_along_the_heading() {
    // Extracted `:5054-5058`: `f = radius[i]`, `m = cos(heading)`,
    // `v = sin(heading)`, spawn at `x + m*f, y + v*f` with no height term.
    // The heading is the facing before the brain's own face write (`:5024`),
    // which `mk_unit` leaves at 0.
    let (mut w, i, t) = world_with("Grenadier", Vec2 { x: 380.0, y: 340.0 });
    let from = w.units[i].pos;
    let r = w.units[i].radius;
    let shot = fire_one(&mut w, i, t);
    assert!((shot.pos.x - (from.x + r)).abs() < 1e-6, "{:?}", shot.pos);
    assert!((shot.pos.y - from.y).abs() < 1e-6, "{:?}", shot.pos);
    // The lob still travels toward the target.
    assert!(
        shot.vel.x > 0.0 && shot.vel.y.abs() < shot.vel.x,
        "off target"
    );
    assert!(shot.life >= 0.45, "life {} below the intercept", shot.life);
}

#[test]
fn every_ranged_brush_spawns_above_the_feet_inside_hit_reach() {
    // A flat shot's path must stay within one body radius of the feet-centred
    // hit circles it crosses, or no shot from that brush could ever land.
    // The Grenadier is out of this list on purpose: its extracted muzzle is at
    // feet height (`:5054-5058`), covered by the test above. The Archer is out
    // too since its own brain took the launch: `:22376-22377` puts the muzzle
    // `1.3 * radius` along the aim with no height term, pinned by
    // `archer::shot_tests::the_launch_reproduces_the_bundle_exactly`.
    for name in ["Soldier", "Flamethrower", "Sniper", "Mage"] {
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
