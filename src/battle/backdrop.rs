//! Sky and backdrop for the battle canvas. Flat treatment: the original has no parallax
//! (REPORT.md: "Camera/zoom: none (fixed full-screen)").
//!
//! There is no horizon: the reference battlefield is white edge to edge (see [`super::ground`]),
//! and a battle field is a plane the units stand anywhere on, so a horizon line would be an
//! invention. What separates ground from sky is the contact shadow under each body.

use crate::types::Vec2;
use crate::ui::theme;

/// Sky colour. Sampled #ffffff from screens/05-battle-drawing.png (canvas background).
pub const SKY_COLOR: (f32, f32, f32) = (1.0, 1.0, 1.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub offset: Vec2,
    pub scale: f32,
}

impl View {
    pub fn identity() -> Self {
        Self {
            offset: Vec2 { x: 0.0, y: 0.0 },
            scale: 1.0,
        }
    }
    pub fn world_to_screen(&self, p: Vec2) -> Vec2 {
        Vec2 {
            x: p.x * self.scale + self.offset.x,
            y: p.y * self.scale + self.offset.y,
        }
    }
    pub fn screen_to_world(&self, p: Vec2) -> Vec2 {
        Vec2 {
            x: (p.x - self.offset.x) / self.scale,
            y: (p.y - self.offset.y) / self.scale,
        }
    }
}

pub fn sky_color() -> rune::Color {
    theme::color(SKY_COLOR)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn view_roundtrip() {
        let v = View {
            offset: Vec2 { x: 12.0, y: -7.0 },
            scale: 2.5,
        };
        let w = Vec2 { x: 100.0, y: 200.0 };
        let s = v.world_to_screen(w);
        let w2 = v.screen_to_world(s);
        assert!((w2.x - w.x).abs() < 1e-4);
        assert!((w2.y - w.y).abs() < 1e-4);
    }
}
