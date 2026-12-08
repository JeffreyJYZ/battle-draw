//! Ground plane and the mark that makes it read as a floor.
//!
//! Measured from `screens/05-battle-drawing.png` and `06-team-battle.png`: the battlefield is
//! pure white edge to edge. Every row of the field area outside the ink samples
//! `255,255,255` (the whole image is 98.3% `#ffffff`), so the reference has no horizon band and
//! no ground-edge line: its floor reads from the soft contact shadow under each body. The wall
//! shader paints its ground shadow at `SHADOW` 0.144 (`c3e6031.pretty.js:22228`), the darkest
//! ground mark in the reference, and a unit's own shadow is the wide flat ellipse under its
//! feet (`05-battle-drawing.png`: about 50 px across and 7 px deep at radius 8.63).
//!
//! So the ground is the canvas itself, and the only thing drawn for it is a shadow.

use crate::sim::terrain::TerrainKind;
use crate::types::Vec2;
use crate::ui::theme;
use rune::Shape;
use rune::shape::{FillRule, Path};

/// Ground colour: the reference field is the white canvas (sampled #ffffff).
pub const GROUND_COLOR: (f32, f32, f32) = (1.0, 1.0, 1.0);
/// The wall shader's `SHADOW` (`walls.frag`, `c3e6031.pretty.js:22228`): the darkest ground mark
/// the reference paints.
pub const GROUND_SHADOW: f32 = 0.144;
/// A unit's contact shadow across, over its quad width (measured: ~50 px at radius 8.63, and
/// the quad is 6 radii = 51.8 px).
pub const SHADOW_SPREAD: f32 = 0.97;
/// The same shadow's depth, over the quad width (~7 px at radius 8.63).
pub const SHADOW_DEPTH: f32 = 0.13;
/// Points around the shadow ellipse: one flat fill, so smoothness is only its edge.
const SHADOW_PTS: usize = 28;

pub fn ground_color() -> rune::Color {
    theme::color(GROUND_COLOR)
}

/// Shadow ink at `alpha`: black over whatever ground is under it.
pub fn shadow_color(alpha: f32) -> rune::Color {
    rune::Color {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: alpha.clamp(0.0, 1.0),
    }
}

/// One ellipse, as a polygon.
fn ellipse(c: Vec2, rx: f32, ry: f32) -> Vec<[f32; 2]> {
    (0..SHADOW_PTS)
        .map(|i| {
            let a = i as f32 / SHADOW_PTS as f32 * std::f32::consts::TAU;
            [c.x + a.cos() * rx, c.y + a.sin() * ry]
        })
        .collect()
}

/// Paint a body's contact shadow: a soft flat ellipse on the ground under `feet`, `across`
/// points wide (a unit's quad width). Two fills stand in for the reference's fade, the wider one
/// fainter, so the edge is not a hard line.
pub fn unit_shadow(sh: &mut Shape, feet: Vec2, across: f32) {
    let rx = across * SHADOW_SPREAD * 0.5;
    let ry = across * SHADOW_DEPTH * 0.5;
    // Sits just under the feet, the way the reference's shadow does.
    let c = Vec2 {
        x: feet.x,
        y: feet.y + ry * 0.6,
    };
    for (k, a) in [(1.0_f32, 0.45_f32), (0.68, 0.55)] {
        let path = Path::new().polygon(ellipse(c, rx * k, ry * k));
        *sh = std::mem::take(sh).fill_path_with(
            &path,
            FillRule::EvenOdd,
            shadow_color(GROUND_SHADOW * a),
        );
    }
}

pub fn terrain_color(kind: TerrainKind) -> (f32, f32, f32) {
    match kind {
        TerrainKind::Wall => (0.55, 0.55, 0.55),
        TerrainKind::Water => (0.30, 0.55, 0.82),
        TerrainKind::Ice => (0.87, 0.94, 0.98),
        TerrainKind::Mines => (0.376, 0.408, 0.275),
        TerrainKind::Banana => (0.98, 0.859, 0.102),
        TerrainKind::Barrel => (0.55, 0.40, 0.28),
        TerrainKind::Tree => (0.451, 0.741, 0.322),
    }
}

pub fn terrain_colors() -> [(TerrainKind, (f32, f32, f32)); 7] {
    [
        (TerrainKind::Wall, terrain_color(TerrainKind::Wall)),
        (TerrainKind::Water, terrain_color(TerrainKind::Water)),
        (TerrainKind::Ice, terrain_color(TerrainKind::Ice)),
        (TerrainKind::Mines, terrain_color(TerrainKind::Mines)),
        (TerrainKind::Banana, terrain_color(TerrainKind::Banana)),
        (TerrainKind::Barrel, terrain_color(TerrainKind::Barrel)),
        (TerrainKind::Tree, terrain_color(TerrainKind::Tree)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::backdrop::SKY_COLOR;

    fn luma(c: (f32, f32, f32)) -> f32 {
        0.299 * c.0 + 0.587 * c.1 + 0.114 * c.2
    }

    #[test]
    fn terrain_lookup_total() {
        assert_eq!(terrain_colors().len(), 7);
    }

    /// The ground mark has to read against the sky: black at `GROUND_SHADOW`, composited over
    /// the white field, is the floor under a body.
    #[test]
    fn the_ground_shadow_contrasts_with_the_sky() {
        let a = GROUND_SHADOW;
        let over_sky = (
            SKY_COLOR.0 * (1.0 - a),
            SKY_COLOR.1 * (1.0 - a),
            SKY_COLOR.2 * (1.0 - a),
        );
        let contrast = luma(SKY_COLOR) - luma(over_sky);
        assert!(
            contrast > 0.08,
            "the shadow only darkens the sky by {contrast:.3}"
        );
    }

    /// The ground is the reference's white, never a grey band: the horizon was an invention.
    #[test]
    fn the_ground_is_the_reference_white() {
        assert_eq!(GROUND_COLOR, (1.0, 1.0, 1.0));
        assert_eq!(GROUND_COLOR, SKY_COLOR);
    }
}
