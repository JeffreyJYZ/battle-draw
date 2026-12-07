//! The Necromancer's hop effects through `Battle::tick`: the extracted
//! six-puff ring at each end of a hop (`I`, `c3e6031.pretty.js:18631-18634`) and
//! the `Teleport`/`Raise` voices (`:18627`, `:18557`).

use super::tests::{add, battle, kill, quiet};
use crate::sim::battle::Battle;
use crate::sim::dust::{DustEvent, DustKind};
use crate::sim::necromancer_consts::HOP_GAP;
use crate::types::Vec2;

const TAU: f32 = std::f32::consts::TAU;

fn puffs_since(b: &Battle, cursor: u64) -> Vec<DustEvent> {
    (cursor..b.world.dust.written())
        .filter_map(|s| b.world.dust.get(s))
        .collect()
}

fn voices_since(b: &Battle, cursor: u64) -> Vec<String> {
    (cursor..b.world.sounds.written())
        .filter_map(|s| b.world.sounds.kind_name(s))
        .collect()
}

/// Six puffs round `at`, one per sixth of a turn, size `0.7`.
fn assert_ring(puffs: &[DustEvent], at: Vec2) {
    assert_eq!(puffs.len(), 6);
    for (k, p) in puffs.iter().enumerate() {
        assert_eq!((p.x, p.y), (at.x, at.y), "puff {k} left the ring");
        assert!((p.size - 0.7).abs() < 1e-6, "puff {k} size {}", p.size);
        assert!(
            (p.angle - k as f32 / 6.0 * TAU).abs() < 1e-5,
            "puff {k} angle {}",
            p.angle
        );
        assert_eq!(p.kind, DustKind::Dust);
    }
}

#[test]
fn a_corpse_hop_puffs_both_ends_and_plays_teleport_then_raise() {
    let mut b = battle();
    let n = add(&mut b, 0, "Necromancer", 200.0, 300.0);
    let corpse = add(&mut b, 0, "Soldier", 600.0, 300.0);
    kill(&mut b, corpse);
    quiet(&mut b);
    let start = b.world.units[n].pos;
    let dust0 = b.world.dust.written();
    let sound0 = b.world.sounds.written();
    b.tick_force(1.0 / 60.0);
    let end = Vec2 {
        x: 600.0 - HOP_GAP,
        y: 300.0,
    };
    assert!(
        (b.world.units[n].pos.x - end.x).abs() < 5.0,
        "no hop: x = {}",
        b.world.units[n].pos.x
    );
    let puffs = puffs_since(&b, dust0);
    assert_eq!(puffs.len(), 12, "six puffs at each end");
    assert_ring(&puffs[..6], start);
    assert_ring(&puffs[6..], end);
    assert_eq!(
        voices_since(&b, sound0),
        vec!["Teleport".to_string(), "Raise".to_string()],
        "the hop and the wind-up must queue their own voices"
    );
}

#[test]
fn an_evade_hop_puffs_both_ends() {
    let mut b = battle();
    let n = add(&mut b, 0, "Necromancer", 640.0, 360.0);
    let foe = add(&mut b, 1, "Soldier", 680.0, 360.0);
    b.world.units[foe].stun = 1e6;
    b.world.units[n].morale = 100.0;
    let start = b.world.units[n].pos;
    let dust0 = b.world.dust.written();
    for _ in 0..60 {
        b.tick_force(1.0 / 60.0);
        if b.world.units[n].necro.hop_start > 0.0 {
            break;
        }
    }
    assert!(b.world.units[n].necro.hop_start > 0.0, "no evade hop");
    let puffs = puffs_since(&b, dust0);
    assert_eq!(puffs.len(), 12, "six puffs at each end");
    assert_ring(&puffs[..6], start);
    let end = Vec2 {
        x: puffs[6].x,
        y: puffs[6].y,
    };
    assert_ring(&puffs[6..], end);
    assert!(
        (end.x - start.x).abs() > 100.0,
        "both rings landed on the same spot"
    );
}
