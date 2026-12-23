//! Event coverage: every switch case maps onto a preset, the reference's silent
//! cases stay silent, and the brush-conditional arms pick by source.

use super::catalog::{ALL, ALWAYS_SILENT, Event};
use super::mixer::Mixer;
use super::presets::Preset;
use super::source::{Brush, Who};
use super::*;

/// The discriminant order is the table's order; the ring indexes by it.
#[test]
fn all_events_are_listed_in_order() {
    assert_eq!(ALL.len(), 46);
    for (i, e) in ALL.iter().enumerate() {
        assert_eq!(*e as usize, i, "{e:?} out of order");
    }
}

/// The four cases whose every named voice is empty stay silent for every source.
#[test]
fn unconditional_silences_stay_silent() {
    for e in ALWAYS_SILENT {
        for who in [Who::NONE, Who::new(Brush::Soldier), Who::new(Brush::Dragon)] {
            assert!(
                !e.route(who, 1.0, 0.0, 0.0).audible,
                "{e:?} played for {who:?}"
            );
        }
    }
}

/// Every other event has at least one audible source: an unknown one never
/// applies a brush-conditional silence.
#[test]
fn every_other_event_has_an_audible_source() {
    for e in ALL {
        if ALWAYS_SILENT.contains(&e) {
            continue;
        }
        assert!(
            e.route(Who::NONE, 1.0, 0.0, 0.0).audible,
            "{e:?} never plays"
        );
    }
}

/// A silent event starts no voice at all, even with the pool empty and the window open.
#[test]
fn silent_events_start_no_voice() {
    let mut m = Mixer::new();
    for e in ALWAYS_SILENT {
        m.play_event(e, 1.0, 0.0, 1.0);
    }
    assert_eq!(m.played(), 0, "a silent event started a voice");
    assert_eq!(m.live_voices(), 0);
}

/// The brush chooses the voice: a Soldier's Strike is the (empty) bare punch,
/// a Zombie's is the recorded bite.
#[test]
fn soldier_and_zombie_strikes_select_different_presets() {
    let soldier = Event::Strike.route(Who::new(Brush::Soldier), 1.0, 0.0, 0.0);
    let zombie = Event::Strike.route(Who::new(Brush::Zombie), 1.0, 0.0, 0.0);
    assert_eq!(soldier.preset(), Preset::Hit, "Soldier: default punch");
    assert_eq!(zombie.preset(), Preset::Bite, "Zombie: zombie-bite");
    assert_ne!(soldier.preset(), zombie.preset());
}

/// A Giant's death names only empty voices; a Soldier's is the recorded thud.
#[test]
fn a_giant_death_is_silent_and_a_soldier_death_is_not() {
    let giant = Event::Death.route(Who::new(Brush::Giant), 1.0, 0.0, 0.0);
    let soldier = Event::Death.route(Who::new(Brush::Soldier), 1.0, 0.0, 0.0);
    assert!(!giant.audible, "Giant death played");
    assert!(soldier.audible, "Soldier death did not play");
}

/// The brush-conditional silences the reference has (`:7489-7661`).
#[test]
fn the_brush_conditional_silences_match_the_reference() {
    let r = |e: Event, b: Brush| e.route(Who::new(b), 1.0, 0.0, 0.0).audible;
    assert!(!r(Event::Flame, Brush::Soldier));
    assert!(r(Event::Flame, Brush::Dragon));
    assert!(!r(Event::Strike, Brush::Knight));
    assert!(!r(Event::Strike, Brush::Dragon));
    assert!(!r(Event::Death, Brush::Slime));
    let mut prop = Who::new(Brush::Hill);
    prop.prop = true;
    assert!(!Event::Death.route(prop, 1.0, 0.0, 0.0).audible);
    assert!(!r(Event::Hop, Brush::Soldier));
    assert!(r(Event::Hop, Brush::Slime));
    assert!(!r(Event::Cough, Brush::Zombie));
    assert!(r(Event::Cough, Brush::Soldier));
    assert!(!r(Event::Charge, Brush::Cavalry));
    assert!(r(Event::Charge, Brush::Alligator));
}

/// A silenced arm reaches the mixer as no voice; an audible one starts.
#[test]
fn a_silenced_brush_starts_no_voice() {
    let mut m = Mixer::new();
    m.play_event_from(Event::Death, Who::new(Brush::Giant), 1.0, 0.0, 1.0, 0.0);
    assert_eq!(m.played(), 0, "Giant death started a voice");
    m.play_event_from(Event::Death, Who::new(Brush::Soldier), 1.0, 0.0, 1.0, 0.0);
    assert_eq!(m.played(), 1, "Soldier death started nothing");
}

/// Whether this event's voices carry a per-second budget. A budgeted name may
/// lose its first draw: `gator-hiss` is 0.3 starts/s (`:7277`), so asked 1
/// passes only 30% of draws (`:8228-8237`).
fn budgeted(sfx: Sfx) -> bool {
    sfx.event()
        .route(Who::NONE, 1.0, 0.0, 0.0)
        .voices()
        .iter()
        .any(|l| {
            l.voice
                .and_then(super::voice::Voice::gate)
                .is_some_and(|g| super::names::GATES[g as usize].per_second.is_some())
        })
}

/// Every sound the sim can emit resolves to an event that plays for an unknown
/// source, and starts (budgeted names at most once, and maybe not this draw).
#[test]
fn every_sfx_the_sim_can_emit_plays() {
    for sfx in [
        Sfx::MeleeHit,
        Sfx::Death,
        Sfx::Launch,
        Sfx::Bow,
        Sfx::BowDraw,
        Sfx::Ricochet,
        Sfx::ArrowHit,
        Sfx::Step,
        Sfx::Charge,
        Sfx::Ignite,
        Sfx::Trample,
        Sfx::Hurt,
        Sfx::Flame,
        Sfx::Hop,
        Sfx::HatOff,
        Sfx::Cough,
        Sfx::Land,
        Sfx::Flop,
        Sfx::Splash,
        Sfx::Split,
        Sfx::Explosion,
        Sfx::MineArm,
        Sfx::Slip,
        Sfx::IceCrack,
        Sfx::IceBreak,
    ] {
        assert!(
            sfx.event().route(Who::NONE, 1.0, 0.0, 0.0).audible,
            "{sfx:?}"
        );
        let mut m = Mixer::new();
        m.play(sfx);
        if budgeted(sfx) {
            assert!(m.played() <= 1, "{sfx:?} started more than one voice");
        } else {
            assert_eq!(m.played(), 1, "{sfx:?} started nothing");
        }
    }
}

/// The step voice follows the brush, and water overrides it (`:8425-8447`).
#[test]
fn the_step_voice_follows_the_brush() {
    let p = |b: Brush| Event::Step.route(Who::new(b), 1.0, 0.0, 0.0).preset();
    assert_eq!(p(Brush::Soldier), Preset::Step);
    assert_eq!(p(Brush::Boar), Preset::StepHeavy);
    assert_eq!(p(Brush::Cavalry), Preset::StepGallop);
    assert_eq!(p(Brush::Rat), Preset::StepRat);
    assert_eq!(p(Brush::Ape), Preset::StepApe);
    let mut wet = Who::new(Brush::Soldier);
    wet.wet = true;
    assert_eq!(
        Event::Step.route(wet, 1.0, 0.0, 0.0).preset(),
        Preset::StepWade
    );
}

/// Two family choices recorded as inert in PARITY row 80 have no ring entry.
/// Re-recorded 2026-12-16 with the hat knock-off arm: `Sfx::HatOff` now bridges
/// the existing `Event::HatOff`, which already routes to the Arrow preset, so
/// the sound is no longer unreachable. `Sfx::Throw` now bridges `Event::Throw`
/// for the Grenadier and the Giant, so it is not inert either. Re-recorded
/// 2026-12-23 with the Archer brain: `Sfx::BowDraw` bridges `Event::BowDraw` for
/// the bow-draw timer (`c3:22414-22415`). Listing every variant pins the claim.
#[test]
fn no_sfx_reaches_the_remaining_inert_family_choices() {
    let inert = [Event::ChestBeat, Event::Descend];
    let mapped = [
        Sfx::MeleeHit,
        Sfx::Death,
        Sfx::Launch,
        Sfx::Throw,
        Sfx::Bow,
        Sfx::BowDraw,
        Sfx::Ricochet,
        Sfx::Block,
        Sfx::ArrowHit,
        Sfx::Impact,
        Sfx::Spawn,
        Sfx::UiClick,
        Sfx::Victory,
        Sfx::Step,
        Sfx::Charge,
        Sfx::Ignite,
        Sfx::Trample,
        Sfx::Hurt,
        Sfx::Flame,
        Sfx::Hop,
        Sfx::HatOff,
        Sfx::Cough,
        Sfx::Raise,
        Sfx::Teleport,
        Sfx::Land,
        Sfx::Flop,
        Sfx::Splash,
        Sfx::Steam,
        Sfx::Split,
        Sfx::WaterShock,
        Sfx::Explosion,
        Sfx::MineArm,
        Sfx::Slip,
        Sfx::IceCrack,
        Sfx::IceBreak,
    ];
    for sfx in mapped {
        assert!(
            !inert.contains(&sfx.event()),
            "{sfx:?} reaches an inert family choice"
        );
    }
}

/// Grouping: the reference's perceptually similar voices share one preset.
#[test]
fn similar_reference_sounds_share_a_preset() {
    let p = |e: Event| e.route(Who::NONE, 1.0, 0.0, 0.0).preset();
    // Strike kinds: a sword, a bullet impact and a club are all a hit.
    assert_eq!(p(Event::Strike), p(Event::BulletHit));
    // Death kinds: a death, a flop and a landing are one thud.
    assert_eq!(p(Event::Death), p(Event::Flop));
    assert_eq!(p(Event::Death), p(Event::Land));
    // Splash kinds: water, steam and ice share the wet burst.
    assert_eq!(p(Event::Splash), p(Event::Steam));
    assert_eq!(p(Event::Splash), p(Event::IceBreak));
    // Roar kinds: a dragon, a chest beat and a landing roar are one call.
    assert_eq!(p(Event::Roar), p(Event::ChestBeat));
    assert_eq!(p(Event::Roar), p(Event::Descend));
    // Spell kinds: a spell and a teleport share the rising shimmer; lightning
    // is its own source and no longer rides the chime (`c3:7238-7243`).
    assert_eq!(p(Event::Spell), p(Event::Teleport));
    assert_ne!(p(Event::Spell), p(Event::Lightning));
    assert_eq!(p(Event::Lightning), Preset::Electric);
}
