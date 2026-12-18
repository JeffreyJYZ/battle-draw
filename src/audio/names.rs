//! Per-name gates and rows: `perSecond`, `burst` and `always` are properties of a
//! reference sound NAME (`c3e6031.pretty.js:7205-7356`), never of the preset group
//! a name collapses into. A preset is a group, so a flag kept on it would leak to
//! every member: `raise` and `teleport` are not `burst`, and `gator-hiss` is not
//! `always`, though they share a preset with names that are.

use super::catalog::Event;
use super::presets::Preset;
use super::voice::Voice;

/// The extracted half of a sound row (`v()`, `:7194-7204`): what the mixer reads
/// per voice. The waveform stays per preset, since clips are synthesised from
/// [`super::presets::PRESETS`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Row {
    pub(super) volume: f32,
    pub(super) priority: u8,
    pub(super) max_window: u8,
    pub(super) jitter: f32,
}

/// The reference name a layer counts under in the 0.1 s start limiter
/// (`:7704-7721`, `:8238-8240`). The bundle's limiter map is keyed by sound
/// NAME, never by the sample group a name collapses into, so two names sharing
/// a [`Preset`] never share a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Key {
    /// An arm named this reference sound, so its own name is the key.
    Voice(Voice),
    /// An arm routed straight to a preset: this port does not model the names
    /// it plays, so the event arm that names them is the finest identity left.
    Event(Event),
    /// A route that itself picks among sounds (`step`): the preset family is
    /// the only identity left.
    Preset(Preset),
}

/// One name's gate: its `perSecond` budget, its frame-cap exemptions, and the row
/// of its own when the reference gives it values its preset's representative lacks.
pub(super) struct Gate {
    /// `perSecond` (`:7225-7280`), `None` for a name without a budget.
    pub(super) per_second: Option<f32>,
    /// `burst` (`:7242`): skips the 8-per-frame cap and recent-start thinning.
    pub(super) burst: bool,
    /// `always` (`:7250-7251`): skips the 8-per-frame cap only.
    pub(super) always: bool,
    /// The name's own row (`v()`, `:7194-7204`). Required: a gated name must
    /// supply one, so it can never fall back to its preset's representative and
    /// leave `cough` 8.7 dB quiet or `gator-hiss` 10.5 dB loud.
    pub(super) row: Row,
}

/// Gate rows in [`Id`] order.
pub(super) const COUNT: usize = 41;

/// Every name that carries a gate, one variant each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Id {
    Steam,
    SlimeHop,
    SlimeSplit,
    GiantHit,
    Cough,
    GatorHiss,
    PiranhaBite,
    Splash,
    LightningWater,
    RomanCharge,
    RomanChargeCrowd,
    ShotSniper,
    GrenadeBounce,
    Raise,
    Teleport,
    BulletHit,
    BoarHit,
    RatBite,
    CheetahHit,
    ZombieBite,
    Spear,
    CheetahBite,
    SnakeBite,
    SnakeSnap,
    Club,
    ApeSmash,
    Gorilla,
    Gator,
    Boar,
    Horse,
    Zombie,
    Rat,
    Flop,
    ArrowHit,
    HatOff,
    HitSolid,
    GrenadePin,
    Throw,
    Slip,
    IceCrack,
    IceBreak,
}

/// The gated names' own rows. A gated name always reads its own row, never its
/// preset's representative: the preset is a perceptual group whose row belongs
/// to its loudest member, and several gated names differ from it by 6 to 10.5 dB
/// (`cough` against Voice, `gator-hiss` against Roar). Field order is [`Row`]'s;
/// the comments quote the bundle's `v(volume, max, priority, jitter)` (`:7194-7204`).
#[derive(Clone, Copy)]
struct Rows;

impl Rows {
    const STEAM: Row = Row {
        volume: 0.15,
        priority: 2,
        max_window: 2,
        jitter: 0.12,
    };
    const SLIME_HOP: Row = Row {
        volume: 0.15,
        priority: 1,
        max_window: 2,
        jitter: 0.12,
    };
    const SLIME_SPLIT: Row = Row {
        volume: 0.2,
        priority: 4,
        max_window: 2,
        jitter: 0.1,
    };
    const GIANT_HIT: Row = Row {
        volume: 0.25,
        priority: 5,
        max_window: 1,
        jitter: 0.06,
    };
    const COUGH: Row = Row {
        volume: 0.15,
        priority: 2,
        max_window: 2,
        jitter: 0.1,
    };
    const GATOR_HISS: Row = Row {
        volume: 0.15,
        priority: 6,
        max_window: 1,
        jitter: 0.06,
    };
    const PIRANHA_BITE: Row = Row {
        volume: 0.15,
        priority: 3,
        max_window: 1,
        jitter: 0.15,
    };
    const SPLASH: Row = Row {
        volume: 0.22,
        priority: 1,
        max_window: 2,
        jitter: 0.15,
    };
    /// `lightning-water` (`:7239-7243`): `from: "lightning"` picks the bank; the
    /// `burst` flag is in its gate.
    const LIGHTNING_WATER: Row = Row {
        volume: 0.2,
        priority: 7,
        max_window: 12,
        jitter: 0.15,
    };
    const ROMAN_CHARGE: Row = Row {
        volume: 0.3,
        priority: 8,
        max_window: 1,
        jitter: 0.04,
    };
    const ROMAN_CHARGE_CROWD: Row = Row {
        volume: 0.26,
        priority: 8,
        max_window: 1,
        jitter: 0.04,
    };
    /// `shot-sniper` (`:7207`): `v(0.35, 1, 6, 0.05)` in the bundle's
    /// `volume / max / priority / jitter` order, its own row instead of the Shot
    /// preset's rifle representative (`:7206`). No budget or exemption.
    const SHOT_SNIPER: Row = Row {
        volume: 0.35,
        priority: 6,
        max_window: 1,
        jitter: 0.05,
    };
    /// `grenade-bounce` (`c3:7224`): `v(0.1215, 2, 2, 0.1)`, no budget (`:7498`).
    const GRENADE_BOUNCE: Row = Row {
        volume: 0.1215,
        priority: 2,
        max_window: 2,
        jitter: 0.1,
    };
    /// `raise` (`c3:7217`): `v(0.25, 1, 7, 0.04)`, no budget (`:7557`).
    const RAISE: Row = Row {
        volume: 0.25,
        priority: 7,
        max_window: 1,
        jitter: 0.04,
    };
    /// `teleport` (`c3:7218`): `v(0.3, 2, 6, 0.08)`, no budget (`:7559`).
    const TELEPORT: Row = Row {
        volume: 0.3,
        priority: 6,
        max_window: 2,
        jitter: 0.08,
    };
    /// `bullet-hit` (`c3:7208`): `v(0.3, 2, 4)`; jitter 0.08 is `v()`'s default
    /// (`:7198-7200`). The non-prop body names it at `:7458`; no budget.
    const BULLET_HIT: Row = Row {
        volume: 0.3,
        priority: 4,
        max_window: 2,
        jitter: 0.08,
    };
    /// `boar-hit` (`c3:7230`): `v(0.2, 2, 3, 0.08)`, no budget; named in Hurt
    /// (`:7511`) and Ignite (`:7548`).
    const BOAR_HIT: Row = Row {
        volume: 0.2,
        priority: 3,
        max_window: 2,
        jitter: 0.08,
    };
    /// `rat-bite` (`c3:7278`): `v(0.14, 2, 2, 0.12)`, no budget; named in the
    /// Rat's Strike arm (`:7594`).
    const RAT_BITE: Row = Row {
        volume: 0.14,
        priority: 2,
        max_window: 2,
        jitter: 0.12,
    };
    /// `cheetah-hit` (`c3:7231`): `v(0.2, 2, 3, 0.08)`, no budget; named in Hurt
    /// (`c3:7510`).
    const CHEETAH_HIT: Row = Row {
        volume: 0.2,
        priority: 3,
        max_window: 2,
        jitter: 0.08,
    };
    /// `zombie-bite` (`c3:7249`): `v(0.17, 2, 3, 0.08)`, no budget; named for an
    /// undead Zombie or person in Strike (`c3:7563-7564`).
    const ZOMBIE_BITE: Row = Row {
        volume: 0.17,
        priority: 3,
        max_window: 2,
        jitter: 0.08,
    };
    /// `spear` (`c3:7248`): `v(0.187, 2, 3, 0.08)`, no budget; named for Roman,
    /// Cavalry and Ninja strikes (`c3:7566-7572`).
    const SPEAR: Row = Row {
        volume: 0.187,
        priority: 3,
        max_window: 2,
        jitter: 0.08,
    };
    /// `cheetah-bite` (`c3:7274`): `v(0.25, 2, 5, 0.08)`, no budget; named in a Cheetah's Strike (`:7574`).
    const CHEETAH_BITE: Row = Row {
        volume: 0.25,
        priority: 5,
        max_window: 2,
        jitter: 0.08,
    };
    /// `snake-bite` (`c3:7275`): `v(0.154, 2, 4, 0.1)`, no budget; named at `:7607`.
    const SNAKE_BITE: Row = Row {
        volume: 0.154,
        priority: 4,
        max_window: 2,
        jitter: 0.1,
    };
    /// `snake-snap` (`c3:7276`): `v(0.27, 2, 4, 0.12)`, no budget; named at `:7608`.
    const SNAKE_SNAP: Row = Row {
        volume: 0.27,
        priority: 4,
        max_window: 2,
        jitter: 0.12,
    };
    /// `club` (`c3:7266`): `v(0.3, 1, 4)`, jitter 0.08 is `v()`'s default; named at `:7578`.
    const CLUB: Row = Row {
        volume: 0.3,
        priority: 4,
        max_window: 1,
        jitter: 0.08,
    };
    /// `ape-smash` (`c3:7268`): `v(0.35, 1, 6, 0.08)`, no budget; named at `:7577` and `:7583`.
    const APE_SMASH: Row = Row {
        volume: 0.35,
        priority: 6,
        max_window: 1,
        jitter: 0.08,
    };
    /// `gorilla` (`c3:7285`): `v(0.35, 1, 5, 0.06)`, no budget; named at `:7584` and `:7646`.
    const GORILLA: Row = Row {
        volume: 0.35,
        priority: 5,
        max_window: 1,
        jitter: 0.06,
    };
    /// `gator` (`c3:7286`): `v(0.3, 1, 4, 0.05)`, no budget; named at `:7601` and `:7652`.
    const GATOR: Row = Row {
        volume: 0.3,
        priority: 4,
        max_window: 1,
        jitter: 0.05,
    };
    /// `boar` (`c3:7287`): `v(0.28, 1, 4, 0.1)`, no budget; named at `:7590`, `:7627` and `:7644`.
    const BOAR: Row = Row {
        volume: 0.28,
        priority: 4,
        max_window: 1,
        jitter: 0.1,
    };
    /// `horse` (`c3:7289`): `v(0.25, 1, 3, 0.06)`, no budget; named at `:7630` and `:7650`.
    const HORSE: Row = Row {
        volume: 0.25,
        priority: 3,
        max_window: 1,
        jitter: 0.06,
    };
    /// `zombie` (`c3:7290`): `v(0.2, 1, 2, 0.1)`, no budget; named at `:7562` and `:7660`.
    const ZOMBIE: Row = Row {
        volume: 0.2,
        priority: 2,
        max_window: 1,
        jitter: 0.1,
    };
    /// `rat` (`c3:7293`): `v(0.15, 1, 1, 0.12)`, no budget; named in the Rat's Strike arm (`:7594`).
    const RAT: Row = Row {
        volume: 0.15,
        priority: 1,
        max_window: 1,
        jitter: 0.12,
    };
    /// `flop` (`c3:7283`): `v(0.18,1,1,0.15)`, no budget; named at `:7688`.
    const FLOP: Row = Row {
        volume: 0.18,
        priority: 1,
        max_window: 1,
        jitter: 0.15,
    };
    /// `arrow-hit` (`c3:7213`): `v(0.16,2,2,0.12)`, no budget; named at `:7528`.
    const ARROW_HIT: Row = Row {
        volume: 0.16,
        priority: 2,
        max_window: 2,
        jitter: 0.12,
    };
    /// `hat-off` (`c3:7233`): `v(0.22,2,4,0.15)`, no budget; named at `:7496`.
    const HAT_OFF: Row = Row {
        volume: 0.22,
        priority: 4,
        max_window: 2,
        jitter: 0.15,
    };
    /// `hit-solid` (`c3:7210`): `v(0.15,2,2,0.12)`, no budget; only the
    /// `e < 0` Ricochet arm (`:7461`) is live.
    const HIT_SOLID: Row = Row {
        volume: 0.15,
        priority: 2,
        max_window: 2,
        jitter: 0.12,
    };
    /// `grenade-pin` (`c3:7216`): `v(0.2,1,3,0.06)`, no budget (`:7532`).
    const GRENADE_PIN: Row = Row {
        volume: 0.2,
        priority: 3,
        max_window: 1,
        jitter: 0.06,
    };
    /// `throw` (`c3:7214`): `v(0.22,1,3)` with `v()`'s 0.08 default jitter
    /// (`:7194-7200`); the arm folds `min(1.4,n)` and `R(n)` (`:7531`).
    const THROW: Row = Row {
        volume: 0.22,
        priority: 3,
        max_window: 1,
        jitter: 0.08,
    };
    /// `slip` (`c3:7220`): `v(0.25, 2, 5, 0.1)`, no budget (`:7679-7680`).
    const SLIP: Row = Row {
        volume: 0.25,
        priority: 5,
        max_window: 2,
        jitter: 0.1,
    };
    /// `ice-crack` (`c3:7304`): `v(0.2, 2, 4)`, jitter 0.08 by default.
    const ICE_CRACK: Row = Row {
        volume: 0.2,
        priority: 4,
        max_window: 2,
        jitter: 0.08,
    };
    /// `ice-break` (`c3:7305`): `v(0.4, 2, 8)`, jitter 0.08 by default.
    const ICE_BREAK: Row = Row {
        volume: 0.4,
        priority: 8,
        max_window: 2,
        jitter: 0.08,
    };
}

/// A gate with a name's own row, one line per entry.
const fn gated(row: Row, per_second: Option<f32>, burst: bool, always: bool) -> Gate {
    Gate {
        per_second,
        burst,
        always,
        row,
    }
}

pub(super) static GATES: [Gate; COUNT] = [
    // steam: v(0.15, 2, 2, 0.12), `perSecond: 3` (`:7225`).
    gated(Rows::STEAM, Some(3.0), false, false),
    // slime-hop: v(0.15, 2, 1, 0.12), `perSecond: 9` (`:7226`).
    gated(Rows::SLIME_HOP, Some(9.0), false, false),
    // slime-split: v(0.2, 2, 4, 0.1), `perSecond: 6` (`:7227`).
    gated(Rows::SLIME_SPLIT, Some(6.0), false, false),
    // giant-hit: v(0.25, 1, 5, 0.06), `perSecond: 1` (`:7232`).
    gated(Rows::GIANT_HIT, Some(1.0), false, false),
    // cough: v(0.15, 2, 2, 0.1), `perSecond: 4` (`:7253`).
    gated(Rows::COUGH, Some(4.0), false, false),
    // gator-hiss: v(0.15, 1, 6, 0.06), `perSecond: 0.3` (`:7277`).
    gated(Rows::GATOR_HISS, Some(0.3), false, false),
    // piranha-bite: v(0.15, 1, 3, 0.15), `perSecond: 2` (`:7279`).
    gated(Rows::PIRANHA_BITE, Some(2.0), false, false),
    // splash: v(0.22, 2, 1, 0.15), `perSecond: 6` (`:7280`); splash-big has none (`:7281`).
    gated(Rows::SPLASH, Some(6.0), false, false),
    // lightning-water: the bundle's only `burst` (`:7239-7243`).
    gated(Rows::LIGHTNING_WATER, None, true, false),
    // roman-charge: v(0.3, 1, 8, 0.04), `always` (`:7250`).
    gated(Rows::ROMAN_CHARGE, None, false, true),
    // roman-charge-crowd: v(0.26, 1, 8, 0.04), `always` (`:7251`).
    gated(Rows::ROMAN_CHARGE_CROWD, None, false, true),
    // shot-sniper: v(0.35, 1, 6, 0.05), no budget or exemption (`:7207`, `:7454`).
    gated(Rows::SHOT_SNIPER, None, false, false),
    // grenade-bounce: v(0.1215, 2, 2, 0.1), no budget (`:7224`, `:7498`).
    gated(Rows::GRENADE_BOUNCE, None, false, false),
    // raise: v(0.25, 1, 7, 0.04), no budget (`:7217`, `:7557`).
    gated(Rows::RAISE, None, false, false),
    // teleport: v(0.3, 2, 6, 0.08), no budget (`:7218`, `:7559`).
    gated(Rows::TELEPORT, None, false, false),
    // bullet-hit: v(0.3, 2, 4), no budget (`:7208`, `:7458`).
    gated(Rows::BULLET_HIT, None, false, false),
    // boar-hit: v(0.2, 2, 3, 0.08), no budget (`:7230`, `:7511`, `:7548`).
    gated(Rows::BOAR_HIT, None, false, false),
    // rat-bite: v(0.14, 2, 2, 0.12), no budget (`:7278`, `:7594`).
    gated(Rows::RAT_BITE, None, false, false),
    // cheetah-hit: v(0.2, 2, 3, 0.08), no budget (`:7231`, `:7510`).
    gated(Rows::CHEETAH_HIT, None, false, false),
    // zombie-bite: v(0.17, 2, 3, 0.08), no budget (`:7249`, `:7563-7564`).
    gated(Rows::ZOMBIE_BITE, None, false, false),
    // spear: v(0.187, 2, 3, 0.08), no budget (`:7248`, `:7566-7572`).
    gated(Rows::SPEAR, None, false, false),
    // cheetah-bite: v(0.25, 2, 5, 0.08), no budget (`:7274`, `:7574`).
    gated(Rows::CHEETAH_BITE, None, false, false),
    // snake-bite: v(0.154, 2, 4, 0.1), no budget (`:7275`, `:7607`).
    gated(Rows::SNAKE_BITE, None, false, false),
    // snake-snap: v(0.27, 2, 4, 0.12), no budget (`:7276`, `:7608`).
    gated(Rows::SNAKE_SNAP, None, false, false),
    // club: v(0.3, 1, 4), jitter 0.08 by default (`:7266`, `:7578`).
    gated(Rows::CLUB, None, false, false),
    // ape-smash: v(0.35, 1, 6, 0.08), no budget (`:7268`, `:7577`, `:7583`).
    gated(Rows::APE_SMASH, None, false, false),
    // gorilla: v(0.35, 1, 5, 0.06), no budget (`:7285`, `:7584`, `:7646`).
    gated(Rows::GORILLA, None, false, false),
    // gator: v(0.3, 1, 4, 0.05), no budget (`:7286`, `:7601`, `:7652`).
    gated(Rows::GATOR, None, false, false),
    // boar: v(0.28, 1, 4, 0.1), no budget (`:7287`, `:7590`, `:7627`, `:7644`).
    gated(Rows::BOAR, None, false, false),
    // horse: v(0.25, 1, 3, 0.06), no budget (`:7289`, `:7630`, `:7650`).
    gated(Rows::HORSE, None, false, false),
    // zombie: v(0.2, 1, 2, 0.1), no budget (`:7290`, `:7562`, `:7660`).
    gated(Rows::ZOMBIE, None, false, false),
    // rat: v(0.15, 1, 1, 0.12), no budget (`:7293`, `:7594`).
    gated(Rows::RAT, None, false, false),
    // flop: v(0.18, 1, 1, 0.15), no budget (`:7283`, `:7688`).
    gated(Rows::FLOP, None, false, false),
    // arrow-hit: v(0.16, 2, 2, 0.12), no budget (`:7213`, `:7528`).
    gated(Rows::ARROW_HIT, None, false, false),
    // hat-off: v(0.22, 2, 4, 0.15), no budget (`:7233`, `:7496`).
    gated(Rows::HAT_OFF, None, false, false),
    // hit-solid: v(0.15, 2, 2, 0.12), no budget (`:7210`, `:7461`).
    gated(Rows::HIT_SOLID, None, false, false),
    // grenade-pin: v(0.2, 1, 3, 0.06), no budget (`:7216`, `:7532`).
    gated(Rows::GRENADE_PIN, None, false, false),
    // throw: v(0.22, 1, 3), no budget (`:7214`, `:7531`).
    gated(Rows::THROW, None, false, false),
    // slip: v(0.25, 2, 5, 0.1), no budget (`c3:7220`, `:7679-7680`).
    gated(Rows::SLIP, None, false, false),
    // ice-crack: v(0.2, 2, 4), jitter 0.08, no budget (`c3:7304`).
    gated(Rows::ICE_CRACK, None, false, false),
    // ice-break: v(0.4, 2, 8), jitter 0.08, no budget (`c3:7305`).
    gated(Rows::ICE_BREAK, None, false, false),
];

impl Voice {
    /// This name's gate, `None` when the reference gives it no budget, exemption
    /// or row of its own (`:7205-7356`).
    pub(super) fn gate(self) -> Option<Id> {
        use Voice::*;
        Some(match self {
            Steam => Id::Steam,
            SlimeHop => Id::SlimeHop,
            SlimeSplit => Id::SlimeSplit,
            GiantHit => Id::GiantHit,
            Cough => Id::Cough,
            GatorHiss => Id::GatorHiss,
            PiranhaBite => Id::PiranhaBite,
            Splash => Id::Splash,
            LightningWater => Id::LightningWater,
            RomanCharge => Id::RomanCharge,
            RomanChargeCrowd => Id::RomanChargeCrowd,
            ShotSniper => Id::ShotSniper,
            GrenadeBounce => Id::GrenadeBounce,
            Raise => Id::Raise,
            Teleport => Id::Teleport,
            BulletHit => Id::BulletHit,
            BoarHit => Id::BoarHit,
            RatBite => Id::RatBite,
            CheetahHit => Id::CheetahHit,
            ZombieBite => Id::ZombieBite,
            Spear => Id::Spear,
            CheetahBite => Id::CheetahBite,
            SnakeBite => Id::SnakeBite,
            SnakeSnap => Id::SnakeSnap,
            Club => Id::Club,
            ApeSmash => Id::ApeSmash,
            Gorilla => Id::Gorilla,
            Gator => Id::Gator,
            Boar => Id::Boar,
            Horse => Id::Horse,
            Zombie => Id::Zombie,
            Rat => Id::Rat,
            Flop => Id::Flop,
            ArrowHit => Id::ArrowHit,
            HatOff => Id::HatOff,
            HitSolid => Id::HitSolid,
            GrenadePin => Id::GrenadePin,
            Throw => Id::Throw,
            Slip => Id::Slip,
            IceCrack => Id::IceCrack,
            IceBreak => Id::IceBreak,
            _ => return None,
        })
    }
}
