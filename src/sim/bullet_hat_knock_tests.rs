//! Swept bullet hat knock (`c3:6397`), driven through production
//! `projectile_hits`. Every constant is a hand transcription from the bundle
//! or the extracted unit data, so this module compiles against `76b768f`,
//! where neither the `hat` flag nor the knock arm exists.

use super::super::defs::index_of;
use super::super::projectile::Projectile;
use super::super::projectile_step::projectile_hits;
use super::super::world::{World, mk_unit};
use crate::types::Vec2;

/// `d >= 50` (`c3:6397`).
const HEAVY: f32 = 50.0;
/// `l > 0.5` (`c3:6397`); the Roman's `block` is 0.65 (`c3:5549`).
const BLOCK_GATE: f32 = 0.5;
const ROMAN_BLOCK: f32 = 0.65;
const ROMAN_MASS: f32 = 1.4;
/// `At`'s default `r = 1` (`c3:11286`).
const HAT_SIZE: f32 = 1.0;
/// Sniper, Ape and Soldier `damagePerHit` in `unit-stats.json`.
const SNIPER: f32 = 70.0;
const APE: f32 = 60.0;
const LIGHT: f32 = 30.0;
/// `d >= 50 ? 0.22 * l : 0` (`c3:6395`).
const STUN_MULT: f32 = 0.22;

const VICTIM: Vec2 = Vec2 { x: 400.0, y: 300.0 };
const FROM: Vec2 = Vec2 { x: 300.0, y: 300.0 };
const FRONT: Vec2 = Vec2 { x: 500.0, y: 300.0 };
const DT: f32 = 0.5;

#[derive(Debug)]
struct Outcome {
    hatless: bool,
    hats: Vec<f32>,
    hp_loss: f32,
    vx: f32,
    stun: f32,
    last: Option<String>,
}

fn shot(damage: f32) -> Projectile {
    Projectile {
        pos: FROM,
        vel: Vec2 { x: 400.0, y: 0.0 },
        damage,
        team: 0,
        alive: true,
        life: 10.0,
        max_life: 10.0,
        blast: 0.0,
        min_falloff: 0.0,
        push: 0.0,
        stun: 0.0,
        noise_radius: 0.0,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: false,
        trail: 0.0,
        owner: 1,
        alight: false,
        apex: 0.0,
        shuriken: false,
    }
}

fn fire(damage: f32, def: &str, attacker: Vec2, already_hatless: bool) -> Outcome {
    let mut w = World::new(800.0, 600.0, 1);
    let mut victim = mk_unit(0, 1, index_of(def), VICTIM);
    victim.hp = 1000.0;
    victim.max_hp = 1000.0;
    victim.hatless = already_hatless;
    w.units.push(victim);
    w.units.push(mk_unit(1, 0, index_of("Soldier"), attacker));
    let hp0 = w.units[0].hp;
    let cursor = w.sounds.written();
    w.projectiles.push(shot(damage));
    projectile_hits(&mut w, DT);
    let hp_loss = hp0 - w.units[0].hp;
    assert!(hp_loss > 0.0, "bullet never hit {def}");
    let mut hats = Vec::new();
    let mut last = None;
    for s in cursor..w.sounds.written() {
        let kind = w.sounds.kind_name(s);
        if kind.as_deref() == Some("HatOff") {
            hats.push(w.sounds.size(s).expect("HatOff has a magnitude"));
        }
        last = kind;
    }
    Outcome {
        hatless: w.units[0].hatless,
        hats,
        hp_loss,
        vx: w.units[0].vel.x,
        stun: w.units[0].stun,
        last,
    }
}

#[test]
fn six_hatted_brushes_lose_their_hat_to_a_heavy_bullet() {
    for def in ["Grenadier", "Roman", "Soldier", "Mage", "Sniper", "Archer"] {
        let o = fire(SNIPER, def, FROM, false);
        assert!(o.hatless, "{def} kept its hat");
        assert_eq!(o.hats.len(), 1, "{def} emitted {} HatOff", o.hats.len());
        assert!(
            (o.hats[0] - HAT_SIZE).abs() < 1e-6,
            "{def} HatOff size {}",
            o.hats[0]
        );
    }
}

#[test]
fn heavy_bullet_preserves_damage_push_stun_and_impact_sound() {
    let o = fire(SNIPER, "Sniper", FROM, false);
    assert!((o.hp_loss - SNIPER).abs() < 1e-4, "hp loss {}", o.hp_loss);
    assert!((o.vx - SNIPER).abs() < 1e-4, "push {}", o.vx);
    assert!((o.stun - STUN_MULT).abs() < 1e-6, "stun {}", o.stun);
    // `Sfx::Impact` routes to the bundle's `BulletHit` event (`sfx.rs:27`).
    assert_eq!(o.last.as_deref(), Some("BulletHit"), "last {:?}", o.last);
}

#[test]
fn light_bullet_and_unhatted_brush_keep_the_hat() {
    let light = fire(LIGHT, "Soldier", FROM, false);
    assert!(!light.hatless, "a 30-damage bullet knocked a hat off");
    assert!(light.hats.is_empty(), "light bullet emitted HatOff");
    assert!(
        (light.hp_loss - LIGHT).abs() < 1e-4,
        "light hp loss {}",
        light.hp_loss
    );
    let bare = fire(SNIPER, "Piranha", FROM, false);
    assert!(!bare.hatless, "an unhatted brush gained a hatless bit");
    assert!(bare.hats.is_empty(), "unhatted brush emitted HatOff");
    assert!(
        (bare.hp_loss - SNIPER).abs() < 1e-4,
        "bare hp loss {}",
        bare.hp_loss
    );
}

#[test]
fn already_hatless_body_emits_no_second_hat_off() {
    let o = fire(SNIPER, "Sniper", FROM, true);
    assert!(o.hatless, "the hatless bit was cleared");
    assert!(o.hats.is_empty(), "a second HatOff was emitted");
    assert!((o.hp_loss - SNIPER).abs() < 1e-4, "hp loss {}", o.hp_loss);
}

#[test]
fn shield_facing_roman_keeps_its_hat_and_scales_damage() {
    let o = fire(SNIPER, "Roman", FRONT, false);
    let blocked = 1.0 - ROMAN_BLOCK;
    assert!(
        blocked < BLOCK_GATE,
        "fixture is not below the blocked gate"
    );
    assert!(!o.hatless, "a shield-facing Roman lost its hat");
    assert!(o.hats.is_empty(), "a shield-facing Roman emitted HatOff");
    assert!(
        (o.hp_loss - SNIPER * blocked).abs() < 1e-4,
        "hp loss {}",
        o.hp_loss
    );
    assert!(
        (o.vx - SNIPER * blocked / ROMAN_MASS).abs() < 1e-4,
        "push {}",
        o.vx
    );
    assert!(
        (o.stun - STUN_MULT * blocked).abs() < 1e-6,
        "stun {}",
        o.stun
    );
    assert_eq!(o.last.as_deref(), Some("Ricochet"), "last {:?}", o.last);
}

#[test]
fn damage_gate_is_inclusive_at_fifty() {
    let at = fire(HEAVY, "Soldier", FROM, false);
    let below = fire(HEAVY - 0.01, "Soldier", FROM, false);
    assert!(at.hatless && at.hats.len() == 1, "50 did not knock the hat");
    assert!(
        !below.hatless && below.hats.is_empty(),
        "below 50 knocked the hat"
    );
    let ape = fire(APE, "Soldier", FROM, false);
    assert!(
        ape.hatless && ape.hats.len() == 1,
        "60 did not knock the hat"
    );
}
