//! The effect entry types: what one particle or ghost is.

/// A puff kind, restricted to the kinds this sim can actually emit.
///
/// The bundle's kind table has ten entries - `Smoke Dust Spray Goo RotGoo Spark Splash Steam
/// Trail Leaf` (`c3e6031.pretty.js:11753-11762`) - and one 1024-slot ring holds them all
/// (`:11764-11785`). Four of those ten are drawn by this app: landing dust, water and blast
/// splash, steam, and a projectile's smoke trail. The rest need systems this sim does not
/// model, so they are absent rather than dead variants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Puff {
    /// Landing dust.
    #[default]
    Dust,
    /// Water splash and the blast ring's splash.
    Splash,
    /// Steam off something hot, thawing or burning.
    Steam,
    /// A projectile's smoke trail, drawn along its angle.
    Trail,
    /// Wall-ricochet exit spray (c3e6031.pretty.js:6410-6420, :27034-27041).
    Spark,
    /// The Ninja's smoke (`c3e6031.pretty.js:22936-22945`): the bundle's
    /// `Smoke` kind, drawn by its generic arm (`:27053-27077`).
    Smoke,
}

impl Puff {
    /// Every kind this app models, for the set test.
    #[cfg(test)]
    pub const ALL: [Puff; 6] = [
        Puff::Dust,
        Puff::Splash,
        Puff::Steam,
        Puff::Trail,
        Puff::Spark,
        Puff::Smoke,
    ];

    /// How long one of this kind is drawn for, in seconds.
    ///
    /// Extracted from the draw pass's own divisors: dust divides by `0.55` (`:27010`), splash
    /// and steam by `0.35` and `0.7` (`:27041`), and a trail by `1.4` (`:27019`).
    pub fn life(self) -> f32 {
        match self {
            Puff::Dust => 0.55,
            Puff::Splash => 0.35,
            Puff::Steam => 0.7,
            Puff::Trail => 1.4,
            Puff::Spark => 0.22,
            // The generic smoke arm keeps an entry while `0 <= age <= 1.1`
            // (`c3e6031.pretty.js:27053`).
            Puff::Smoke => 1.1,
        }
    }

    /// The kind's colour, from the bundle's palette (`:25198-25207`): `pn` dust, `cn` splash,
    /// `ln` steam, `on` trail. Alpha is the base the per-kind factor multiplies.
    pub fn rgba(self) -> (f32, f32, f32, f32) {
        let (r, g, b, a) = match self {
            Puff::Dust => (206u8, 194u8, 172u8, 220u8),
            Puff::Splash => (214u8, 236u8, 252u8, 235u8),
            Puff::Steam => (246u8, 247u8, 250u8, 210u8),
            Puff::Trail => (208u8, 209u8, 215u8, 60u8),
            Puff::Spark => (255u8, 214u8, 90u8, 255u8),
            // `sn` (`:25198`), the colour the generic smoke arm pushes.
            Puff::Smoke => (214u8, 214u8, 218u8, 215u8),
        };
        (
            f32::from(r) / 255.0,
            f32::from(g) / 255.0,
            f32::from(b) / 255.0,
            f32::from(a) / 255.0,
        )
    }
}

/// One puff entry. `x`/`y` is the *anchor* the sub-puffs are computed from, `angle` the flight
/// direction the bundle stores (`:11787-11800`), `size` its size in px (`:27224`, `:27108`),
/// and `seed` the ring slot the draw pass hashes for its jitter (`:27847`). No velocity is
/// stored: the bundle recomputes every position from `age` (`:27010-27026`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub size: f32,
    pub age: f32,
    pub ttl: f32,
    pub kind: Puff,
    pub seed: u32,
}

/// A dying unit's ghost, drawn where it fell.
///
/// The bundle's corpse is a ghost sprite (`v_shape == 16`, `:22209`); its body draws while
/// `h < 1.1` with the `0.75`/`0.35` fade (`:27206`, `:27634-27636`), and the ghost rises from
/// `0.35 s` for `1.2 s` (`:27198-27246`). `scale` is the dead unit's diameter in px; `phase`
/// is the ghost slot the bundle's sway phase uses (`:27225`); `brush` is its shape id, which
/// picks the corpse's own silhouette, its hat and whether it topples as a beast.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pop {
    pub x: f32,
    pub y: f32,
    pub facing: f32,
    pub scale: f32,
    /// The dead unit's own `look.color`, the colour it drew in while alive: body and ghost are
    /// both painted with it (`c3e6031.pretty.js:27238`, `:27680`), never a team tint.
    pub color: (f32, f32, f32),
    pub phase: f32,
    pub age: f32,
    pub ttl: f32,
    /// The dead unit's brush: its silhouette, its headgear and its fall.
    pub brush: u32,
    /// Whether it died alight, one of the two corpse states that strip a hat (`:11070`).
    pub burning: bool,
    /// Whether a blast knocked the hat off before death (`Unit::hatless`, `:11290`): the
    /// second corpse state that strips a hat. Re-recorded 2026-12-16.
    pub hatless: bool,
    /// The remaining meat fraction `H` of `c3e6031.pretty.js:27633-27636`, refreshed from the
    /// corpse each frame; it scales the falling body's alpha by `(0.3 + 0.7*H)`.
    pub meat: f32,
    /// The sim slot whose corpse this is, so the meat can be refreshed as haulers feed. `None`
    /// for an effect pushed by a test with no corpse behind it.
    pub corpse: Option<usize>,
}
