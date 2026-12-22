//! Plague buboes overlay: the bundle's sickly branch (`c3e6031.pretty.js:22213`).
//!
//! The bundle paints buboes inside the body pass, masked by
//! `skin = 1 - smoothstep(0.14, 0.24, length(c - v_color.rgb))` (only texels still the
//! body's own colour) and blended `mix(acc.rgb, dark * acc.a, a)`. A vector shape has no
//! per-pixel colour to test, so this approximates the same mask structurally: every
//! buboe is clipped to the body fill's own outline (it can never reach the background or
//! cross the outline), and the buboe fills are inserted immediately after the body fill
//! (eyes, pupils, kit and ink rims paint over them afterwards, as the shader's later
//! parts do). The analytic edge ramp `clamp(0.5 - spot / aau)` is left to the fill's own
//! antialiasing. The remaining divergence is the mask's colour test itself: a buboe on a
//! body texel shaded away from `v_color` still draws here, where the shader would fade it.

use crate::types::Vec2;
use rune::Color;
use rune::shape::{FillRule, Op};

#[path = "sickly_mask.rs"]
mod mask;

const CELL: f32 = 0.62;
const SIDES: usize = 16;

pub fn overlay(
    shape: &mut rune::Shape,
    feet: Vec2,
    facing: f32,
    quad: f32,
    body: (f32, f32, f32),
    plague: bool,
) {
    if !plague {
        return;
    }
    let f = super::frame::Frame::new(feet, facing, quad);
    let r = f.body_radius();
    let dark = mix_color(body, (0.3, 0.12, 0.28));
    // The body fill is the paint the shader's sickly branch modifies; without one
    // there is no skin to put a buboe on. The shape holds every unit drawn so far,
    // so the body is the largest fill around this unit's expected centre.
    let centre = [feet.x, feet.y - super::frame::BODY_LIFT * r];
    let Some(at) = mask::body_op(shape, centre, 2.0 * r) else {
        return;
    };
    let rings = mask::rings_of(&shape.ops[at]);
    if rings.is_empty() {
        return;
    }
    let colour = Color {
        r: dark.0,
        g: dark.1,
        b: dark.2,
        a: 1.0,
    };
    let mut spots: Vec<Op> = Vec::new();
    // Grid covers the quad's body-radii extent.
    let xi = (-3.0 / CELL).floor() as i32 - 1;
    let xj = (3.0 / CELL).ceil() as i32 + 1;
    let yi = (-2.0 / CELL).floor() as i32 - 1;
    let yj = (2.0 / CELL).ceil() as i32 + 1;
    for cx in xi..=xj {
        for cy in yi..=yj {
            let cell = (cx as f32, cy as f32);
            let h = hash(cell);
            if h.1 <= 0.45 {
                continue;
            }
            let spot_pu = (
                (cell.0 + 0.25 + 0.5 * h.0) * CELL,
                (cell.1 + 0.25 + 0.5 * h.1) * CELL,
            );
            let spot_body = (spot_pu.0, spot_pu.1 - super::frame::BODY_LIFT);
            let at_pt = f.at(spot_body.0, spot_body.1);
            // Shrink to fit inside the skin rather than paint past its edge.
            let mut radius = (0.09 + 0.07 * h.0) * r;
            while radius > 0.02 && !mask::clears(&rings, at_pt, radius) {
                radius *= 0.75;
            }
            if !mask::clears(&rings, at_pt, radius) {
                continue;
            }
            let pts: Vec<[f32; 2]> = (0..SIDES)
                .map(|i| {
                    let a = std::f32::consts::TAU * i as f32 / SIDES as f32;
                    [at_pt[0] + a.cos() * radius, at_pt[1] + a.sin() * radius]
                })
                .collect();
            spots.push(Op::FillCompound {
                contours: vec![pts],
                rule: FillRule::EvenOdd,
                color: colour,
                anti_alias: true,
            });
        }
    }
    if spots.is_empty() {
        return;
    }
    let mut ops = std::mem::take(&mut shape.ops);
    ops.splice(at + 1..at + 1, spots);
    shape.ops = ops;
}

fn hash(cell: (f32, f32)) -> (f32, f32) {
    // 43758.545 is the shortest literal for the shader's 43758.5453 as f32:
    // both round to the same bits (0x472aee8c).
    let x = (cell.0 * 127.1 + cell.1 * 311.7).sin() * 43758.545;
    let y = (cell.0 * 269.5 + cell.1 * 183.3).sin() * 43758.545;
    (x - x.floor(), y - y.floor())
}

fn mix_color(a: (f32, f32, f32), b: (f32, f32, f32)) -> (f32, f32, f32) {
    // mix(brush*0.35, vec3(0.3,0.12,0.28), 0.55)
    let t = 0.55;
    (
        a.0 * 0.35 * (1.0 - t) + b.0 * t,
        a.1 * 0.35 * (1.0 - t) + b.1 * t,
        a.2 * 0.35 * (1.0 - t) + b.2 * t,
    )
}
