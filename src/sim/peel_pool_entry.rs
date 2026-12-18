use super::world::World;

pub fn apply(w: &mut World) {
    let mut peels = std::mem::take(&mut w.peels);
    peels.apply_with(w);
    w.peels = peels;
}

pub fn fling_all(w: &mut World, center: crate::types::Vec2, radius: f32) {
    let mut peels = std::mem::take(&mut w.peels);
    peels.fling_all(center, radius, w);
    w.peels = peels;
}

pub fn update_afloat_quiet(w: &mut World) {
    let mut peels = std::mem::take(&mut w.peels);
    peels.update_afloat_quiet(w);
    w.peels = peels;
}

pub const CAPACITY: usize = 1024;
pub const ROW: f32 = 34.64;
pub const COL: f32 = 40.0;
pub const CROWDED: f32 = 256.0;
pub const SPEED_GATE: f32 = 20.0;
pub const KICK_COOL: f32 = 0.6;
pub const KICK_ANGLE: f32 = 0.6;
pub const STUN: f32 = 0.9;
pub const FLING_REACH: f32 = 1.2;
pub const FLING_SPEED: f32 = 420.0;