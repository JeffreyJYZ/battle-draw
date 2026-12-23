//! Shared concealment test fixture: a body of `name` on `team` alternating.

use crate::sim::defs::index_of;
use crate::sim::world::{World, mk_unit};
use crate::types::Vec2;

pub fn add(w: &mut World, name: &str, x: f32, y: f32) -> usize {
    let id = w.units.len() as u32;
    w.units.push(mk_unit(
        id,
        u8::from(id.is_multiple_of(2)),
        index_of(name),
        Vec2 { x, y },
    ));
    w.units.len() - 1
}
