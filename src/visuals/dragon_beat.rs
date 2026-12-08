//! The Dragon's wingbeat: the cycle `dragonBean` runs from `u_time`, resolved into one pose.
//!
//! The shader has a `DRAGON_FLAP`-second cycle, seeded per unit so dragons on the wing together
//! do not beat as one: `fract(u_time / DRAGON_FLAP + float((v_shape >> 13) & 31) * 0.37)`. The
//! downstroke is the first `DRAGON_DOWNSTROKE` of it (fast), the upstroke the rest (slower), and
//! from it come the wing's angle `beat`, its spread (folded `DRAGON_FOLD` on the way up) and the
//! body's lift (`:22213`).

use super::{
    DRAGON_DOWNSTROKE, DRAGON_FLAP, DRAGON_FOLD, DRAGON_LIFT, DRAGON_WING_DOWN, DRAGON_WING_UP,
    DragonPose, smoothstep,
};

/// The channels clamped to the shader's ranges, plus the beat the clock resolves from them.
#[derive(Clone, Copy)]
pub struct Leap {
    pub open: f32,
    pub flap: f32,
    pub jaws: f32,
    pub pitch: f32,
    /// The wing's spread after the upstroke's fold (`spread`, `:22213`).
    pub spread: f32,
    /// The wing's angle about its shoulder (`beat`, `:22213`).
    pub beat: f32,
    /// The body's lift from the downstroke (`g.y += flap * DRAGON_LIFT * (down - 0.5)`).
    pub lift: f32,
    /// `sin(tail * PI)`: how far the tail's sweep is out, taken once per pose.
    pub tswing: f32,
}

impl Leap {
    /// `at()`'s five channels as `dragonBean` reads them (`:22213`). `time` is the world clock and
    /// `seed` the unit's own, standing in for the shape hash the bundle seeds the beat with.
    pub fn new(p: DragonPose, time: f32, seed: f32) -> Leap {
        let open = p.wings.clamp(0.0, 1.0);
        let flap = p.flap.clamp(0.0, 1.0);
        let cycle = (time / DRAGON_FLAP + seed * 11.47).fract();
        let raw = if cycle < DRAGON_DOWNSTROKE {
            cycle / DRAGON_DOWNSTROKE
        } else {
            1.0 - (cycle - DRAGON_DOWNSTROKE) / (1.0 - DRAGON_DOWNSTROKE)
        };
        let down = smoothstep(0.0, 1.0, raw);
        let rising = if cycle < DRAGON_DOWNSTROKE {
            0.0
        } else {
            (std::f32::consts::PI * (cycle - DRAGON_DOWNSTROKE) / (1.0 - DRAGON_DOWNSTROKE)).sin()
        };
        let swing = p.tail.clamp(0.0, 1.0);
        Leap {
            open,
            flap,
            jaws: p.jaws.clamp(0.0, 1.0),
            pitch: p.head,
            spread: open * (1.0 - DRAGON_FOLD * flap * rising),
            beat: flap * (DRAGON_WING_UP + (DRAGON_WING_DOWN - DRAGON_WING_UP) * down),
            lift: flap * DRAGON_LIFT * (down - 0.5),
            tswing: (swing * std::f32::consts::PI).sin(),
        }
    }
}
