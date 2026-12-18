//! Brush-conditional routing: the reference's sound switch, one arm per event.
//!
//! `L(kind, who, size, random, demand)` (`c3e6031.pretty.js:7419-7451`) resolves
//! `who` through `risenFrom`, then switches (`:7452-7698`). Each arm returns a
//! list of named voices, each with its own gain, rate and delay, and the mixer
//! starts every one of them. This port keeps the event identity and collapses
//! each named voice into a [`Preset`], so [`Route`] carries a small fixed list
//! of [`Layer`]s, in order, and `audible` says whether any of them has samples
//! (`:8511`).
//!
//! `random` is the reference's fourth argument, one `Math.random()` per event
//! (`:8160`); `demand` is its fifth, the `r` of `:8150` that scales the rate
//! window and the `Hurt` gate. Both are routed through the arms that read them.

use super::catalog::Event;
use super::presets::Preset;
use super::source::{Brush, Who};
use super::voice::Voice;

mod arms;
mod arms_combat;
mod death;
mod delay;
mod layer;
mod shock;

use self::layer::size_rate;
pub(crate) use layer::Layer;

/// The most voices one arm names in this port: a WaterShock names up to eight
/// (`:7468`), a Giant strike or a trample three, a charge two. Bounded so a
/// route stays a fixed array.
pub(crate) const MAX_LAYERS: usize = 8;

/// What one event resolves to: the named layers in the reference's order (only
/// the first `len` are live), and whether any of them has samples.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Route {
    layers: [Layer; MAX_LAYERS],
    len: u8,
    pub(crate) audible: bool,
}

impl Route {
    /// A route that itself picks among reference sounds (`step`): the preset
    /// family is the only name identity left.
    fn unnamed(preset: Preset) -> Self {
        Self::list(&[Layer::of_preset(preset)])
    }

    /// A list of live layers, in order.
    fn list(layers: &[Layer]) -> Self {
        let mut out = [layers[0]; MAX_LAYERS];
        let len = layers.len().min(MAX_LAYERS);
        out[..len].copy_from_slice(&layers[..len]);
        Self {
            layers: out,
            len: len as u8,
            audible: true,
        }
    }

    /// No audible voice, but the arm's first named preset is kept so a test can
    /// say which branch was silent.
    fn silent(preset: Preset) -> Self {
        Self {
            layers: [Layer::of_preset(preset); MAX_LAYERS],
            len: 0,
            audible: false,
        }
    }

    /// The first named preset, audible or not. Tests read it to name a silent arm.
    #[cfg(test)]
    pub(crate) fn preset(self) -> Preset {
        self.layers[0].preset
    }

    /// The layers to start, in order; empty when the arm is silent.
    pub(crate) fn voices(&self) -> &[Layer] {
        &self.layers[..self.len as usize]
    }
}

/// A short fixed list of named layers built arm by arm: the reference's array
/// literal without an allocation.
pub(super) struct Named {
    layers: [Layer; MAX_LAYERS],
    len: usize,
}

impl Named {
    pub(super) fn new(first: Layer) -> Self {
        let mut n = Self {
            layers: [first; MAX_LAYERS],
            len: 0,
        };
        n.push(&[first]);
        n
    }

    pub(super) fn push(&mut self, more: &[Layer]) {
        for v in more {
            if self.len < MAX_LAYERS {
                self.layers[self.len] = *v;
                self.len += 1;
            }
        }
    }

    pub(super) fn route(&self, who: Who) -> Route {
        layered(&self.layers[..self.len], who)
    }
}

/// Every named layer with samples, in order: the reference starts each one and
/// skips only a voice whose bank is empty (`:8511`). An unknown source waives
/// the bank gate: with no brush there is no reference branch to hold it to, and
/// legacy callers must stay audible.
fn layered(layers: &[Layer], who: Who) -> Route {
    let mut out = [layers[0]; MAX_LAYERS];
    let mut len = 0;
    for v in layers {
        if v.empty && who.known() {
            continue;
        }
        if len == MAX_LAYERS {
            break;
        }
        out[len] = *v;
        len += 1;
    }
    if len == 0 {
        Route::silent(layers[0].preset)
    } else {
        Route::list(&out[..len])
    }
}

impl Event {
    /// A case routed straight to a preset: no arm names a voice, so the event
    /// arm is the finest name identity the limiter can key it by.
    fn plays(self, preset: Preset) -> Route {
        self.plays_with(preset, 1.0, 1.0)
    }

    /// The same direct arm with its `l(id, gain, rate, delay)` second and third
    /// arguments folded in at construction (`c3e6031.pretty.js:7422-7438`). A
    /// case routed straight to a preset has no named voice to carry them, so
    /// leaving them at 1 loses the reference's size fold.
    fn plays_with(self, preset: Preset, gain: f32, rate: f32) -> Route {
        Route::list(&[Layer::of_event(self, preset).gain(gain).rate(rate)])
    }

    /// The voices this event plays for `who`, in the reference's order.
    /// `size` is the event magnitude the reference passes as `n`, `random` its
    /// `Math.random()` and `demand` the mixer's 0..1 `r`.
    pub(crate) fn route(self, who: Who, size: f32, random: f32, demand: f32) -> Route {
        use Event::*;
        match self {
            // `c3:7453-7454`: a Sniper's launch names `shot-sniper` (`:7207`);
            // every other gun keeps the shared rifle arm at `:7206`.
            Shot => {
                if who.brush == Brush::Sniper {
                    Named::new(Layer::new(Voice::ShotSniper)).route(who)
                } else {
                    self.plays(Preset::Shot)
                }
            }
            // `c3:7455-7462`: the non-prop body names `bullet-hit` (`:7208`, `:7458`);
            // the `e < 0` Ricochet names `hit-solid` (`:7210`, `:7461`), the only
            // reachable hit-solid arm (`T(e)` is false for every live `Who::NONE`).
            BulletHit => Named::new(Layer::new(Voice::BulletHit).gain((0.6 + 0.4 * size).min(1.3)))
                .route(who),
            Ricochet => {
                Named::new(Layer::new(Voice::HitSolid).gain((size + 0.2).min(1.0))).route(who)
            }
            Bow | BowDraw => self.plays(Preset::Arrow),
            // `c3:7529-7533`: only a Grenadier's launch names `grenade-pin`
            // before `throw`; every other brush, including Giant, names `throw`
            // alone (`:7532`), at gain `min(1.4,n)` and rate `R(n)` (`:7416-7418`).
            Throw => {
                let thrown = Layer::new(Voice::Throw)
                    .gain(size.min(1.4))
                    .rate(size_rate(size));
                if who.brush == Brush::Grenadier {
                    let mut n = Named::new(Layer::new(Voice::GrenadePin));
                    n.push(&[thrown]);
                    n.route(who)
                } else {
                    Named::new(thrown).route(who)
                }
            }
            // `c3:7525-7528`: the non-`T(e)` arm names `arrow-hit` (`:7213`, `:7528`).
            ArrowHit => {
                Named::new(Layer::new(Voice::ArrowHit).gain((size + 0.3).min(1.0))).route(who)
            }
            // `c3:7495-7496`: hat-off names `hat-off` (`:7233`), folds
            // `min(1.2, 0.6 + 0.4 * n)` and starts at +0.08 s.
            HatOff => delay::delayed(Voice::HatOff, (0.6 + 0.4 * size).min(1.2), 0.08),
            // `grenade-bounce` folds the bundle's `0.25 + 0.75 * min(1, n)` gain (`:7497-7498`).
            Bounce => {
                Named::new(Layer::new(Voice::GrenadeBounce).gain(0.25 + 0.75 * size.min(1.0)))
                    .route(who)
            }
            WaterShock => shock::water_shock(random),
            // `lightning` is its own source; the bundle aliases `lightning-water`
            // to it (`:7238-7243`), so neither belongs to the spell chime.
            Lightning => self.plays(Preset::Electric),
            Spell => self.plays(Preset::Spell),
            // `:7556-7559`: Raise and Teleport name their own bundle rows.
            Raise => Named::new(Layer::new(Voice::Raise)).route(who),
            Teleport => Named::new(Layer::new(Voice::Teleport)).route(who),
            // `:7663-7670`: `splash-big` over `n = 1.2`, `splash` under it (`:7280-7281`).
            // The small arm is `[]` for the bundle's brush set (`:7664`).
            Splash => {
                if size > 1.2 {
                    self.plays_with(Preset::Splash, (size / 2.0).min(1.3), 1.0)
                } else if who.splash_silent() {
                    Route::silent(Preset::Splash)
                } else {
                    let layer = Layer::new(Voice::Splash)
                        .gain((0.4 + 0.6 * size).min(1.0))
                        .rate(size_rate(size));
                    Named::new(layer).route(who)
                }
            }
            // `steam` (`:7225`) folds `min(1.3, 0.5 + 0.5 * n)` (`:7483-7484`);
            // `ice-crack` (`:7304`) and `ice-break` (`:7305`) keep their own arms.
            Steam => {
                let layer = Layer::new(Voice::Steam).gain((0.5 + 0.5 * size).min(1.3));
                Named::new(layer).route(who)
            }
            IceCrack => Named::new(
                Layer::new(Voice::IceCrack)
                    .gain(if size > 1.5 { 1.2 } else { 0.8 })
                    .rate(if size > 1.5 { 0.9 } else { 1.1 }),
            )
            .route(who),
            IceBreak => Named::new(
                Layer::new(Voice::IceBreak)
                    .gain((0.8 + 0.2 * size).min(1.4))
                    .rate(size_rate(size)),
            )
            .route(who),
            Explosion => self.plays_with(
                Preset::Blast,
                (0.5 + 0.5 * size).min(1.3),
                size_rate(0.8 * size),
            ),
            MineArm => self.plays(Preset::Mine),
            Tongue => self.plays_with(Preset::Bite, 1.0, size_rate(size)),
            ChestBeat | Roar | Descend => self.plays(Preset::Roar),
            TreeUproot => self.plays(Preset::Thud),
            // `c3:7688` names `flop` (`:7283`); the Thud family and 0.8 gain stay.
            Flop => Named::new(Layer::new(Voice::Flop).gain(0.8)).route(who),
            Land => self.plays_with(Preset::Thud, (0.3 + 0.5 * size).min(1.0), size_rate(size)),
            // `c3:7679-7680` names `slip` (`c3:7220`, `v(0.25, 2, 5, 0.1)`)
            // with default gain and rate, on the Voice family.
            Slip => Named::new(Layer::new(Voice::Slip)).route(who),
            // `slime-split` (`:7683-7684`): gain 1, rate `R(n)`.
            Split => Named::new(Layer::new(Voice::SlimeSplit).rate(size_rate(size))).route(who),
            Place => self.plays(Preset::Place),
            Ui => self.plays_with(Preset::Ui, 1.0, 1.0 + 0.12 * (2.0 * random - 1.0)), // c3:8121-8136
            Win => self.plays(Preset::Win),
            // Every named voice is empty upstream (`AUDIO.md` §2).
            Block => Route::silent(Preset::Hit),
            Curse => Route::silent(Preset::Spell),
            TreeFall => Route::silent(Preset::Heavy),
            Flap => Route::silent(Preset::Roar),
            // The brush-conditional arms.
            Step => arms::step(who),
            Cough => arms::cough(who),
            Hop => arms::hop(who, size),
            Hurt => arms::hurt(who, size, random, demand),
            Charge => arms::charge(who, size),
            Flame => arms::flame(who),
            Ignite => arms::ignite(who, size, random),
            Strike => arms_combat::strike(who, size, random),
            Trample => arms_combat::trample(who, size, random),
            Death => death::death(who, size, random),
        }
    }
}
