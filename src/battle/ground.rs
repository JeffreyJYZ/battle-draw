//! Ground plane and the mark that makes it read as a floor.
//!
//! Measured from `screens/05-battle-drawing.png` and `06-team-battle.png`: the battlefield is
//! pure white edge to edge. Every row of the field area outside the ink samples
//! `255,255,255` (the whole image is 98.3% `#ffffff`), so the reference has no horizon band and
//! no ground-edge line: its floor reads from the soft contact shadow under each body. That
//! shadow is black over white, and its darkest plateau samples `rgb(177,177,177)` under a
//! standing Soldier: an alpha of `(255 - 177)/255 = 0.306`, the shader's 0.3 within two 8-bit
//! steps. The wall shader's `SHADOW` 0.144 (`c3e6031.pretty.js:22228`) is a different mark and
//! must not be used as the unit shadow's centre.
//!
//! So the ground is the canvas itself, and the only thing drawn for it is a shadow.

use crate::sim::terrain::TerrainKind;
use crate::types::Vec2;
use crate::ui::theme;
use rune::Shape;

/// Ground colour: the reference field is the white canvas (sampled #ffffff).
pub const GROUND_COLOR: (f32, f32, f32) = (1.0, 1.0, 1.0);
/// The wall shader's `SHADOW` (`walls.frag`, `c3e6031.pretty.js:22228`). This is the wall's
/// ground mark, not the unit contact shadow; the two were once conflated.
pub const GROUND_SHADOW: f32 = 0.144;
/// The unit contact shadow's rendered centre. `05-battle-drawing.png` samples `rgb 177` on the
/// white field under a standing Soldier: `(255 - 177)/255 = 0.306`, which is the shader's
/// `(1 - smoothstep(0.5, 1.5, |p|)) * 0.3` at its plateau, within two 8-bit steps.
pub const CONTACT_CENTER_ALPHA: f32 = 0.3;
/// A unit's contact shadow across, over its quad width. `05-battle-drawing.png`'s standing
/// Soldier (radius 8.63, quad 6 radii = 51.8 px) spans 28 px, x=603..630 at y=408, so the
/// spread is 28/51.8 = 0.54. The old 0.97 drew a 51 px shadow at the same radius.
pub const SHADOW_SPREAD: f32 = 0.54;
/// The same shadow's depth, over the quad width: 5 px at radius 8.63 in both the reference
/// (y=408..412) and ours (y=486..490), so this is unchanged.
pub const SHADOW_DEPTH: f32 = 0.13;
/// Points around each shadow ellipse: its rings are small, so twenty keeps them smooth.
const SHADOW_PTS: usize = 20;

/// The soft contact shadow as concentric ellipses from the rim inward: each ring's scale of
/// the shadow's radii, and its alpha. The reference's shadow is a radial gradient (the unit
/// program's shadow quad, `(1 - smoothstep(0.5, 1.5, length(p))) * 0.3`), and a vector fill
/// only carries linear gradients, so a few rings stand in for it.
///
/// The alphas follow a linear ramp of cumulative darkness, `CONTACT_CENTER_ALPHA * i / 4` at
/// each ring's edge, each solved so it composites to its target over the rings before it:
/// `a_i = 1 - (1 - c_i)/(1 - c_(i-1))`, `c_i = 0.3*i/4`. The stack therefore keeps the
/// reference's rendered centre darkness exactly:
/// `1 - (1-0.075)(1-0.0810811)(1-0.0882353)(1-0.0967742) = 0.3`.
pub const SHADOW_RINGS: [(f32, f32); 4] = [
    (1.0, 0.075),
    (0.85, 0.081_081_1),
    (0.7, 0.088_235_3),
    (0.55, 0.096_774_2),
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
#[path = "contact_shadow_tests.rs"]
mod contact_shadow_tests;
