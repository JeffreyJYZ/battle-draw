//! Category and team tints.

use rune::Color;

pub const OUTLINE: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 1.0,
};
pub const TEAM_RED: (f32, f32, f32) = (0.968, 0.267, 0.267);
pub const TEAM_BLUE: (f32, f32, f32) = (0.271, 0.502, 0.969);

pub const ARMY_TINT: (f32, f32, f32) = (0.4, 0.5, 0.8);
pub const ANIMALS_TINT: (f32, f32, f32) = (0.6, 0.5, 0.4);
pub const MYTHICAL_TINT: (f32, f32, f32) = (0.7, 0.4, 0.7);
pub const TERRAIN_TINT: (f32, f32, f32) = (0.5, 0.5, 0.5);
