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
pub(super) enum Key {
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
    /// The name's own row when it differs from its preset's (`:7239-7243`).
    pub(super) row: Option<Row>,
}

/// Gate rows in [`Id`] order.
pub(super) const COUNT: usize = 11;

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
}

/// `lightning-water`'s own row (`:7239-7243`): 0.2 / max 12 / priority 7 /
/// jitter 0.15. `from: "lightning"` picks the sample bank; `burst` is in its gate.
const LIGHTNING_WATER: Row = Row {
    volume: 0.2,
    priority: 7,
    max_window: 12,
    jitter: 0.15,
};

/// A gate with no row of its own, one line per entry.
const fn gate(per_second: Option<f32>, burst: bool, always: bool) -> Gate {
    Gate {
        per_second,
        burst,
        always,
        row: None,
    }
}

pub(super) static GATES: [Gate; COUNT] = [
    // steam `perSecond: 3` (`:7225`).
    gate(Some(3.0), false, false),
    // slime-hop `perSecond: 9` (`:7226`).
    gate(Some(9.0), false, false),
    // slime-split `perSecond: 6` (`:7227`).
    gate(Some(6.0), false, false),
    // giant-hit `perSecond: 1` (`:7232`).
    gate(Some(1.0), false, false),
    // cough `perSecond: 4` (`:7253`).
    gate(Some(4.0), false, false),
    // gator-hiss `perSecond: 0.3` (`:7277`).
    gate(Some(0.3), false, false),
    // piranha-bite `perSecond: 2` (`:7279`).
    gate(Some(2.0), false, false),
    // splash `perSecond: 6` (`:7280`); splash-big has none (`:7281`).
    gate(Some(6.0), false, false),
    // lightning-water: the bundle's only `burst` (`:7239-7243`), with its own row.
    Gate {
        per_second: None,
        burst: true,
        always: false,
        row: Some(LIGHTNING_WATER),
    },
    // roman-charge `always` (`:7250`).
    gate(None, false, true),
    // roman-charge-crowd `always` (`:7251`).
    gate(None, false, true),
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
            _ => return None,
        })
    }
}
