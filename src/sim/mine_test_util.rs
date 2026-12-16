//! Shared fixtures for the Mine fuse and blast chain-arm fail-on-old tests.
//! Kept in one module so the two test files cannot drift on how a mine or a
//! body is placed, or on how an emitted event is counted.

use crate::sim::defs::index_of;
use crate::sim::terrain::{MINE_RADIUS, TerrainKind};
use crate::sim::world::{World, mk_terrain, mk_unit};
use crate::types::Vec2;

pub const CENTRE: Vec2 = Vec2 { x: 100.0, y: 100.0 };

pub fn mine(w: &mut World, at: Vec2) {
    w.terrains
        .push(mk_terrain(TerrainKind::Mines, at, MINE_RADIUS));
}

pub fn body(w: &mut World, name: &str, at: Vec2) -> usize {
    let i = w.units.len();
    let mut u = mk_unit(i as u32, 1, index_of(name), at);
    u.hp = 1e6;
    u.max_hp = 1e6;
    // It stands on the plate instead of walking off it between ticks.
    u.stun = 1e9;
    w.units.push(u);
    i
}

pub fn mine_at(w: &World, at: Vec2) -> bool {
    w.terrains
        .iter()
        .any(|t| t.kind == TerrainKind::Mines && t.pos == at)
}

pub fn sound_count(w: &World, kind: &str) -> u64 {
    (0..w.sounds.written())
        .filter(|&s| w.sounds.kind_name(s).as_deref() == Some(kind))
        .count() as u64
}
