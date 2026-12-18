//! The named sounds the brush-conditional arms of the reference switch select.
//!
//! One variant per reference sound name those arms use (`c3e6031.pretty.js:7499-7640`).
//! [`Voice::preset`] groups it like every other sound in this port, and
//! [`Voice::empty`] records whether the reference's bank index lists it with zero
//! samples: `AUDIO.md` §2 from the live `sounds/index.json`, and `play` refuses a
//! zero-length bank (`:8511`), so a branch naming only empty voices is silent.

use super::presets::Preset;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    // Strike family (`:7560-7619`).
    ZombieBite,
    Zombie,
    Spear,
    Blade,
    CheetahBite,
    ApeSmash,
    Club,
    Giant,
    Gorilla,
    Punch,
    Boar,
    RatBite,
    Rat,
    BiteSmall,
    GatorBite,
    Gator,
    PiranhaBite,
    SnakeBite,
    SnakeSnap,
    Slime,
    BiteBig,
    Smash,
    // Hurt family (`:7499-7515`).
    Grunt,
    SlimeHit,
    BoarHit,
    CheetahHit,
    GiantHit,
    // Charge family (`:7516-7524`).
    GatorHiss,
    RomanCharge,
    RomanChargeCrowd,
    // Flame and Ignite (`:7536-7549`).
    DragonBreath,
    Flame,
    Ignite,
    Scream,
    // Trample (`:7622-7632`).
    DragonTail,
    Trample,
    Horse,
    // Death (`:7634-7661`).
    Death,
    // Hop and Cough (`:7489-7494`).
    SlimeHop,
    Cough,
    // Names whose own row or gate the mixer reads (`:7205-7356`).
    Steam,
    Splash,
    SlimeSplit,
    LightningWater,
    // A Sniper's launch names `shot-sniper` (`:7207`, `:7453-7454`).
    ShotSniper,
    // Name rows landed on 2026-12-18 (`c3:7208`, `:7217-7218`, `:7224`).
    GrenadeBounce,
    Raise,
    Teleport,
    BulletHit,
    // Direct arms that now name their own gated rows: `c3:7283` (`:7688`),
    // `:7213` (`:7528`), `:7233` (`:7496`) and `:7210` (`:7461`).
    Flop,
    ArrowHit,
    HatOff,
    HitSolid,
    // `throw` and `grenade-pin` (`c3:7214`, `:7216`): the two names of the
    // Grenadier's `Throw` arm (`:7529-7533`); a Giant's Throw names only `throw`.
    GrenadePin,
    Throw,
    // `slip` (`c3:7220`, `:7679-7680`): the peel's own gated row.
    Slip,
    // `ice-crack` (`c3:7304`) and `ice-break` (`c3:7305`): own gated rows.
    IceCrack,
    IceBreak,
}

impl Voice {
    /// The preset this named sound collapses into, the same grouping the
    /// non-branching events use.
    pub fn preset(self) -> Preset {
        use Voice::*;
        match self {
            ZombieBite | CheetahBite | GatorBite | PiranhaBite | SnakeBite | SnakeSnap
            | RatBite | BiteBig | BiteSmall => Preset::Bite,
            ApeSmash | Smash | Trample | DragonTail => Preset::Heavy,
            Spear | Club | Blade | Punch => Preset::Hit,
            Boar | Horse | Gorilla | Gator | Zombie | Rat | Giant | BoarHit | CheetahHit
            | GiantHit => Preset::Roar,
            Slime | SlimeHit | SlimeHop | SlimeSplit => Preset::Slime,
            Grunt | Cough | Slip => Preset::Voice,
            DragonBreath | Flame | Ignite => Preset::Fire,
            RomanCharge | RomanChargeCrowd => Preset::Charge,
            Death => Preset::Thud,
            Steam | Splash | IceCrack | IceBreak => Preset::Splash,
            // The audit's three audible family contradictions (`c3:7277`, `:7237`,
            // `:7238-7243`): each keeps its own gated row or bank budget.
            GatorHiss => Preset::Hiss,
            Scream => Preset::Scream,
            LightningWater => Preset::Electric,
            ShotSniper => Preset::Shot,
            GrenadeBounce => Preset::Arrow,
            Raise | Teleport => Preset::Spell,
            BulletHit | HitSolid => Preset::Hit,
            Flop => Preset::Thud,
            ArrowHit | HatOff | GrenadePin | Throw => Preset::Arrow,
        }
    }

    /// The reference bank lists this name with zero samples (`AUDIO.md` §2):
    /// `ricochet, flame, ignite, thunder, curse, blade, block, punch, smash,
    /// bite-big, bite-small, slime, giant, drum, tree-fall, amb-water,
    /// amb-gallop, dragon-tail, wings, flame-start`.
    pub fn empty(self) -> bool {
        use Voice::*;
        matches!(
            self,
            Punch
                | Blade
                | Smash
                | BiteBig
                | BiteSmall
                | Slime
                | Giant
                | Flame
                | Ignite
                | DragonTail
        )
    }
}
