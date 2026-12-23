//! Pins for the 2026-12-23 Grenadier magazine/reload data correction and the
//! production projectile/reload path (`c3e6031.pretty.js`).

use super::fire;
use crate::sim::attack::tick_reload;
use crate::sim::defs::{UNIT_DEFS, index_of};
use crate::sim::spawn_unit::push_unit;
use crate::sim::state;
use crate::sim::step;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

fn block(name: &str) -> &'static crate::sim::projectile_def::ProjectileDef {
    UNIT_DEFS[index_of(name)]
        .projectile
        .as_ref()
        .expect("projectile block")
}

#[test]
fn grenadier_magazine_and_reload_match_the_bundle_six_and_four() {
    let g = block("Grenadier");
    assert_eq!(g.magazine(), 6.0, "c3:4942 init ammo, :4948 refill");
    assert_eq!(g.reload(), 4.0, "c3:5032 empty-shot, :5090 false gate");
    let f = block("Flamethrower");
    assert_eq!(f.magazine(), 90.0, "c3:4810 init ammo, :4816 refill");
    assert_eq!(f.reload(), 2.2, "c3:4847 empty-shot, :4877 false gate");
    let s = block("Soldier");
    assert_eq!(s.magazine(), 8.0, "c3:12341 magazine");
    assert_eq!(s.reload(), 2.4, "c3:12342 reloadTime");
}

#[test]
fn spawned_brushes_start_with_their_block_magazines() {
    for (name, mag) in [("Grenadier", 6.0), ("Flamethrower", 90.0), ("Soldier", 8.0)] {
        let u = mk_unit(0, 0, index_of(name), Vec2 { x: 100.0, y: 100.0 });
        assert_eq!(u.ammo, mag, "{name} mk_unit ammo");
        let mut out = Vec::new();
        let mut id = 0;
        push_unit(
            &mut out,
            &mut id,
            0,
            index_of(name),
            Vec2 { x: 100.0, y: 100.0 },
            0.0,
        );
        assert_eq!(out[0].ammo, mag, "{name} spawn ammo");
    }
}

#[test]
fn grenadier_empty_shot_reloads_for_four_seconds_jittered_and_refills_six() {
    let mut w = World::new(600.0, 600.0, 1);
    let shooter = mk_unit(0, 0, index_of("Grenadier"), Vec2 { x: 100.0, y: 100.0 });
    let target = mk_unit(1, 1, index_of("Giant"), Vec2 { x: 280.0, y: 100.0 });
    w.units.push(shooter);
    w.units.push(target);
    let p = block("Grenadier");
    w.units[0].ammo = 0.0;
    w.units[0].reload = 0.0;
    w.units[0].cooldown = 0.0;
    fire(&mut w, 0, 1, p, 1.7);
    assert!(w.projectiles.is_empty(), "empty magazine fired");
    let reload = w.units[0].reload;
    assert!(
        (3.6..=4.6).contains(&reload),
        "empty-shot reload 4*rng.range(0.9,1.15) got {reload}"
    );
    let mut ticks = 0;
    while w.units[0].reload > 0.0 && ticks < 400 {
        tick_reload(&mut w, 0, 1.0 / 60.0);
        ticks += 1;
    }
    assert_eq!(w.units[0].reload, 0.0);
    assert_eq!(w.units[0].ammo, 6.0, "reload refill must be six");
    assert!((216..=278).contains(&ticks), "reload took {ticks} ticks");
}

#[test]
fn targetless_grenadier_false_branch_runs_the_six_four_gate() {
    for (ammo, want_reload) in [(5.0, 4.0), (6.0, 0.0)] {
        let mut w = World::new(800.0, 800.0, 3);
        let u = mk_unit(0, 0, index_of("Grenadier"), Vec2 { x: 100.0, y: 100.0 });
        w.units.push(u);
        w.units[0].ammo = ammo;
        step::step(&mut w, 0, None, None, 1.0 / 60.0);
        assert_eq!(w.units[0].state, state::IDLE);
        assert_eq!(w.units[0].reload, want_reload, "ammo {ammo}");
    }
}
