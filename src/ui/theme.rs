//! Named constants for the battle-draw look. Every magic number lives here.

use rune::Color;

// Canvas / window
pub const CANVAS_W: f32 = 1280.0;
pub const CANVAS_H: f32 = 720.0;
pub const BG_COLOR: (f32, f32, f32) = (0.06, 0.07, 0.10);
pub const GRID_COLOR: (f32, f32, f32) = (0.12, 0.13, 0.18);
pub const GRID_SPACING: f32 = 40.0;

// Panel
pub const PANEL_W: f32 = 220.0;
pub const PANEL_PADDING: f32 = 12.0;
pub const BRUSH_CHIP: f32 = 28.0;
pub const BRUSH_GAP: f32 = 6.0;

// Brush
pub const DEFAULT_BRUSH_SIZE: f32 = 12.0;
pub const MIN_BRUSH_SIZE: f32 = 4.0;
pub const MAX_BRUSH_SIZE: f32 = 60.0;
pub const BRUSH_SCROLL_STEP: f32 = 2.0;

// Typography
pub const TITLE_SIZE: f32 = 24.0;
pub const LABEL_SIZE: f32 = 11.0;
pub const BUTTON_SIZE: f32 = 13.0;

// Start button
pub const START_BTN_H: f32 = 44.0;

pub fn color(rgb: (f32, f32, f32)) -> Color {
    Color {
        r: rgb.0,
        g: rgb.1,
        b: rgb.2,
        a: 1.0,
    }
}

pub fn color_a(rgb: (f32, f32, f32), a: f32) -> Color {
    Color {
        r: rgb.0,
        g: rgb.1,
        b: rgb.2,
        a,
    }
}
