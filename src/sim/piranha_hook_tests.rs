//! The Piranha's init, stranded flop and bite through the production `step`
//! dispatch (`c3e6031.pretty.js:5251-5295`, `:5343-5368`).

use super::{HOP_SCALE, bite_impl, init};
use crate::sim::defs::index_of;
use crate::sim::fmath::Det;
use crate::sim::state;
use crate::sim::step::step;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{World, mk_terrain, mk_unit};
use crate::types::Vec2;

const DT: f32 = 1.0 / 60.0;

fn spawn(w: &mut World, name: &str, team: u8, x: f32, y: f32) -> usize {
    let u = mk_unit(w.units.len() as u32, team, index_of(name), Vec2 { x, y });
    w.units.push(u);
    w.units.len() - 1
}

fn pond(w: &mut World, at: Vec2, radius: f32) {
    w.terrains.push(mk_terrain(TerrainKind::Water, at, radius));
    w.rebuild_water();
}

fn run_init(w: &mut World) {
    for i in 0..w.units.len() {
        init(w, i);
    }
}

fn tick(w: &mut World, i: usize) {
    w.units[i].react = 0.0;
    w.units[i].react_time = 0.0;
    step(w, i, None, None, DT);
}

#[test]
fn init_draws_one_wander_angle_per_piranha_and_stamps_its_heading() {
    let mut w = World::new(1280.0, 720.0, 42);
    let a = spawn(&mut w, "Piranha", 0, 100.0, 100.0);
    w.units[a].facing = 0.7;
    let s = spawn(&mut w, "Soldier", 0, 200.0, 100.0);
    let b = spawn(&mut w, "Piranha", 1, 300.0, 100.0);
    w.units[b].facing = -1.2;
    let mut r = w.rng.clone();
    let ea = r.next_f32() * std::f32::consts::TAU;
    let eb = r.next_f32() * std::f32::consts::TAU;
    let after = r.next_f32();
    let soldier_wander = w.units[s].wander;
    run_init(&mut w);
    assert_eq!(w.units[a].wander, ea, "first Piranha takes the first draw");
    assert_eq!(
        w.units[b].wander, eb,
        "second takes the next, in spawn order"
    );
    assert_eq!(w.units[s].wander, soldier_wander, "a Soldier draws nothing");
    assert_eq!(w.units[a].piranha.last_victim, -1);
    assert_eq!(w.units[b].piranha.last_victim, -1);
    assert_eq!(w.units[a].piranha.heading, 0.7);
    assert_eq!(w.units[b].piranha.heading, -1.2);
    assert_eq!(w.rng.clone().next_f32(), after, "exactly two draws spent");
}

#[test]
fn stranded_drains_its_own_hp_and_idles_facing_its_heading() {
    let mut w = World::new(1280.0, 720.0, 3);
    let p = spawn(&mut w, "Piranha", 0, 100.0, 100.0);
    w.units[p].facing = 0.3;
    run_init(&mut w);
    w.units[p].facing = 1.0;
    w.units[p].timer = w.time + 100.0;
    let hp = w.units[p].hp;
    let max = w.units[p].max_hp;
    tick(&mut w, p);
    assert_eq!(w.units[p].state, state::IDLE);
    assert_eq!(w.units[p].facing, 0.3, "face = heading");
    assert!(
        (hp - w.units[p].hp - (max / 7.0) * DT).abs() < 1e-6,
        "drain {} not maxHp/7*dt {}",
        hp - w.units[p].hp,
        (max / 7.0) * DT
    );
}

#[test]
fn stranded_hop_toward_nearest_water_uses_the_bundle_timer_and_speeds() {
    let mut w = World::new(1280.0, 720.0, 5);
    pond(&mut w, Vec2 { x: 110.0, y: 360.0 }, 30.0);
    let p = spawn(&mut w, "Piranha", 0, 60.0, 360.0);
    run_init(&mut w);
    w.units[p].timer = w.time - 1.0;
    let mut r = w.rng.clone();
    let t1 = r.range(0.6, 1.5);
    let side = 45.0 * r.range(0.6, 1.2);
    let up = 110.0 * r.range(0.7, 1.2);
    tick(&mut w, p);
    assert!(
        (w.units[p].timer - (w.time + HOP_SCALE * t1)).abs() < 1e-4,
        "timer {} not {}",
        w.units[p].timer,
        w.time + HOP_SCALE * t1
    );
    assert!(
        (w.units[p].vz - up).abs() < 1e-3,
        "vz {} not {up}",
        w.units[p].vz
    );
    let v = w.units[p].vel;
    assert!(v.x > 0.0, "hop must head for the water at +x");
    assert!(
        (v.x.det_hypot(v.y) - (side - 300.0 * DT)).abs() < 1e-3,
        "speed {} not one stun-floor steer off {side}",
        v.x.det_hypot(v.y)
    );
    assert!(
        (w.units[p].stun - (2.0 * up / 900.0 + 0.3)).abs() < 1e-4,
        "stun {} is not the airtime plus 0.3",
        w.units[p].stun
    );
}

#[test]
fn stranded_hop_with_no_water_draws_a_random_way() {
    let mut w = World::new(1280.0, 720.0, 11);
    let p = spawn(&mut w, "Piranha", 0, 600.0, 360.0);
    run_init(&mut w);
    w.units[p].timer = w.time - 1.0;
    let mut r = w.rng.clone();
    let _t1 = r.range(0.6, 1.5);
    let a = r.next_f32() * std::f32::consts::TAU;
    let side = 45.0 * r.range(0.6, 1.2);
    let up = 110.0 * r.range(0.7, 1.2);
    let (dx, dy) = (a.det_cos(), a.det_sin());
    tick(&mut w, p);
    assert!((w.units[p].vz - up).abs() < 1e-3);
    assert!((w.units[p].vel.x - dx * (side - 300.0 * DT)).abs() < 1e-3);
    assert!((w.units[p].vel.y - dy * (side - 300.0 * DT)).abs() < 1e-3);
}

#[test]
fn a_bite_deals_its_signed_damage_and_rolls_its_splash_exactly() {
    let (mut saw_splash, mut saw_plain) = (false, false);
    for seed in 0..64u64 {
        let mut w = World::new(1280.0, 720.0, seed);
        pond(&mut w, Vec2 { x: 400.0, y: 360.0 }, 300.0);
        let p = spawn(&mut w, "Piranha", 0, 300.0, 300.0);
        let v = spawn(&mut w, "Soldier", 1, 312.0, 300.0);
        w.rebuild_grid();
        run_init(&mut w);
        w.units[p].cooldown = 0.0;
        let hp = w.units[v].hp;
        let dust = w.dust.written();
        let sounds = w.sounds.written();
        let mut r = w.rng.clone();
        let dmg = 6.0 + 2.0 * r.signed();
        let chance = r.next_f32();
        let splash = if chance < bite_impl::SPLASH_CHANCE {
            let jx = (w.units[p].pos.x + w.units[v].pos.x) * 0.5 + 4.0 * r.signed();
            let jy = (w.units[p].pos.y + w.units[v].pos.y) * 0.5;
            let angle = -std::f32::consts::FRAC_PI_2 + 0.6 * r.signed();
            let size = bite_impl::SPLASH_SIZE * r.range(0.7, 1.3);
            Some((jx, jy, angle, size))
        } else {
            None
        };
        let cd = bite_impl::COOLDOWN * r.range(0.8, 1.2);
        tick(&mut w, p);
        assert!(
            (hp - w.units[v].hp - dmg).abs() < 1e-5,
            "bite {dmg} not landed"
        );
        assert!((w.units[p].cooldown - (cd - DT)).abs() < 1e-5);
        assert_eq!(w.units[p].stance.attack, 1.0);
        match splash {
            Some((x, y, angle, size)) => {
                assert_eq!(w.dust.written(), dust + 1);
                let puff = w.dust.get(dust).expect("no splash puff");
                assert_eq!(puff.kind, crate::sim::dust::DustKind::Splash);
                assert_eq!((puff.x, puff.y, puff.angle, puff.size), (x, y, angle, size));
                assert_eq!(w.sounds.written(), sounds + 2, "Strike then Splash");
                saw_splash = true;
            }
            None => {
                assert_eq!(w.dust.written(), dust, "no splash on a miss");
                assert_eq!(w.sounds.written(), sounds + 1, "only the Strike");
                saw_plain = true;
            }
        }
        if saw_splash && saw_plain {
            return;
        }
    }
    panic!("64 seeds did not cover both splash branches");
}
