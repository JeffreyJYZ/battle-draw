//! The reference's event vocabulary and its mapping onto presets.
//!
//! The bundle's sound switch (`c3e6031.pretty.js:7452-7698`) turns one simulation event
//! into zero or more named voices; this table keeps the event identity and `route`
//! collapses the voices into the [`Preset`] groups of `presets`. Four cases are
//! silent in the reference because every sound they name has an empty sample bank
//! (`:7931` fetches the index; `AUDIO.md` lists the empty entries), and
//! brush-conditional cases are routed per source by `route` from the ring's `who`.

use super::Sfx;

/// One simulation event the reference routes. The first 42 are the switch's cases, in
/// its order (`:7452-7698`); the rest are played outside it.
// A vocabulary wider than what the sim wires today: the ring only emits a subset.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Event {
    Shot,
    BulletHit,
    Ricochet,
    Bow,
    BowDraw,
    WaterShock,
    Steam,
    IceCrack,
    IceBreak,
    Cough,
    Hop,
    HatOff,
    Bounce,
    Hurt,
    Charge,
    ArrowHit,
    Throw,
    Explosion,
    Flame,
    Ignite,
    Lightning,
    Spell,
    Curse,
    Raise,
    Teleport,
    Strike,
    Block,
    Trample,
    Death,
    Splash,
    ChestBeat,
    TreeFall,
    TreeUproot,
    Slip,
    Tongue,
    Split,
    MineArm,
    Flop,
    Land,
    Roar,
    Descend,
    Flap,
    /// Placement chime, outside the switch (`:8053-8116`).
    Place,
    /// Menu click (`:8121-8136`).
    Ui,
    /// Victory fanfare (`:8118-8120`).
    Win,
    /// Footstep, outside the switch (`:8375-8497`).
    Step,
}

/// Every event, in discriminant order; a test pins the order.
#[cfg(test)]
#[rustfmt::skip] // A table: grouping by case keeps it readable, one arm per line does not.
pub(super) const ALL: [Event; 46] = [
    Event::Shot, Event::BulletHit, Event::Ricochet, Event::Bow, Event::BowDraw,
    Event::WaterShock, Event::Steam, Event::IceCrack, Event::IceBreak, Event::Cough,
    Event::Hop, Event::HatOff, Event::Bounce, Event::Hurt, Event::Charge, Event::ArrowHit,
    Event::Throw, Event::Explosion, Event::Flame, Event::Ignite, Event::Lightning,
    Event::Spell, Event::Curse, Event::Raise, Event::Teleport, Event::Strike, Event::Block,
    Event::Trample, Event::Death, Event::Splash, Event::ChestBeat, Event::TreeFall,
    Event::TreeUproot, Event::Slip, Event::Tongue, Event::Split, Event::MineArm,
    Event::Flop, Event::Land, Event::Roar, Event::Descend, Event::Flap, Event::Place,
    Event::Ui, Event::Win, Event::Step,
];

/// Events whose every reference voice is empty in the bank: silent for every source.
/// A test pins [`Event::route`] to this list.
#[cfg(test)]
pub(super) const ALWAYS_SILENT: [Event; 4] =
    [Event::Block, Event::Curse, Event::TreeFall, Event::Flap];

impl Sfx {
    /// Which reference event this ring entry stands for.
    pub(super) fn event(self) -> Event {
        match self {
            Sfx::MeleeHit => Event::Strike,
            Sfx::Death => Event::Death,
            Sfx::Launch => Event::Shot,
            Sfx::Throw => Event::Throw,
            Sfx::Bow => Event::Bow,
            Sfx::BowDraw => Event::BowDraw,
            Sfx::Ricochet => Event::Ricochet,
            Sfx::Bounce => Event::Bounce,
            Sfx::Block => Event::Block,
            Sfx::ArrowHit => Event::ArrowHit,
            Sfx::Impact => Event::BulletHit,
            Sfx::Spawn => Event::Place,
            Sfx::UiClick => Event::Ui,
            Sfx::Victory => Event::Win,
            Sfx::Step => Event::Step,
            Sfx::Charge => Event::Charge,
            Sfx::Ignite => Event::Ignite,
            Sfx::Trample => Event::Trample,
            Sfx::ChestBeat => Event::ChestBeat,
            Sfx::Hurt => Event::Hurt,
            Sfx::Flame => Event::Flame,
            Sfx::Hop => Event::Hop,
            Sfx::HatOff => Event::HatOff,
            Sfx::Cough => Event::Cough,
            Sfx::Raise => Event::Raise,
            Sfx::Teleport => Event::Teleport,
            Sfx::Land => Event::Land,
            Sfx::Flop => Event::Flop,
            Sfx::Splash => Event::Splash,
            Sfx::Steam => Event::Steam,
            Sfx::Split => Event::Split,
            Sfx::WaterShock => Event::WaterShock,
            Sfx::Explosion => Event::Explosion,
            Sfx::MineArm => Event::MineArm,
            Sfx::Slip => Event::Slip,
            Sfx::IceCrack => Event::IceCrack,
            Sfx::IceBreak => Event::IceBreak,
        }
    }
}
