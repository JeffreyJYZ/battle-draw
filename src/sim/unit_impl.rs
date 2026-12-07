//! Inherent methods on [`super::unit::Unit`], split from the struct so both
//! files stay under the repo's per-file cap.

use super::Unit;
use super::UnitKind;

impl Unit {
    /// Extracted `T(u, i)` immunity test (`c3e6031.pretty.js:12466-12473`): the
    /// undead, props and declared carriers never catch the plague.
    pub fn extracted_undead(&self) -> bool {
        matches!(self.kind, UnitKind::Zombie)
    }

    /// True when this body is scenery rather than a combatant (`prop: true`,
    /// `module527.txt:413`). A prop is never steered, never acquires a target and
    /// never counts toward a side's living strength.
    pub fn is_prop(&self) -> bool {
        self.kind.is_prop()
    }

    pub fn hp_ratio(&self) -> f32 {
        if self.max_hp > 0.0 {
            self.hp / self.max_hp
        } else {
            0.0
        }
    }

    /// Extracted `Et(units, i)` (`c3e6031:11322`): a body is airborne while it is
    /// above the ground or still rising.
    pub fn airborne(&self) -> bool {
        self.z > 0.0 || self.vz > 0.0
    }
}
