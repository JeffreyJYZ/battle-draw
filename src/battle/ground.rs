//! Ground band and terrain surface cues.

use crate::sim::terrain::TerrainKind;
use crate::ui::theme;

/// Ground band colour. Sampled #ffffff from screens (canvas is white).
pub const GROUND_COLOR: (f32, f32, f32) = (1.0, 1.0, 1.0);
/// Subtle edge between ground and sky. Sampled #e6e6e6 from screens/05-battle-drawing.png.
pub const GROUND_EDGE_COLOR: (f32, f32, f32) = (0.902, 0.902, 0.902);

pub fn ground_color() -> rune::Color {
    theme::color(GROUND_COLOR)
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
    #[test]
    fn terrain_lookup_total() {
        assert_eq!(terrain_colors().len(), 7);
    }
}
