//! The Ninja's dash gates and its carry corridor, through the production step.

use super::test_util::{at, ticks, world};
use crate::sim::dust::DustKind;
use crate::sim::state;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::World;
use crate::types::Vec2;

fn wall(w: &mut World, x: f32, y: f32, r: f32) {
    w.terrains.push(crate::sim::world::mk_terrain(
        TerrainKind::Wall,
        Vec2 { x, y },
        r,
    ));
}

#[test]
fn an_in_band_target_in_line_starts_the_dash() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(500.0, 300.0));
    ticks(&mut w, i, Some(1), 1);
    assert!(w.units[0].ninja.leaping, "no dash");
    assert_eq!(w.units[0].state, state::CHARGE);
    assert!((w.units[0].ninja.home_x - 400.0).abs() < 1e-4);
    assert!((w.units[0].ninja.timer - w.time).abs() < 1e-6);
    assert!(w.units[0].vel.x > 700.0, "dash speed {}", w.units[0].vel.x);
    // One Dust puff behind it, and the aim clock pushed six seconds out.
    let puffs: Vec<_> = (0..w.dust.written())
        .filter_map(|s| w.dust.get(s))
        .filter(|p| p.kind == DustKind::Dust)
        .collect();
    assert_eq!(puffs.len(), 1);
    assert!(w.units[0].ninja.aim_x > w.time + 5.0);
}

#[test]
fn the_dash_destination_is_clamped_by_the_body_radius() {
    let (mut w, i, _) = world(at(1200.0, 300.0), at(1300.0, 300.0));
    ticks(&mut w, i, Some(1), 1);
    assert!(w.units[0].ninja.leaping);
    let want = (1280.0 - 8.2 - 1200.0) / 0.18;
    assert!(
        (w.units[0].vel.x - want).abs() < 1e-3,
        "{} vs {want}",
        w.units[0].vel.x
    );
}

#[test]
fn a_wall_on_the_corridor_refuses_the_dash() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(500.0, 300.0));
    wall(&mut w, 460.0, 300.0, 12.0);
    ticks(&mut w, i, Some(1), 1);
    assert!(!w.units[0].ninja.leaping, "dashed through a wall");
}

#[test]
fn a_target_inside_the_18_px_gap_does_not_dash() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(430.0, 300.0));
    // 30 px centre distance minus the 16.83 radii sum is 13.17 < 18.
    ticks(&mut w, i, Some(1), 1);
    assert!(!w.units[0].ninja.leaping, "dashed inside the gap gate");
}

#[test]
fn the_dash_aim_clock_gates_a_second_dash() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(500.0, 300.0));
    ticks(&mut w, i, Some(1), 1);
    let aim = w.units[0].ninja.aim_x;
    // Land, then try again well before the clock: no new dash.
    w.time = aim - 1.0;
    w.units[0].ninja.leaping = false;
    ticks(&mut w, i, Some(1), 1);
    assert!(!w.units[0].ninja.leaping, "dashed before its aim clock");
}

#[test]
fn the_corridor_sweep_bites_at_most_two_bodies_and_pushes_them() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(500.0, 300.0));
    for x in [450.0, 470.0, 490.0] {
        let e = w.units.len();
        let def = crate::sim::defs::index_of("Soldier");
        w.units
            .push(crate::sim::world::mk_unit(e as u32, 1, def, at(x, 300.0)));
    }
    ticks(&mut w, i, Some(1), 7);
    let hurt: Vec<usize> = (1..w.units.len())
        .filter(|&k| w.units[k].hp < w.units[k].max_hp)
        .collect();
    assert_eq!(hurt.len(), 2, "sweep hit {hurt:?}");
    for k in hurt {
        assert!(w.units[k].stun >= 0.25 - 1e-6, "no stun");
        assert!(w.units[k].vel.x > 0.0, "not pushed along the dash");
    }
    assert_eq!(w.units[0].stance.attack, 1.0, "no attack pose");
    // The sweep sets `max(cooldown, 0.65)`; the same tick's integrate ticks it.
    assert!(w.units[0].cooldown >= 0.65 - 1.0 / 60.0 - 1e-6);
    assert_eq!(w.units[0].ninja.sub_state & 4, 0, "shuriken mark kept");
    let sparks = (0..w.dust.written())
        .filter_map(|s| w.dust.get(s))
        .filter(|p| p.kind == DustKind::Spark)
        .count();
    assert_eq!(sparks, 2, "sparks {sparks}");
}

#[test]
fn the_dash_lands_after_0_18_s_keeping_a_fifth_of_its_speed() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(500.0, 300.0));
    ticks(&mut w, i, Some(1), 1);
    let v0 = w.units[0].vel.x;
    // The landing itself, before the same tick's brain re-steers.
    w.time = w.units[0].ninja.timer + 0.2;
    crate::sim::ninja::carry(&mut w, i);
    assert!(!w.units[0].ninja.leaping, "still leaping after 0.18 s");
    assert!(
        (w.units[0].vel.x - 0.2 * v0).abs() < 1e-3,
        "{} vs {}",
        w.units[0].vel.x,
        0.2 * v0
    );
}

#[test]
fn a_leaping_ninja_keeps_its_dash_speed_without_steering() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(500.0, 300.0));
    ticks(&mut w, i, Some(1), 1);
    let v0 = w.units[0].vel;
    ticks(&mut w, i, Some(1), 3);
    assert!((w.units[0].vel.x - v0.x).abs() < 1e-3);
    assert!((w.units[0].vel.y - v0.y).abs() < 1e-3);
}
