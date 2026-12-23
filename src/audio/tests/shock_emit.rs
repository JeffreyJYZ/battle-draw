//! WaterShock through the real emitter: a Mage's plasma bolt bursting in water
//! must start the `lightning-water` layers at the name's own row level, not the
//! Electric preset's (`c3e6031.pretty.js:7239-7243`, `:19497-19531`).

use super::catalog::Event;
use super::emit::{arena, drain, gain, in_level};
use super::presets::Preset;
use super::source::Who;
use super::voice::Voice;
use crate::sim::projectile_step;
use crate::sim::terrain::TerrainKind;
use crate::sim::terrain_cells::TILE;
use crate::sim::terrain_shape::Shape;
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
        alight: false,
        apex: 0.0,
        shuriken: false,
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
    // Re-recorded 2026-12-16 with the `Sfx::Explosion` bridge: every `explode`
    // writes one Explosion first (`c3:11120`), so this plasma burst writes two
    // events, with the WaterShock second. The shock's own magnitude and its
    // layer level are unchanged; only its ring slot moved.
    assert_eq!(
        w.sounds.written(),
        before + 2,
        "the burst did not write Explosion plus WaterShock"
    );
    assert_eq!(w.sounds.kind_name(before).as_deref(), Some("Explosion"));
    assert_eq!(
        w.sounds.kind_name(before + 1).as_deref(),
        Some("WaterShock"),
        "the burst's second event was not the shock"
    );
    let size = w.sounds.size(before + 1).expect("a stored size");
    let random = w.sounds.random(before + 1).expect("a stored draw");
    let route = Event::WaterShock.route(Who::NONE, size, random, 0.0);
    let layers = route.voices();
    assert!(!layers.is_empty(), "the shock named no layers");

    let m = drain(&mut w);
    let started = m.started_voices();
    let shock: Vec<_> = started
        .iter()
        .filter(|v| v.voice == Some(Voice::LightningWater))
        .collect();
    assert!(
        !shock.is_empty(),
        "a shock layer lost its name: {started:?}"
    );
    assert!(shock.iter().all(|v| v.preset == Preset::Electric));
    assert!(
        started.iter().any(|v| v.preset == Preset::Blast),
        "the Explosion event started no Blast voice"
    );

    // `start_voice` attenuates later starts of the same name by
    // `1 / sqrt(1 + 0.35 * recent)` (`c3e6031.pretty.js:8242`), so the last
    // layer is the third or later recent start.
    let near = 1.0 / (1.0 + 0.35 * (layers.len() as f32 - 1.0)).sqrt();
    let last = layers[layers.len() - 1].gain;
    // The bundle's water-shock arm carries `size` in the take count and the
    // per-layer gain, not as a second multiplier in `play`.
    let want = 0.2 * last * near;
    let g = gain(&m);
    assert!(
        in_level(g, 0.2, last * near),
        "gain {g} is not the lightning-water row ({want} expected, size {size})"
    );
}

/// The WaterShock magnitude is `min(40, max(6, round(cells / 24)))` over the
/// union water field (`c3e6031.pretty.js:19510`, constants `:19557-19561`).
/// A rectangular footprint covers an exact number of 8 px cells, so each case
/// pins one bound without copying the production formula: 72 -> 3 -> floor 6,
/// 288 -> 12, 300 -> 12.5 -> 13, 1008 -> 42 -> cap 40. The value comes from
/// the ring slot the real burst wrote, never from a local calculation.
#[test]
fn a_bursting_bolt_emits_the_cell_count_magnitude_at_every_bound() {
    for (cols, rows, want) in [(12, 6, 6.0), (24, 12, 12.0), (25, 12, 13.0), (36, 28, 40.0)] {
        let cells = cols * rows;
        let mut w = arena(vec![]);
        let at = Vec2 {
            x: 84.0 + (cols as f32 - 1.0) * TILE * 0.5,
            y: 84.0 + (rows as f32 - 1.0) * TILE * 0.5,
        };
        let half_w = cols as f32 * TILE * 0.5 - 1.0;
        let half_h = rows as f32 * TILE * 0.5 - 1.0;
        let mut t = world::mk_terrain(TerrainKind::Water, at, half_w);
        t.shape = Shape::Box {
            aspect: half_w / half_h,
        };
        w.terrains.push(t);
        w.rebuild_water();
        assert_eq!(
            w.water.cells(),
            cells,
            "fixture covered {actual} cells, not {cells}",
            actual = w.water.cells()
        );

        w.projectiles.push(plasma_bolt(at));
        let before = w.sounds.written();
        projectile_step::projectile_hits(&mut w, 0.016);
        // Re-recorded 2026-12-16 for the Explosion bridge: the burst now writes
        // Explosion first and WaterShock second, both from the one `explode`.
        assert_eq!(
            w.sounds.written(),
            before + 2,
            "the burst did not write Explosion plus WaterShock"
        );
        assert_eq!(w.sounds.kind_name(before).as_deref(), Some("Explosion"));
        assert_eq!(
            w.sounds.kind_name(before + 1).as_deref(),
            Some("WaterShock"),
            "the burst's second event was not the shock"
        );
        let size = w.sounds.size(before + 1).expect("a stored magnitude");
        assert_eq!(size, want, "{cells} cells emitted {size}, not {want}");
    }
}
