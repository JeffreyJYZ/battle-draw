//! Per-layer draw decisions, kept together beside `draw.rs`: which sway
//! transform a layer takes, and which layers a hat knock-off removes. Moved
//! here on 2026-12-16 so `draw.rs` stays at or under the repo's 200-line cap
//! without dropping a comment, a rule or the attribution on either decision.

use super::frame::Part;
use super::giant;
use super::giant_eye;
use super::motion::{self, Motion};
use super::{BrushId, LayerDesc, PartKind};

/// The sway transform a layer takes: a weapon's lag and bob, a hat's rock, a Giant's eye.
pub(super) fn part_of(brush: BrushId, layer: &LayerDesc, m: &Motion) -> Part {
    if brush.0 == giant::BRUSH_GIANT {
        if layer.tag == "eye.pupil" {
            return giant_eye::pupil_part(m);
        }
        if layer.tag == "eye.disc" {
            return giant_eye::disc_part(m);
        }
    }
    // A risen boar's pupil is the shader's small undead one, `0.06075` against `0.10935`.
    if brush.0 == motion::BRUSH_BOAR && m.undead && layer.tag == "eye.pupil" {
        return Part {
            scale: Some((motion::BOAR_PUPIL_AT, [motion::BOAR_UNDEAD_PUPIL; 2])),
            ..Part::STILL
        };
    }
    if let Some(part) = super::mood_marks::face_part(brush, layer, m) {
        return part;
    }
    if let Some(part) = motion::layer_part(brush, layer.tag, m) {
        return part;
    }
    m.part(layer.part, layer.pivot)
}

/// A hat knocked off by a blast removes every headgear layer, as the
/// shader's `v_shape & 64` skips `beanHeadgear` (`c3:22209`). Body and
/// eye layers keep their own kind and still draw. Re-recorded 2026-12-16.
pub(super) fn hatless_hides(layer: &LayerDesc, m: &Motion) -> bool {
    m.hatless && matches!(layer.part, PartKind::Hat | PartKind::HatCone)
}
