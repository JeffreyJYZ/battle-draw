//! Event magnitudes through `Battle::tick`: the Dragon's breath and a Boar's
//! trample queue the bundle's sizes, never a placeholder `1`.
//!
//! Extracted: `Flame` is emitted at size `3` (`c3e6031.pretty.js:1639`,
//! `:1855`) and `Trample` at size `1.6` (`:21505`).

use crate::sim::battle::Battle;
use crate::sim::defs::index_of;
use crate::sim::world::mk_unit;
use crate::types::{Drawing, Vec2};

fn battle() -> Battle {
    let mut b = Battle::new_normal(&Drawing::default(), &Drawing::default(), 7);
    b.started = true;
    b
}

fn add(b: &mut Battle, team: u8, brush: &str, x: f32, y: f32) -> usize {
    let i = b.world.units.len();
    b.world
        .units
        .push(mk_unit(i as u32, team, index_of(brush), Vec2 { x, y }));
    i
}

/// The sizes every event of `name` carried since `cursor`.
fn sizes(b: &Battle, cursor: u64, name: &str) -> Vec<f32> {
    (cursor..b.world.sounds.written())
        .filter(|&s| b.world.sounds.kind_name(s).as_deref() == Some(name))
        .filter_map(|s| b.world.sounds.size(s))
        .collect()
}

#[test]
fn a_dragon_breath_is_size_three() {
    let mut b = battle();
    add(&mut b, 0, "Dragon", 300.0, 300.0);
    add(&mut b, 1, "Soldier", 340.0, 300.0);
    let cursor = b.world.sounds.written();
    for _ in 0..600 {
        b.tick_force(1.0 / 60.0);
        if !sizes(&b, cursor, "Flame").is_empty() {
            break;
        }
    }
    let got = sizes(&b, cursor, "Flame");
    assert!(
        got.iter().any(|s| (s - 3.0).abs() < 1e-6),
        "the Dragon's breath sent {got:?}, not the extracted 3"
    );
}

#[test]
fn a_boar_trample_is_a_speed_fraction() {
    let mut b = battle();
    add(&mut b, 0, "Boar", 300.0, 300.0);
    // Re-recorded 2026-12-16 for the AI reach fix: the old 50 px start sat
    // outside the Boar's new 30.88 px Engage reach, so no trample fired. 30 px
    // keeps the test's intent (a trample at a close melee range).
    add(&mut b, 1, "Giant", 330.0, 300.0);
    let cursor = b.world.sounds.written();
    for _ in 0..600 {
        b.tick_force(1.0 / 60.0);
        if !sizes(&b, cursor, "Trample").is_empty() {
            break;
        }
    }
    let got = sizes(&b, cursor, "Trample");
    // The Boar's charge asks for `min(1, speed / fullSpeed)` (255,
    // `c3e6031:22449`): a fraction of full speed, never the Giant's 1.6.
    assert!(!got.is_empty(), "the Boar never trampled");
    assert!(
        got.iter().all(|s| *s > 0.0 && *s <= 1.0),
        "the trample sent {got:?}, not a speed fraction"
    );
}
