//! Integration: separated teams close, colonies spawn, determinism, bench.

use super::*;

#[test]
fn separated_units_close_to_engage() {
    // Teams start far apart, no renderer repositioning.
    let left = Drawing {
        strokes: vec![Stroke {
            points: vec![Vec2 { x: 100.0, y: 360.0 }, Vec2 { x: 160.0, y: 360.0 }],
            width: 10.0,
            brush: defs::index_of("Soldier") as u32,
        }],
    };
    let right = Drawing {
        strokes: vec![Stroke {
            points: vec![
                Vec2 {
                    x: 1120.0,
                    y: 360.0,
                },
                Vec2 {
                    x: 1180.0,
                    y: 360.0,
                },
            ],
            width: 10.0,
            brush: defs::index_of("Soldier") as u32,
        }],
    };
    let mut b = battle::Battle::new_normal(&left, &right, 5);
    b.started = true;
    let start = b.world.team_centroid(0).unwrap().x;
    let mut engaged = false;
    for _ in 0..1200 {
        b.tick(1.0 / 60.0);
        if b.world
            .units
            .iter()
            .any(|u| u.alive && u.state == state::ENGAGE)
        {
            engaged = true;
            break;
        }
    }
    let end = b.world.team_centroid(0).unwrap().x;
    assert!(engaged, "never engaged");
    assert!(
        end > start + 100.0,
        "left team did not advance: {start} -> {end}"
    );
}

#[test]
fn colony_spawns_and_consumes() {
    let mut w = world::World::new(1280.0, 720.0, 3);
    let mut c = colony::Colony::new(0, Vec2 { x: 200.0, y: 360.0 });
    c.workers = 2;
    c.soldiers = 1;
    c.next_spawn = 0.0;
    let before = w.units.len();
    // Defending + soldiers available: first spawn is a soldier.
    colony::try_spawn(&mut w, &mut c);
    assert_eq!(w.units.len(), before + 1);
    assert_eq!(c.soldiers, 0);
    assert_eq!(w.units[before].colony_state, colony::DEFENDING);

    // Next spawn must be a worker; the hold gate is forced open.
    w.time = 10.0;
    c.next_spawn = 0.0;
    colony::try_spawn(&mut w, &mut c);
    assert_eq!(c.workers, 1);
    assert_eq!(w.units[before + 1].def, defs::index_of("Ant"));

    // Drain and confirm a third call yields nothing.
    w.time = 20.0;
    c.next_spawn = 0.0;
    colony::try_spawn(&mut w, &mut c);
    assert_eq!(c.workers, 0);
    assert_eq!(w.units.len(), before + 3);
    w.time = 30.0;
    c.next_spawn = 0.0;
    assert!(colony::try_spawn(&mut w, &mut c).is_none());
    assert_eq!(w.units.len(), before + 3);
}
/// Every field of every unit, including nested stance, corpse, necro, slime, giant and dragon
/// state. `Unit` derives Debug, so this snapshot cannot drift when a field is added (2026-12-16).
fn unit_snapshot(w: &world::World) -> Vec<String> {
    w.units.iter().map(|u| format!("{u:?}")).collect()
}

#[test]
fn determinism_1000() {
    let d = line(0);
    let mut a = battle::Battle::new_normal(&d, &d, 99);
    a.started = true;
    let mut b = battle::Battle::new_normal(&d, &d, 99);
    b.started = true;
    for _ in 0..1000 {
        a.tick(1.0 / 60.0);
        b.tick(1.0 / 60.0);
    }
    assert_eq!(a.world.samples.len(), b.world.samples.len());
    assert_eq!(a.result_metric(), b.result_metric());
    assert_eq!(a.done, b.done);
    // The old three assertions could pass with different worlds. Compare the full per-unit state
    // and the world's own clock, samples and projectiles (2026-12-16).
    assert_eq!(a.world.tick, b.world.tick);
    assert_eq!(a.world.time, b.world.time);
    assert_eq!(a.world.samples, b.world.samples);
    assert_eq!(unit_snapshot(&a.world), unit_snapshot(&b.world));
    let projectiles = |w: &world::World| {
        w.projectiles
            .iter()
            .map(|p| format!("{p:?}"))
            .collect::<Vec<_>>()
    };
    assert_eq!(projectiles(&a.world), projectiles(&b.world));
}

#[test]
fn battle_runs() {
    let d = line(0);
    let mut b = battle::Battle::new_normal(&d, &d, 1);
    b.started = true;
    for _ in 0..10 {
        b.tick(1.0 / 60.0);
    }
    assert!(!b.world.units.is_empty());
}

/// An ignored benchmark, not a correctness test: it fields 5000 units, ticks them 600 times and
/// only prints the elapsed wall clock. It asserts nothing and never runs in the default suite
/// (2026-12-16; `docs/research/REPORT.md` makes no 5000x600 claim).
#[test]
#[ignore]
fn bench_5000() {
    use std::time::Instant;
    let mut b = battle::Battle::new_normal(
        &Drawing { strokes: vec![] },
        &Drawing { strokes: vec![] },
        1,
    );
    for i in 0..5000u32 {
        let mut u = world::mk_unit(
            i,
            if i % 2 == 0 { 0 } else { 1 },
            0,
            Vec2 {
                x: (i as f32) * 0.1 % 1280.0,
                y: (i as f32) * 0.2 % 720.0,
            },
        );
        u.id = i;
        b.world.units.push(u);
    }
    let t = Instant::now();
    for _ in 0..600 {
        b.tick_force(1.0 / 60.0);
    }
    println!("BENCH 5000x600: {:?}", t.elapsed());
}
