//! The extracted ghost bookkeeping: what a dead body leaves for a colony.
//!
//! Split from [`super::unit`] so the entity stays inside the repo's file cap and
//! the corpse semantics get one home.
//!
//! In the bundle a corpse is a *ghost* record, not a unit field
//! (`c3e6031.pretty.js:4419-4428`): `ghosts.colony[s]` names the colony that
//! claimed it (`:6729`), `ghosts.eaten[s]` marks it eaten (`:4425`), and
//! `col.claimedAt[q]` drops a claim older than 90 s (`:4604`).

/// Extracted ghost state, `c3e6031.pretty.js:4419-4428`, `:4604`.
#[derive(Clone, Copy, Debug)]
pub struct Corpse {
    /// Remaining meat fraction `H` of `c3e6031.pretty.js:27633-27636`: `min(1, meat/(c*y^2))`,
    /// where `meat` starts at `c*y^2` (`:15502`) and falls one unit per ant bite (`:13959`). A
    /// fresh body is 1, a colony-banked one is 0. Our sim banks a body in one step, so this falls
    /// from 1 to 0 at the bank; the fraction is what the falling body fades by.
    pub meat: f32,
    /// `o.eaten[s] = 1` once a colony has banked it (`:4425`).
    pub eaten: bool,
    /// The body left nothing behind: the extracted `u.free(i)` on absorb
    /// (`module527.txt:351`). An absorbed ant is not a corpse, so it is never
    /// eaten and its slot is recyclable.
    pub gone: bool,
    /// `ghosts.colony[s]`: the colony slot that claimed it, `0` for none.
    pub claimed_by: i32,
    /// `ghosts.claimedAt[q]`: a claim older than 90 s is dropped (`:4604`).
    pub claimed_at: f32,
    /// `ghosts.raised[s] = 1`: a Necromancer has already raised it
    /// (`c3e6031.pretty.js:18437`), so it can never rise again.
    pub raised: bool,
}

impl Default for Corpse {
    fn default() -> Self {
        Self {
            meat: 1.0,
            eaten: false,
            gone: false,
            claimed_by: 0,
            claimed_at: 0.0,
            raised: false,
        }
    }
}

impl Corpse {
    /// True when this dead body can be claimed as food: not eaten, not absorbed,
    /// not raised, and held by no colony yet.
    pub fn claimable(&self) -> bool {
        !self.eaten && !self.gone && !self.raised && self.claimed_by == 0
    }

    /// The fade's `H` (`c3:27633`): `1` for a fresh body, `0` once banked or absorbed. Kept
    /// separate from the raw field so an eaten body stays at zero even if its meat was not
    /// rewritten by an older caller.
    pub fn meat_fraction(&self) -> f32 {
        if self.eaten || self.gone {
            0.0
        } else {
            self.meat.clamp(0.0, 1.0)
        }
    }
}
