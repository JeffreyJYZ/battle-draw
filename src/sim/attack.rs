//! Attack dispatch: melee push, the ranged shot every projectile block drives,
//! and the per-unit specials that the extraction routes through `onDamaged`.

use super::attack_fire::fire;
use super::damage;
use super::defs::UNIT_DEFS;
use super::specials::{Special, ZOMBIE_INFECT, special_for};
use super::specials_apply;
use super::world::{UnitKind, World};

#[path = "grenadier.rs"]
pub mod grenadier;

/// A test or standalone call: no per-tick context, so the Grenadier's aim is
/// assigned directly instead of smoothed.
pub fn attack(w: &mut World, i: usize, target: Option<usize>) {
    attack_ctx(w, i, target, 0.0, false);
}

/// The brain's attack with this tick's `dt` and whether the unit was already
/// `Engage` before the state write, which the Grenadier aim smoothing reads
/// (`c3e6031.pretty.js:4974`, `:5016`).
pub fn attack_ctx(w: &mut World, i: usize, target: Option<usize>, dt: f32, engaged_before: bool) {
    if w.units[i].stun > 0.0 {
        return;
    }
    let def_idx = w.units[i].def;
    let def = &UNIT_DEFS[def_idx];
    let name = def.name.clone();
    // The Grenadier checks its cooldown inside the launch closure, after the
    // aim pass (`c3e6031.pretty.js:5030`), so a cooling-down Grenadier still
    // updates its aim. Every other attack is gated here.
    if w.units[i].cooldown > 0.0 && name != "Grenadier" {
        return;
    }
    let cd = def.attack_cooldown_s.unwrap_or(1.0);
    let base = def.damage_per_hit.unwrap_or(0.0);

    // The Boar's and Cavalry's melee is the radial trample sweep, not one blow
    // on the brain's target (`c3e6031.pretty.js:307-364`): it has no target
    // argument at all in the bundle.
    if let Special::Toss(_) = special_for(&name) {
        super::trample::run(w, i);
        return;
    }

    // An Archer's own brain launches its arrow (`archer_shot::fire`), so the
    // shared shot must never run for it as well.
    if name == "Archer" {
        return;
    }
    let Some(t) = target else { return };
    // Extracted guard: a melee/contact attack skips an airborne target
    // (`Et(units, e)`, `c3e6031:11322`, guards at `1679`, `1894`, `6217`).
    if w.units[t].airborne() {
        return;
    }
    // The Giant's two attacks are wind-up driven (`c3e6031.pretty.js:21467-21567`),
    // so its dispatch starts the machine and returns; the machine lands the blow.
    if w.units[i].kind == UnitKind::Giant {
        super::giant_attack::start(w, i, t);
        return;
    }
    // Extracted wet launch gate (`c3:4843`): wet keeps Engage, face and move
    // but skips the closure: no pose, ammo, cooldown, Flame, field or RNG.
    let flame_wet = name == "Flamethrower" && damage::wet(w, i);
    // Extracted `u.attack[i] = 1` at the strike (`c3e6031.pretty.js:356`, `11494`): the attack pose
    // starts when a blow actually lands and [`super::stance`] decays it over the unit's own
    // `look.attack.time`. Set here rather than in `damage::apply` because an ant's `strike` carries
    // no HP loss and still animates. The Grenadier sets it only on a successful launch
    // (`:5082`), so its own closure owns the write.
    if name != "Grenadier" && !flame_wet {
        w.units[i].stance.attack = 1.0;
    }

    if special_for(&name) == Special::Infect {
        // Zombie: the bundle's `c = T(t,e,16,i)` returns the shield *and* water
        // multiplier, and the bite rolls `0.8 * c` (`c3:15318-15320`). Our
        // `damage::apply` returns the shield part only, so fold the water armour
        // in here without changing the blast/trample callers of `apply`.
        let shield = damage::apply(w, t, base, i as i32);
        let water = if damage::wet(w, t) {
            UNIT_DEFS[w.units[t].def]
                .water_armor
                .unwrap_or(damage::WATER_ARMOR_DEFAULT)
        } else {
            1.0
        };
        strike_sound(w, i);
        specials_apply::infect(w, t, i, ZOMBIE_INFECT * shield * water);
        w.units[i].cooldown = cd;
        return;
    }

    // A brush whose JSON carries a projectile block fights at range with it:
    // the block, not a hardcoded arrow, is the weapon.
    if let Some(p) = UNIT_DEFS[def_idx].projectile.as_ref() {
        if name == "Grenadier" {
            grenadier::engage(w, i, t, p, dt, engaged_before);
        } else if !flame_wet {
            fire(w, i, t, p, cd);
        }
        return;
    }
    if matches!(w.units[i].kind, UnitKind::Ant | UnitKind::SoldierAnt) {
        damage::strike(w, i, t, false);
        // Extracted ant strike (`:15197`): `Strike` at size 1 from the attacker,
        // beside the `Charge` its strike routine already queues (`:23305`).
        strike_sound(w, i);
        return;
    }
    // Extracted Dragon breath (`c3e6031.pretty.js:1855`): the melee breath
    // emits `Flame` at magnitude 3 as the blow starts, the same event its dive
    // carries (`:1639`). No other melee brush names it.
    if name == "Dragon" {
        let (x, who) = (w.units[i].pos.x, super::voices::who(&w.units[i]));
        w.sounds
            .emit_source(crate::audio::Sfx::Flame, 3.0, x, w.w, who);
    }
    damage::apply(w, t, base, i as i32);
    // Extracted `Strike` at every melee site (`:2264`, `:5351`, `:14075`,
    // `:15894`, `:16021`, `:15197`): size 1 from the attacker, so the brush's own
    // arm in `route::arms_combat` finally runs. The Giant's swing emits its own
    // size 2 (`giant_swing.rs`) and its dispatch never reaches here.
    strike_sound(w, i);
    // A Piranha's bite splashes (`c3e6031.pretty.js:5352-5364`): on half its
    // bites a Splash puff lands between the two bodies, jittered off the
    // midpoint, and feeds the water's ripple through the same request.
    if name == "Piranha" && w.rng.next_f32() < PIRANHA_SPLASH_CHANCE {
        let (ax, ay) = (w.units[i].pos.x, w.units[i].pos.y);
        let (tx, ty) = (w.units[t].pos.x, w.units[t].pos.y);
        let x = (ax + tx) * 0.5 + 4.0 * w.rng.signed();
        let y = (ay + ty) * 0.5;
        let angle = -std::f32::consts::FRAC_PI_2 + 0.6 * w.rng.signed();
        let size = PIRANHA_SPLASH_SIZE * w.rng.range(0.7, 1.3);
        super::water_fx::splash_puff(w, crate::types::Vec2 { x, y }, angle, size);
        let who = super::voices::who(&w.units[i]);
        w.sounds
            .emit_source(crate::audio::Sfx::Splash, PIRANHA_SPLASH_SIZE, x, w.w, who);
    }
    w.units[i].cooldown = cd;
}

/// Extracted `Ue = 0.5` and `Ve = 0.6` (`c3e6031.pretty.js:5512-5513`): the
/// Piranha's bite splash chance and its base puff size.
pub const PIRANHA_SPLASH_CHANCE: f32 = 0.5;
pub const PIRANHA_SPLASH_SIZE: f32 = 0.6;

/// The attacker's own melee sound: `Strike` at the reference's size 1
/// (`:2264`, `:5351`, `:14075`, `:15197`, `:15894`, `:16021`). The brush in
/// `who` selects the arm, so a spear, a bite, a smash and a punch are all
/// distinct presets rather than one generic hit.
fn strike_sound(w: &mut World, i: usize) {
    let who = super::voices::who(&w.units[i]);
    let x = w.units[i].pos.x;
    w.sounds
        .emit_source(crate::audio::Sfx::MeleeHit, 1.0, x, w.w, who);
}

/// The reload pass (`c3e6031.pretty.js:12870-12878`): a reloading unit counts
/// its timer down and is refilled when it ends.
pub fn tick_reload(w: &mut World, i: usize, dt: f32) {
    if w.units[i].reload <= 0.0 {
        return;
    }
    w.units[i].reload -= dt;
    if w.units[i].reload <= 0.0 {
        w.units[i].reload = 0.0;
        w.units[i].ammo = UNIT_DEFS[w.units[i].def]
            .projectile
            .as_ref()
            .map_or(0.0, |p| p.magazine());
    }
}

/// Extracted Grenadier target-branch reload cancel
/// (`c3e6031.pretty.js:4960`): once a target is present the Grenadier drops a
/// running reload while its magazine is not empty, so the next grenade can go
/// out. An empty magazine is never cancelled, the Flee branch returns before
/// this line in the bundle, and the shared ranged brain (`:12873-12943`) has no
/// such line, so only the Grenadier is affected.
pub fn cancel_partial_reload_on_target(w: &mut World, i: usize, target: Option<usize>) {
    if target.is_none()
        || w.units[i].state == super::state::FLEE
        || UNIT_DEFS[w.units[i].def].name != "Grenadier"
    {
        return;
    }
    if w.units[i].reload > 0.0 && w.units[i].ammo > 0.0 {
        w.units[i].reload = 0.0;
    }
}

#[cfg(test)]
#[path = "projectile_tests.rs"]
mod projectile_tests;

#[cfg(test)]
#[path = "flame_wet_tests.rs"]
mod flame_wet_tests;
