//! Production tests for the shared `Q` follow-ons (2026-12-16): the blast-centre
//! shield multiplier for owner -1 (`c3:10996-10998`, `:11138`), one `Explosion`
//! event per blast (`:11120`) and the deep-water toss rewrites (`:11116-11118`).

use super::defs::index_of;
use super::explosion::{self, Blast};
use super::terrain::TerrainKind;
use super::world::{World, mk_terrain, mk_unit};
use crate::types::Vec2;

const CENTRE: Vec2 = Vec2 { x: 100.0, y: 100.0 };
/// `m = 1 - block` for the Roman's shield (`c3:5549`, `:10996-10998`).
const SHIELDED_MULT: f32 = 0.35;

fn body(w: &mut World, at: Vec2) -> usize {
    let i = w.units.len();
    w.units.push(mk_unit(i as u32, 1, index_of("Soldier"), at));
    w.units[i].hp = 1e6;
    w.units[i].max_hp = 1e6;
    i
}

fn blast() -> Blast {
    Blast {
        radius: 70.0,
        min_falloff: 0.2,
        damage: 110.0,
        push: 260.0,
        stun: 0.6,
        noise_radius: 0.0,
        toss_up: 540.0,
        toss_speed: 230.0,
        toss_from: 0.3,
        hat_chance: 0.0,
        plasma: false,
        owner: -1,
    }
}

fn wet_world(at: Vec2) -> (World, usize) {
    let mut w = World::new(400.0, 400.0, 1);
    w.terrains
        .push(mk_terrain(TerrainKind::Water, CENTRE, 200.0));
    w.rebuild_water();
    let i = body(&mut w, at);
    (w, i)
}

#[test]
fn owner_minus_one_blast_reads_the_shield_at_the_centre() {
    let mut w = World::new(400.0, 400.0, 1);
    let at = Vec2 {
        x: CENTRE.x + 50.0,
        y: CENTRE.y,
    };
    let shielded = w.units.len();
    w.units
        .push(mk_unit(shielded as u32, 1, index_of("Roman"), at));
    w.units[shielded].hp = 1e6;
    w.units[shielded].max_hp = 1e6;
    w.units[shielded].facing = std::f32::consts::PI;
    let open = w.units.len();
    w.units.push(mk_unit(open as u32, 1, index_of("Roman"), at));
    w.units[open].hp = 1e6;
    w.units[open].max_hp = 1e6;
    w.units[open].facing = 0.0;

    explosion::explode(&mut w, CENTRE, &blast());
    let blocked = 1e6 - w.units[shielded].hp;
    let full = 1e6 - w.units[open].hp;
    assert!(
        (blocked - SHIELDED_MULT * full).abs() < 0.01 * full,
        "shielded {blocked} vs open {full}"
    );
}

#[test]
fn one_explosion_sound_per_blast_at_radius_over_60() {
    let mut w = World::new(400.0, 400.0, 1);
    let seq = w.sounds.written();
    explosion::explode(&mut w, CENTRE, &blast());
    assert_eq!(w.sounds.written() - seq, 1, "not exactly one blast sound");
    assert_eq!(
        w.sounds.kind_name(seq).as_deref(),
        Some("Explosion"),
        "the blast sound was not Explosion"
    );
    assert_eq!(w.sounds.size(seq), Some(70.0 / 60.0));
}

#[test]
fn wet_blast_rewrites_the_toss_fields() {
    // At 60 px the dry falloff is under tossFrom 0.3; wet sets it to 0.
    let far = Vec2 {
        x: CENTRE.x + 60.0,
        y: CENTRE.y,
    };
    let mut dry = World::new(400.0, 400.0, 1);
    let d = body(&mut dry, far);
    explosion::explode(&mut dry, CENTRE, &blast());
    assert_eq!(dry.units[d].vz, 0.0, "the dry far body was tossed");

    let (mut wet, t) = wet_world(far);
    explosion::explode(&mut wet, CENTRE, &blast());
    assert!(wet.units[t].vz > 0.0, "the wet far body was not tossed");

    let near = Vec2 {
        x: CENTRE.x + 10.0,
        y: CENTRE.y,
    };
    let mut dry = World::new(400.0, 400.0, 1);
    let d = body(&mut dry, near);
    explosion::explode(&mut dry, CENTRE, &blast());
    let (mut wet, t) = wet_world(near);
    explosion::explode(&mut wet, CENTRE, &blast());
    assert!(
        (wet.units[t].vz / dry.units[d].vz - 1.4).abs() < 1e-3,
        "tossUp rewrite wrong"
    );
    assert!(
        (wet.units[t].vel.x / dry.units[d].vel.x - 0.3).abs() < 1e-3,
        "tossSpeed rewrite wrong"
    );
}
