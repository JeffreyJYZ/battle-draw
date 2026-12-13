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
/// Points around each shadow ellipse: its rings are small, so twenty keeps them smooth.
const SHADOW_PTS: usize = 20;

/// The soft contact shadow as concentric ellipses from the rim inward: each ring's scale of
/// the shadow's radii, and its alpha. The reference's shadow is a radial gradient (the unit
/// program's shadow quad, `(1 - smoothstep(0.5, 1.5, length(p))) * 0.3`), and a vector fill
/// only carries linear gradients, so a few rings stand in for it.
///
/// The alphas follow a linear ramp of cumulative darkness, `GROUND_SHADOW * i / 4` at each
/// ring's edge, each solved so it composites to its target over the rings before it. The stack
/// therefore keeps the shader's total darkness at the centre exactly:
/// `1 - (1 - 0.036)(1 - 0.0373444)(1 - 0.0387931)(1 - 0.0403587) = 0.144`.
pub const SHADOW_RINGS: [(f32, f32); 4] = [
    (1.0, 0.036),
    (0.85, 0.037_344_4),
    (0.7, 0.038_793_1),
    (0.55, 0.040_358_7),
];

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

/// The unit circle at [`SHADOW_PTS`] points, walked once: every ring is this scaled, so the
/// 80 trig calls a body used to pay per shadow run one time per process.
fn unit_ring() -> &'static [[f32; 2]; SHADOW_PTS] {
    static RING: std::sync::OnceLock<[[f32; 2]; SHADOW_PTS]> = std::sync::OnceLock::new();
    RING.get_or_init(|| {
        let mut out = [[0.0f32; 2]; SHADOW_PTS];
        for (i, p) in out.iter_mut().enumerate() {
            let a = i as f32 / SHADOW_PTS as f32 * std::f32::consts::TAU;
            *p = [a.cos(), a.sin()];
        }
        out
    })
}

/// Paint a body's contact shadow: a soft ellipse on the ground under `feet`, `across` points
/// wide (a unit's quad width). [`SHADOW_RINGS`] fills it from the faint rim inwards, so the
/// edge fades instead of ending on a hard line.
pub fn unit_shadow(sh: &mut Shape, feet: Vec2, across: f32) {
    let rx = across * SHADOW_SPREAD * 0.5;
    let ry = across * SHADOW_DEPTH * 0.5;
    // Sits just under the feet, the way the reference's shadow does.
    let c = Vec2 {
        x: feet.x,
        y: feet.y + ry * 0.6,
    };
    let ring = unit_ring();
    for &(k, a) in &SHADOW_RINGS {
        let (kx, ky) = (rx * k, ry * k);
        // A ring is a simple convex polygon, so its plain fill is the same region its even-odd
        // compound fill drew, with one point buffer instead of three.
        let pts: Vec<[f32; 2]> = ring
            .iter()
            .map(|p| [c.x + p[0] * kx, c.y + p[1] * ky])
            .collect();
        *sh = std::mem::take(sh).fill(pts, shadow_color(a));
    }
}

pub fn terrain_color(kind: TerrainKind) -> (f32, f32, f32) {
    match kind {
        TerrainKind::Wall => (0.55, 0.55, 0.55),
        TerrainKind::Water => (0.30, 0.55, 0.82),
        // Matches `terrain_ice::ICE_LAND`: darkened from the bundle's land tint so ice reads
        // on the white field (see `terrain_ice.rs`).
        TerrainKind::Ice => (0.74, 0.87, 0.94),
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

    /// The shadow is a bounded stack of rings whose composite at the centre is still the
    /// shader's 0.144: a soft edge must not darken or lighten the mark it stands for.
    #[test]
    fn the_shadow_is_a_bounded_stack_that_keeps_its_darkness() {
        assert!(
            (3..=4).contains(&SHADOW_RINGS.len()),
            "{} shadow fills is not a handful",
            SHADOW_RINGS.len()
        );
        let total = 1.0 - SHADOW_RINGS.iter().map(|&(_, a)| 1.0 - a).product::<f32>();
        assert!(
            (total - GROUND_SHADOW).abs() < 1e-6,
            "the stack composites to {total}, not {GROUND_SHADOW}"
        );
        for w in SHADOW_RINGS.windows(2) {
            assert!(w[1].0 < w[0].0, "a ring did not shrink inward");
            assert!(w[1].1 > w[0].1, "an inner ring is not darker");
        }
    }

    /// And the drawn shadow really is that stack: one translucent fill per ring, no more.
    #[test]
    fn a_unit_shadow_paints_one_fill_per_ring() {
        use rune::Shape;
        use rune::shape::Op;
        let mut sh = Shape::new();
        unit_shadow(&mut sh, Vec2 { x: 10.0, y: 20.0 }, 51.8);
        let fills = sh
            .ops
            .iter()
            .filter(|op| matches!(op, Op::Fill { .. }))
            .count();
        assert_eq!(
            fills,
            SHADOW_RINGS.len(),
            "the shadow painted {fills} fills"
        );
    }
}
