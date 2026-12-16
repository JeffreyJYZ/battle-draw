//! The extracted per-unit flock block, split from `defs.rs` with the other
//! loaded definition types so both files stay under the repo's line cap.

use serde::Deserialize;

/// Extracted per-unit flock block (`c3e6031.pretty.js:12376-12390`, and the same
/// shape in every unit's definition). The two six-element arrays are indexed by
/// the state enum (`Idle, Advance, Engage, Alert, Charge, Flee`), exactly as
/// `flockByState`/`formationByState` are in the bundle.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Flock {
    pub personal_space: f32,
    pub separation: f32,
    pub alignment: f32,
    pub cohesion: f32,
    pub formation: f32,
    pub herd: f32,
    pub herd_spacing: f32,
    pub flock_by_state: [f32; 6],
    pub formation_by_state: [f32; 6],
    /// Extracted `idleSpread` (`c3e6031.pretty.js:16935`): the divisor for
    /// alignment and cohesion in `Idle`, squared. Declared by Dragon 2.5
    /// (`:1481`), Rat 1.8 (`:13873`), Ape 2 (`:17280`), Giant 2.5 (`:21393`),
    /// Boar 2.2 (`:22508`) and Cheetah 2 (`:23156`); absent elsewhere.
    #[serde(default)]
    pub idle_spread: Option<f32>,
}

impl Flock {
    /// Steer weight for a state, the extracted `flockByState[state]`.
    pub fn weight(&self, state: u8) -> f32 {
        self.flock_by_state[(state as usize).min(5)]
    }

    /// Formation weight for a state, the extracted `formationByState[state]`.
    pub fn formation_weight(&self, state: u8) -> f32 {
        self.formation_by_state[(state as usize).min(5)]
    }
}

/// A unit with no flock block steers alone.
pub const NO_FLOCK: Flock = Flock {
    personal_space: 1.25,
    separation: 0.0,
    alignment: 0.0,
    cohesion: 0.0,
    formation: 0.0,
    herd: 0.0,
    herd_spacing: 0.0,
    flock_by_state: [0.0; 6],
    formation_by_state: [0.0; 6],
    idle_spread: None,
};
