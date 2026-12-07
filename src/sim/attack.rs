//! Attack dispatch: melee push, the ranged shot every projectile block drives,
//! and the per-unit specials that the extraction routes through `onDamaged`.

use super::attack_fire::fire;
use super::damage;
use super::defs::UNIT_DEFS;
use super::specials::{Special, special_for};
use super::specials_apply;
use super::world::{UnitKind, World};

pub fn attack(w: &mut World, i: usize, target: Option<usize>) {
    if w.units[i].cooldown > 0.0 || w.units[i].stun > 0.0 {
        return;
    }
    let Some(t) = target else { return };
    // Extracted guard: a melee/contact attack skips an airborne target
    // (`Et(units, e)`, `c3e6031:11322`, guards at `1679`, `1894`, `6217`).
    if w.units[t].airborne() {
        return;
    }
    // Extracted `u.attack[i] = 1` at the strike (`c3e6031.pretty.js:356`, `11494`): the attack pose
    // starts when a blow actually lands and [`super::stance`] decays it over the unit's own
    // `look.attack.time`. Set here rather than in `damage::apply` because an ant's `strike` carries
    // no HP loss and still animates.
    w.units[i].stance.attack = 1.0;
    let def_idx = w.units[i].def;
    let def = &UNIT_DEFS[def_idx];
    let name = def.name.clone();
    let cd = def.attack_cooldown_s.unwrap_or(1.0);
    let base = def.damage_per_hit.unwrap_or(0.0);

    match special_for(&name) {
        Special::Infect => {
            // Zombie: a bite that infects on top of the strike.
            damage::apply(w, t, base, i as i32);
            specials_apply::infect(w, t, i);
            w.units[i].cooldown = cd;
            return;
        }
        Special::Toss(flag) => {
            // Boar/Cavalry trample: damage, toss stun, slow. Extracted trample
            // (`c3e6031.pretty.js:334-353`, `22440-22457`).
            damage::apply(w, t, base, i as i32);
            let (chance, stun, slow) = if flag == 0 {
                (
                    super::specials::BOAR_TOSS_CHANCE,
                    super::specials::BOAR_STUN,
                    super::specials::BOAR_SLOWDOWN,
                )
            } else {
                (
                    super::specials::CAVALRY_TOSS_CHANCE,
                    super::specials::CAVALRY_STUN,
                    super::specials::CAVALRY_SLOWDOWN,
                )
            };
            if w.rng.next_f32() < chance {
                // Extracted `tossUp` (450 / 470) with `tossSpeed` (170 / 190)
                // (`c3e6031:22459`, `15577`): the body rises, travels and lands.
                let (toss_up, toss_speed) = if flag == 0 {
                    (
                        super::specials::BOAR_TOSS_UP,
                        super::specials::BOAR_TOSS_SPEED,
                    )
                } else {
                    (
                        super::specials::CAVALRY_TOSS_UP,
                        super::specials::CAVALRY_TOSS_SPEED,
                    )
                };
                let dx = w.units[t].pos.x - w.units[i].pos.x;
                let dy = w.units[t].pos.y - w.units[i].pos.y;
                let len = (dx * dx + dy * dy).sqrt().max(1e-6);
                super::toss::toss(w, t, dx / len, dy / len, toss_speed, toss_up);
            } else {
                w.units[t].stun = w.units[t].stun.max(stun);
            }
            w.units[t].vel.x *= slow;
            w.units[t].vel.y *= slow;
            // Extracted Trample (`c3e6031.pretty.js:331-333`): the magnitude is
            // `min(1, speed / fullSpeed)`, the profile's own full speed - 255
            // for the Boar (`:22449`) and 290 for the Cavalry (`:15575`) - so
            // the two brushes ask for different sizes at the same speed.
            let speed = w.units[i].vel.x.hypot(w.units[i].vel.y);
            let full = if flag == 0 {
                super::specials::BOAR_FULL_SPEED
            } else {
                super::specials::CAVALRY_FULL_SPEED
            };
            let trample = (speed / full).min(1.0);
            let x = w.units[i].pos.x;
            w.sounds.emit_source(
                crate::audio::Sfx::Trample,
                trample,
                x,
                w.w,
                super::voices::who(&w.units[i]),
            );
            w.units[i].cooldown = cd;
            return;
        }
        _ => {}
    }

    // Extracted Giant stomp (`c3e6031.pretty.js:21474-21506`): its blow is an
    // AoE around the point ahead of it, not one body, so it replaces the melee
    // hit below rather than landing beside it.
    if w.units[i].kind == UnitKind::Giant {
        super::stomp::stomp(w, i);
        w.units[i].cooldown = cd;
        return;
    }

    // A brush whose JSON carries a projectile block fights at range with it:
    // the block, not a hardcoded arrow, is the weapon.
    if let Some(p) = UNIT_DEFS[def_idx].projectile.as_ref() {
        fire(w, i, t, p, cd);
        return;
    }
    if matches!(w.units[i].kind, UnitKind::Ant | UnitKind::SoldierAnt) {
        damage::strike(w, i, t, false);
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
    w.units[i].cooldown = cd;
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

#[cfg(test)]
#[path = "projectile_tests.rs"]
mod projectile_tests;
