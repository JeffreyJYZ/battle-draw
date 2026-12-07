//! Attack dispatch: melee push, projectiles, splash, summoning, and the
//! per-unit specials that the extraction routes through `onDamaged`/attack.

use super::damage;
use super::defs::{Idx, UNIT_DEFS};
use super::specials::{Special, special_for};
use super::specials_apply;
use super::world::{Projectile, World, mk_unit};
use crate::types::Vec2;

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
            w.units[i].cooldown = cd;
            return;
        }
        _ => {}
    }

    if def_idx == Idx::of("Necromancer") {
        let z = mk_unit(0, w.units[i].team, Idx::of("Zombie"), w.units[t].pos);
        let mut z = z;
        z.id = w.units.len() as u32;
        w.units.push(z);
        w.units[i].cooldown = 0.5;
        return;
    }
    if def_idx == Idx::of("Archer") {
        spawn_arrow(w, i, t);
        w.units[i].cooldown = cd;
        return;
    }
    if def_idx == Idx::of("Grenadier") {
        splash(w, i, t, base);
        w.units[i].cooldown = cd;
        return;
    }
    if def_idx == Idx::of("Ant") || def_idx == Idx::of("SoldierAnt") {
        damage::strike(w, i, t, false);
        return;
    }
    damage::apply(w, t, base, i as i32);
    w.units[i].cooldown = cd;
}

fn spawn_arrow(w: &mut World, i: usize, t: usize) {
    let from = w.units[i].pos;
    let to = w.units[t].pos;
    let dx = to.x - from.x;
    let dy = to.y - from.y;
    let len = (dx * dx + dy * dy).sqrt().max(1e-6);
    let jitter = (w.rng.next_f32() * 2.0 - 1.0) * 6.0;
    w.projectiles.push(Projectile {
        pos: from,
        vel: Vec2 {
            x: dx / len * 400.0,
            y: dy / len * 400.0,
        },
        damage: 45.0 + jitter,
        team: w.units[i].team,
        alive: true,
        life: 1.0,
        blast: 0.0,
        min_falloff: 0.0,
        bounces: 0,
    });
    w.sounds.emit(crate::audio::Sfx::Launch, 1.0);
}

fn splash(w: &mut World, i: usize, t: usize, base: f32) {
    let tp = w.units[t].pos;
    let team = w.units[i].team;
    for k in 0..w.units.len() {
        if !w.units[k].alive || w.units[k].team == team {
            continue;
        }
        let dx = w.units[k].pos.x - tp.x;
        let dy = w.units[k].pos.y - tp.y;
        if dx * dx + dy * dy <= 50.0 * 50.0 {
            damage::apply(w, k, base * 0.5, -1);
        }
    }
}
