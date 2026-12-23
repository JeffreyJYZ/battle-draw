//! The Ninja's spawn init draw order, smoke hop, stun, Flee and targetless walk,
//! driven through the production step.

use super::test_util::{at, ticks, world};
use crate::sim::battle::Battle;
use crate::sim::dust::DustKind;
use crate::sim::rng::Rng;
use crate::sim::state;
use crate::types::{Drawing, Stroke};

#[test]
fn init_draws_cooldown_then_both_aim_clocks_in_spawn_order() {
    const SEED: u64 = 0x51ce;
    let stroke = Stroke {
        points: vec![at(100.0, 100.0), at(300.0, 100.0)],
        width: 8.0,
        brush: crate::sim::defs::index_of("Ninja") as u32,
    };
    let d = Drawing {
        strokes: vec![stroke],
    };
    let b = Battle::new_normal(&d, &Drawing::default(), SEED);
    let n = b.world.units.len();
    assert!(n > 2, "only {n} ninjas");
    // Setup: bravery then reactTime per body, then the appended Ninja init.
    let mut rng = Rng::new(SEED);
    let mut base = Vec::new();
    for _ in 0..n {
        let bravery = rng.range(0.85, 1.15);
        let react = 0.15 * rng.range(0.4, 2.0);
        base.push((bravery, react));
    }
    for (i, (bravery, react)) in base.iter().enumerate() {
        let u = &b.world.units[i];
        assert_eq!(u.bravery.to_bits(), bravery.to_bits(), "unit {i} bravery");
        assert_eq!(u.react_time.to_bits(), react.to_bits(), "unit {i} react");
        let cd = rng.next_f32() * 0.65;
        let ax = 1.0 * rng.next_f32();
        let ay = 0.4 * rng.next_f32();
        assert_eq!(u.cooldown.to_bits(), cd.to_bits(), "unit {i} cooldown");
        assert_eq!(u.ninja.aim_x.to_bits(), ax.to_bits(), "unit {i} aimX");
        assert_eq!(u.ninja.aim_y.to_bits(), ay.to_bits(), "unit {i} aimY");
        assert_eq!(u.ninja.hop_start, f32::NEG_INFINITY);
        assert_eq!(u.ninja.sub_state, 0);
    }
}

#[test]
fn a_wounded_ninja_with_a_close_target_drops_smoke_and_runs() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(480.0, 300.0));
    w.units[0].hp = 20.0;
    let x0 = w.units[0].pos.x;
    ticks(&mut w, i, Some(1), 1);
    assert_eq!(w.units[0].ninja.sub_state & 1, 1, "smoke bit not set");
    assert_eq!(w.steam.count(), 1, "no steam cloud");
    assert_eq!(w.units[0].target, None, "target not cleared");
    assert_eq!(w.units[0].state, state::ADVANCE);
    assert!(w.units[0].vel.x < 0.0, "did not run away");
    let puffs: Vec<_> = (0..w.dust.written())
        .filter_map(|s| w.dust.get(s))
        .filter(|p| p.kind == DustKind::Smoke)
        .collect();
    assert_eq!(puffs.len(), 6, "smoke puffs {}", puffs.len());
    assert!((puffs[0].size - 1.4).abs() < 1e-6);
    assert!(w.sounds.written() > 0, "no steam sound");
    assert!(w.units[0].pos.x < x0);
    // The hop only fires once: the bit stays set and no second cloud appears.
    ticks(&mut w, i, Some(1), 2);
    assert_eq!(w.steam.count(), 1);
}

#[test]
fn the_hop_window_ends_after_1_6_seconds() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(480.0, 300.0));
    w.units[0].hp = 20.0;
    ticks(&mut w, i, Some(1), 1);
    assert_eq!(w.units[0].state, state::ADVANCE);
    // Just inside the window it is still the hop's Advance flee goal.
    w.time = w.units[0].ninja.hop_start + 1.5;
    ticks(&mut w, i, None, 1);
    assert_eq!(w.units[0].state, state::ADVANCE);
    // Past it, with no target, the brain walks the contact helper or Idles.
    w.time = w.units[0].ninja.hop_start + 1.7;
    ticks(&mut w, i, None, 1);
    assert_ne!(w.units[0].state, state::CHARGE);
}

#[test]
fn a_stunned_ninja_holds_its_heading_and_does_not_dash() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(480.0, 300.0));
    w.units[0].facing = 0.7;
    w.units[0].stun = 0.5;
    ticks(&mut w, i, Some(1), 1);
    assert!(!w.units[0].ninja.leaping, "dashed while stunned");
    assert!((w.units[0].facing - 0.7).abs() < 1e-6, "heading moved");
    assert_eq!(w.units[0].state, state::IDLE);
}

#[test]
fn a_fleeing_ninja_runs_from_the_threat_vector() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(480.0, 300.0));
    w.units[0].state = state::FLEE;
    w.units[0].threat_x = 10.0;
    ticks(&mut w, i, Some(1), 1);
    assert!(w.units[0].vel.x < 0.0, "did not flee the threat");
}

#[test]
fn a_targetless_ninja_falls_to_idle() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(900.0, 300.0));
    w.units[0].target = None;
    ticks(&mut w, i, None, 1);
    assert_eq!(w.units[0].state, state::IDLE);
}

#[test]
fn the_smoke_cloud_conceals_the_ninja_once_it_thickens() {
    let (mut w, i, _) = world(at(400.0, 300.0), at(480.0, 300.0));
    w.units[0].hp = 20.0;
    ticks(&mut w, i, Some(1), 1);
    // The thickness ramp rises over the first 0.15 of the puff's life.
    w.time += 0.6;
    crate::sim::conceal::pass(&mut w, 1.0 / 60.0);
    assert!(
        w.units[0].conceal.unseen >= crate::sim::conceal::STEAM_HIDDEN,
        "steam did not conceal: {}",
        w.units[0].conceal.unseen
    );
    assert!(
        w.steam.at(400.0, 300.0, w.time) > crate::sim::conceal::STEAM_THRESHOLD,
        "steam too thin"
    );
    // Control: a point outside every puff is not concealed.
    assert_eq!(w.steam.at(700.0, 300.0, w.time), 0.0);
}
