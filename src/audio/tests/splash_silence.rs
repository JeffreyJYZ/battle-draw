//! Small `Splash` is silent for the bundle's brush set (`c3:7663-7670`).

use super::catalog::Event;
use super::presets::Preset;
use super::source::{Brush, Who};

/// `c3:7664` returns `[]` when `n <= 1.2`, `e >= 0` and
/// `E(e) || k(e) > 0 || A(e) || S(e)`. `E` is the people set minus Cavalry and
/// Ninja (`:7357-7368`, `:7392-7394`), `k` Giant/Dragon/Boar (`:7370-7375`),
/// `A` the mounted set (`:7377-7385`) and `S` Ape (`:7386-7388`).
#[test]
fn small_splash_is_silent_for_the_bundle_brush_set() {
    for brush in [
        Brush::Soldier,
        Brush::Sniper,
        Brush::Flamethrower,
        Brush::Grenadier,
        Brush::Archer,
        Brush::Roman,
        Brush::Knight,
        Brush::Mage,
        Brush::Cavalry,
        Brush::ApeCavalry,
        Brush::Horse,
        Brush::Giant,
        Brush::Dragon,
        Brush::Boar,
        Brush::Ape,
    ] {
        for n in [0.0, 0.6, 1.2] {
            let r = Event::Splash.route(Who::new(brush), n, 0.0, 0.0);
            assert!(!r.audible, "{brush:?} n={n} started a small splash");
            assert_eq!(r.voices().len(), 0, "{brush:?} n={n} kept a layer");
            assert_eq!(
                r.preset(),
                Preset::Splash,
                "{brush:?} lost the arm identity"
            );
        }
    }
}

/// The people set excludes Ninja (`:7393`) and does not include Piranha, Slime,
/// Rat, Zombie or scenery, so those still start the small splash layer.
#[test]
fn brushes_outside_the_set_keep_the_small_splash() {
    for brush in [
        Brush::Ninja,
        Brush::Piranha,
        Brush::Slime,
        Brush::Rat,
        Brush::Zombie,
        Brush::Hill,
    ] {
        let r = Event::Splash.route(Who::new(brush), 0.6, 0.0, 0.0);
        assert!(r.audible, "{brush:?} was silenced");
        assert_eq!(r.voices().len(), 1, "{brush:?} lost its layer");
        assert_eq!(r.voices()[0].preset, Preset::Splash);
    }
}

/// The bundle's `e < 0` branch and every `n > 1.2` arm stay audible; the big
/// arm keeps its `min(1.3, n / 2)` gain (`:7667-7668`).
#[test]
fn unknown_source_and_big_splash_stay_audible() {
    let none = Event::Splash.route(Who::NONE, 0.6, 0.0, 0.0);
    assert!(none.audible);
    assert_eq!(none.voices().len(), 1);
    assert!(
        (none.voices()[0].gain - 0.76).abs() < 1e-6,
        "small gain moved"
    );
    for brush in [Brush::Soldier, Brush::Ape] {
        let big = Event::Splash.route(Who::new(brush), 1.3, 0.0, 0.0);
        assert!(big.audible, "{brush:?} big arm was silenced");
        assert_eq!(big.voices().len(), 1);
        assert_eq!(big.voices()[0].preset, Preset::Splash);
        assert!((big.voices()[0].gain - 0.65).abs() < 1e-6, "big gain moved");
    }
}

/// Neighbouring arms keep their own presets and stay audible even for a brush
/// in the silence set.
#[test]
fn nearby_preset_voices_are_unchanged() {
    let soldier = Who::new(Brush::Soldier);
    for (e, preset) in [
        (Event::IceCrack, Preset::Splash),
        (Event::IceBreak, Preset::Splash),
        (Event::Steam, Preset::Splash),
        (Event::Tongue, Preset::Bite),
    ] {
        let r = e.route(soldier, 0.6, 0.0, 0.0);
        assert!(r.audible, "{e:?} moved with the Splash arm");
        assert_eq!(r.voices()[0].preset, preset, "{e:?} family moved");
    }
}
