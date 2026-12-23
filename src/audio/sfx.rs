//! The ring's public entry vocabulary: one variant per reference event this
//! port can queue.
//!
//! It is a bridge into the bundle's full event table (`catalog::Event`), not one
//! per unit type. Each maps onto the preset group `catalog` and `route` choose
//! for its reference case (`c3e6031.pretty.js:7452-7698`).

/// The sounds this port's ring can carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sfx {
    /// Melee strike: `Strike` (`:7560-7619`), brush-specific.
    MeleeHit,
    /// `Death` (`:7634-7661`), brush-specific.
    Death,
    /// `Shot` -> `shot-rifle` (`:7453-7454`), except a Sniper's `shot-sniper`.
    Launch,
    /// `Throw` (`c3:5080`, `:21441`): a Grenadier's launch and a Giant's thrown
    /// body. The Grenadier arm names `grenade-pin` beside `throw` (`:7529-7533`).
    Throw,
    /// `Bow` (`:7463-7464`): an Archer's own shot, `bow` rather than `shot-rifle`
    /// (`:22398`). Distinct preset so a bow never plays the rifle row.
    Bow,
    /// `BowDraw` (`:7463-7464`): the bow being drawn, emitted when the draw
    /// timer is armed (`c3:22414-22415`). Same Arrow preset as `Bow`.
    BowDraw,
    /// `Ricochet` (`:7459-7462`): a shot turned by a shield, a wall or a solid.
    Ricochet,
    /// `Bounce` (`c3:7497-7498`): a lobbed grenade's wall or ground rebound,
    /// `grenade-bounce` with gain `0.25 + 0.75 * min(1, n)`.
    Bounce,
    /// `Block` (`c3:3899`): a shield-facing arrow hit. Its named voice has an
    /// empty sample bank, so it routes silent (`route.rs`).
    Block,
    /// `ArrowHit` (`:7525-7528`): an arrow landing on a body, prop or ground.
    ArrowHit,
    /// `BulletHit` (`:7455-7458`): a bullet striking a body, `bullet-hit`.
    Impact,
    /// Placement: `place-soldier` and its siblings (`:7306-7312`), rate `0.92 + 0.16r` (`:8111`).
    #[allow(dead_code)] // no sim path emits it yet; kept for the reference's event set
    Spawn,
    /// `ui`, rate `1 + 0.12 * (2r - 1)` (`:8121-8136`).
    UiClick,
    /// `win`, gain 1, rate 1 (`:8118-8120`).
    Victory,
    /// Footstep, outside the switch (`:8375-8497`), brush-specific.
    Step,
    /// `Charge` (`:7516-7524`): `gator-hiss`, or a Roman charge at `n >= 3`.
    Charge,
    /// `Ignite` (`:7542-7549`): the empty `ignite` plus `scream` or `boar-hit`.
    Ignite,
    /// `Trample` (`:7622-7632`), brush-specific.
    Trample,
    /// `ChestBeat` (`:7516-7524` family): the Ape's chest beat and its perch
    /// leap call. Bridged 2026-12-23 so the already-routed event is audible.
    ChestBeat,
    /// `Hurt` (`:7499-7515`), brush-specific.
    Hurt,
    /// `Flame` (`:7536-7541`): audible only for a Dragon.
    Flame,
    /// `Hop` (`:7491-7494`): a Slime only.
    Hop,
    /// `HatOff` (`:7567`): a blast knocks a hat loose (`c3:11291`). Routed to
    /// the same Arrow preset as `ArrowHit`; bridged 2026-12-16 for the hat arm.
    HatOff,
    /// `Cough` (`:7489-7490`): the people set only.
    Cough,
    /// `Raise` (`:7556-7557`): a Necromancer's wind-up over a corpse.
    Raise,
    /// `Teleport` (`:7558-7559`): a Necromancer's hop landing.
    Teleport,
    /// A body landing on dry ground (`_t`, `:11362-11374`): `land`.
    Land,
    /// An aquatic body landing out of water (`:11362-11367`): `flop`.
    Flop,
    /// A body landing in water (`:11361-11369`): `splash`.
    Splash,
    /// Steam off a hot body in water (`:868`), the water pass's hiss.
    Steam,
    /// `Split` (`:7683-7684`): a Slime dividing, `slime-split` (`:19023-19029`).
    Split,
    /// `WaterShock` (`:7467-7482`): a bolt discharging through a pond, the
    /// reference's `lightning-water` burst (`:19497-19531`).
    WaterShock,
    /// `Explosion` (`:7534`): one blast applier event for every explosive
    /// (`c3:11120`). Bridged 2026-12-16 so barrel, mine and grenade blasts
    /// reach the existing `Event::Explosion` preset.
    Explosion,
    /// `MineArm` (`:20085`): a mine's 0.4 s arm fuse started, at magnitude 1.
    /// Bridged 2026-12-16 so the arm has an audible warning before detonation.
    MineArm,
    /// `Slip` (`c3:7679-7680`): a body slipping on a dry peel, named `slip`
    /// (`c3:7220`, `v(0.25, 2, 5, 0.1)`) at magnitude 1 (`c3:94`). Bridged
    /// 2026-12-18 so the already-routed event is audible.
    Slip,
    /// `IceCrack` (`c3:6529-6538`): one crack mark at the first cracked cell's
    /// centre, magnitude 2 when its hp is at or below 0.4 else 1. Bridged
    /// 2026-12-18 so the already-routed event is audible.
    IceCrack,
    /// `IceBreak` (`c3:6540-6560`): one break at the broken cells' centroid,
    /// magnitude `min(3, n/4)` where `n` is the broken count. Bridged
    /// 2026-12-18 so the already-routed event is audible.
    IceBreak,
}
