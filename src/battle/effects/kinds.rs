//! The effect entry types: what one particle, trail sample, mark or pop is.

/// The puffs the sim's terrain models, plus the explosion puff.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Puff {
    /// Unit spawn dust.
    #[default]
    Dust,
    /// Water splash.
    Splash,
    /// Ice frost puff (approximated).
    Frost,
    /// Barrel/mine blast.
    Smoke,
}

/// One particle. `age`/`ttl` in seconds; position and velocity in canvas px.
#[derive(Clone, Copy, Debug, Default)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub ttl: f32,
    pub size: f32,
    pub kind: Puff,
}

/// A trail sample: where a projectile was, and how old the sample is.
#[derive(Clone, Copy, Debug, Default)]
pub struct TrailSample {
    pub x: f32,
    pub y: f32,
    pub age: f32,
    pub ttl: f32,
    /// 0 for an arrow-like shot, 1 for a bullet-like one: picks the streak colour.
    pub kind: u8,
}

/// A mark where a projectile stopped being in flight.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mark {
    pub x: f32,
    pub y: f32,
    pub age: f32,
    pub ttl: f32,
    pub kind: u8,
}

/// A dying unit's short scale/fade.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pop {
    pub x: f32,
    pub y: f32,
    pub facing: f32,
    pub scale: f32,
    pub brush: u32,
    pub team: u8,
    pub age: f32,
    pub ttl: f32,
}
