//! WaterShock through the real emitter: a Mage's plasma bolt bursting in water
//! must start the `lightning-water` layers at the name's own row level, not the
//! Spell preset's (`c3e6031.pretty.js:7239-7243`, `:19497-19531`).

use super::catalog::Event;
use super::emit::{arena, drain, gain, in_level};
use super::presets::Preset;
use super::source::Who;
use super::voice::Voice;
use crate::sim::projectile_step;
use crate::sim::terrain::TerrainKind;
use crate::sim::world::{self, Projectile};
use crate::types::Vec2;

/// The Mage's magic missile block (`c3e6031.pretty.js:19127-19136`): a plasma
/// bolt that bursts on contact or expiry.
fn plasma_bolt(at: Vec2) -> Projectile {
    Projectile {
        pos: at,
        vel: Vec2 { x: 0.0, y: 0.0 },
        damage: 30.0,
        team: 0,
        alive: true,
        life: 0.001,
        max_life: 0.001,
        blast: 30.0,
        min_falloff: 0.4,
        push: 170.0,
        stun: 0.3,
        noise_radius: 200.0,
        penetration: 1.0,
        passed: -1,
        bounces: 0,
        scale: 1.0,
        plasma: true,
        trail: 0.0,
        owner: -1,
    }
}

#[test]
fn a_plasma_bolt_bursting_in_water_starts_lightning_water_at_its_row() {
    let at = Vec2 { x: 300.0, y: 300.0 };
    let mut w = arena(vec![]);
    w.terrains
        .push(world::mk_terrain(TerrainKind::Water, at, 40.0));
    w.rebuild_water();
    w.projectiles.push(plasma_bolt(at));

    let before = w.sounds.written();
    projectile_step::projectile_hits(&mut w, 0.016);
    assert!(
        w.sounds.written() > before,
        "the bolt burst in water without raising a WaterShock"
    );

    // The magnitude the emitter stored, and the draw the ring gave the event:
    // the route rebuilds the same layers the mixer started.
    let size = w.sounds.size(before).expect("a stored size");
    let random = w.sounds.random(before).expect("a stored draw");
    let route = Event::WaterShock.route(Who::NONE, size, random, 0.0);
    let layers = route.voices();
    assert!(!layers.is_empty(), "the shock named no layers");

    let m = drain(&mut w);
    let started = m.started_voices();
    assert!(
        started
            .iter()
            .all(|v| v.voice == Some(Voice::LightningWater)),
        "a shock layer lost its name: {started:?}"
    );
    assert!(started.iter().all(|v| v.preset == Preset::Spell));

    // `start_voice` attenuates later starts of the same name by
    // `1 / sqrt(1 + 0.35 * recent)` (`c3e6031.pretty.js:8242`), so the last
    // layer is the third or later recent start.
    let near = 1.0 / (1.0 + 0.35 * (layers.len() as f32 - 1.0)).sqrt();
    let last = layers[layers.len() - 1].gain;
    let want = 0.2 * last * size * near;
    let g = gain(&m);
    assert!(
        in_level(g, 0.2, last * near, size),
        "gain {g} is not the lightning-water row ({want} expected, size {size})"
    );
}
