//! SnapUnit fixtures and element lookup shared by the hud test modules.

use crate::sim::snapshot::SnapUnit;
use crate::types::{BrushId, Vec2};

pub(crate) fn unit(brush: u32, alive: bool) -> SnapUnit {
    SnapUnit {
        pos: Vec2 { x: 0.0, y: 0.0 },
        z: 0.0,
        facing: 0.0,
        hp_ratio: 1.0,
        team: 0,
        alive,
        brush: BrushId(brush),
        phase: 0.0,
        state: 0,
        morale: 1.0,
        plague: false,
        bravery: 1.0,
        radius: 8.63,
        color: crate::data::BRUSHES[brush as usize].color,
        pose: crate::sim::pose::POSE_REST,
        pose_variant: 0,
    }
}

pub(crate) fn unit_on(brush: u32, alive: bool, team: u8) -> SnapUnit {
    let mut u = unit(brush, alive);
    u.team = team;
    u
}
pub(crate) fn text_under<'a>(
    els: &'a [rune::ElementInfo],
    row_key: &str,
    key: &str,
) -> Option<&'a str> {
    els.iter()
        .filter(|e| e.key.as_deref() == Some(key) && e.path.contains(row_key))
        .find_map(|e| e.text.as_deref())
}
