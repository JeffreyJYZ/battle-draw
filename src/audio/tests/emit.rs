//! Emitter-driven sound tests: the sim's own function must start the voice and
//! compute its level, not merely name a preset in a table.
//!
//! The older suites drive the mixer with synthetic sources (`Who::NONE`) that no
//! sim path produces, so they prove a route exists rather than that play reaches
//! it. These drive `attack`, `damage` and `split_slime` and read the mixer's own
//! started voices and gain; `emit_ranged` does the same for projectiles.

use crate::audio::Mixer;
use crate::audio::presets::Preset;
use crate::audio::voice::Voice;
use crate::sim::defs::index_of;
use crate::sim::world::{self, Unit, World};
use crate::sim::{attack, damage, specials_apply};
use crate::types::Vec2;

pub(super) fn unit(name: &str, team: u8, x: f32) -> Unit {
    world::mk_unit(team as u32, team, index_of(name), Vec2 { x, y: 300.0 })
}

/// A victim that cannot die from the blow under test and whose `Hurt` arm names
/// nothing (`arms::hurt`'s final branch), so the mixer sees one voice.
pub(super) fn fat_rat() -> Unit {
    let mut u = unit("Rat", 1, 140.0);
    u.hp = u.max_hp * 20.0;
    u
}

pub(super) fn arena(units: Vec<Unit>) -> World {
    let mut w = World::new(1000.0, 600.0, 0x5eed);
    w.units = units;
    w
}

/// Drain the ring into a recording mixer: the started log is what a test reads.
pub(super) fn drain(w: &mut World) -> Mixer {
    let mut m = Mixer::new();
    m.set_recording(true);
    w.sounds.drain_into(&mut m);
    m
}

/// The gain of the last voice the drain started.
pub(super) fn gain(m: &Mixer) -> f32 {
    m.last_voice().expect("no voice started").0
}

/// `row volume × layer gain × jitter(0.85..1.15)`, the mixer's gain. The
/// bundle folds event size into the arm's gain, so `play` adds no size factor
/// (`c3e6031.pretty.js:7422-7438`, `:8533-8536`).
pub(super) fn in_level(g: f32, volume: f32, layer_gain: f32) -> bool {
    let centre = volume * layer_gain;
    (centre * 0.85..=centre * 1.15).contains(&g)
}

#[test]
fn every_named_melee_arm_sounds_with_its_own_preset() {
    // Attacker, the voice its arm names, and the preset that voice collapses to.
    for (attacker, voice, preset) in [
        ("Roman", Voice::Spear, Preset::Hit),
        ("Zombie", Voice::ZombieBite, Preset::Bite),
        ("Cheetah", Voice::CheetahBite, Preset::Bite),
        ("Ape", Voice::ApeSmash, Preset::Heavy),
        ("Rat", Voice::RatBite, Preset::Bite),
        ("Alligator", Voice::GatorBite, Preset::Bite),
        ("Piranha", Voice::PiranhaBite, Preset::Bite),
        ("Snake", Voice::SnakeBite, Preset::Bite),
    ] {
        let mut w = arena(vec![unit(attacker, 0, 100.0), fat_rat()]);
        attack::attack(&mut w, 0, Some(1));
        let m = drain(&mut w);
        let started = m.started_voices();
        assert!(
            started.iter().any(|v| v.voice == Some(voice)),
            "{attacker} strike named no {voice:?}: {started:?}"
        );
        // A gated animal call may outrank the base voice, so check the preset
        // on the named base voice rather than whichever layer started first.
        assert_eq!(
            started
                .iter()
                .find(|v| v.voice == Some(voice))
                .expect("the named voice did not start")
                .preset,
            preset,
            "{attacker} strike started the wrong preset"
        );
    }
}

/// The strike arms whose only voices are empty in the reference bank
/// (`AUDIO.md` §2): a slime and a bare punch. They stay silent exactly as
/// upstream, and wiring the emitter must not invent a sound for them.
#[test]
fn empty_bank_melee_arms_stay_silent() {
    for attacker in ["Slime", "Necromancer"] {
        let mut w = arena(vec![unit(attacker, 0, 100.0), fat_rat()]);
        attack::attack(&mut w, 0, Some(1));
        let m = drain(&mut w);
        assert_eq!(
            m.played(),
            0,
            "{attacker} strike made a sound its bank cannot supply"
        );
    }
}

/// A Dragon's strike names only `bite-big` + `smash`, both empty, so the blow is
/// silent; its melee breath is the only sound it makes (`:1855`, size 3).
#[test]
fn a_dragon_breath_sounds_but_its_bite_does_not() {
    let mut w = arena(vec![unit("Dragon", 0, 100.0), fat_rat()]);
    attack::attack(&mut w, 0, Some(1));
    let m = drain(&mut w);
    let started = m.started_voices();
    assert_eq!(started.len(), 1, "dragon strike: {started:?}");
    assert_eq!(started[0].preset, Preset::Fire);
}

/// Hurt carries `M / maxHp` (`c3:11021`): a scratch sits near the Voice row, a
/// killing blow near the Thud row, and the two levels never meet.
#[test]
fn a_scratch_and_a_killing_blow_do_not_share_a_level() {
    let mut w = arena(vec![unit("Soldier", 1, 100.0)]);
    let max = w.units[0].max_hp;
    damage::apply(&mut w, 0, max * 0.15, -1);
    let scratch = drain(&mut w);
    assert_eq!(
        scratch.started_voices().last().unwrap().preset,
        Preset::Voice
    );

    let mut w = arena(vec![unit("Soldier", 1, 100.0)]);
    let max = w.units[0].max_hp;
    let radius = w.units[0].radius;
    damage::apply(&mut w, 0, max * 2.0, -1);
    let kill = drain(&mut w);
    assert_eq!(kill.started_voices().last().unwrap().preset, Preset::Thud);

    let (s, k) = (gain(&scratch), gain(&kill));
    assert!(in_level(s, 0.055, 1.0), "scratch gain {s}");
    // `death` layer gain is `min(1.1, 0.4 + 0.3n)` with `n = radius / 9`.
    let death_gain = (0.4 + 0.3 * (radius / 9.0)).min(1.1);
    assert!(in_level(k, 0.20, death_gain), "killing-blow gain {k}");
    assert!(k > s * 2.0, "scratch {s} vs killing blow {k}");
}

/// Death carries `radius / 9` (`c3:6634`), so the same `death` voice is quieter
/// on a smaller body.
#[test]
fn death_level_scales_with_the_body_radius() {
    let mut small = unit("Soldier", 1, 100.0);
    small.radius = 4.0;
    let mut w = arena(vec![small]);
    damage::apply(&mut w, 0, 10_000.0, -1);
    let quiet = gain(&drain(&mut w));

    let mut large = unit("Soldier", 1, 100.0);
    large.radius = 16.0;
    let mut w = arena(vec![large]);
    damage::apply(&mut w, 0, 10_000.0, -1);
    let loud = gain(&drain(&mut w));

    assert!(
        loud > quiet * 1.2,
        "radius-4 death {quiet} is not quieter than radius-16 {loud}"
    );
}

/// An Archer's launch is `Bow` (`c3:22398`), which routes to the Arrow preset;
/// the rifle row must never start for it.
#[test]
fn an_archer_fires_the_arrow_preset_not_the_shot() {
    let mut w = arena(vec![unit("Archer", 0, 100.0), unit("Soldier", 1, 400.0)]);
    w.units[0].react_target = Some(1);
    w.units[0].react = 0.0;
    // The Archer's own brain is its launch path; step until the arrow exists.
    for _ in 0..240 {
        w.tick += 1;
        w.time += 1.0 / 60.0;
        crate::sim::step::step(&mut w, 0, Some(1), None, 1.0 / 60.0);
        if !w.projectiles.is_empty() {
            break;
        }
    }
    assert!(!w.projectiles.is_empty(), "the Archer never fired");
    let m = drain(&mut w);
    let started = m.started_voices();
    assert_eq!(started.last().expect("no voice").preset, Preset::Arrow);
    assert!(
        started.iter().all(|v| v.preset != Preset::Shot),
        "the Archer launched the rifle preset"
    );
    assert!(in_level(gain(&m), 0.20, 1.0), "bow gain {}", gain(&m));
}

/// A split emits `Split` at `radius / definition radius` (`c3:19023-19029`),
/// but the bundle's arm carries that size in `R(n)` only, with gain 1
/// (`c3:7683-7684`). Both generations therefore sound at the same row level.
#[test]
fn a_slime_split_sounds_and_scales_by_generation() {
    let mut fresh = unit("Slime", 1, 100.0);
    fresh.hp = fresh.max_hp * 0.2;
    let mut w = arena(vec![fresh]);
    specials_apply::split_slime(&mut w, 0);
    let m = drain(&mut w);
    assert_eq!(
        m.started_voices().last().unwrap().voice,
        Some(Voice::SlimeSplit)
    );
    let first = gain(&m);

    let mut child = unit("Slime", 1, 100.0);
    child.hp = child.max_hp * 0.2;
    child.split = 1;
    child.radius *= std::f32::consts::FRAC_1_SQRT_2;
    let mut w = arena(vec![child]);
    specials_apply::split_slime(&mut w, 0);
    let second = gain(&drain(&mut w));

    assert!(
        (first - second).abs() < 1e-4,
        "first split {first} differs from a child's {second}: size belongs to R(n), not gain"
    );
}
