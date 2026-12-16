//! Per-brush headgear: the reference's `beanHeadgear` (`c3e6031.pretty.js:22213`), ported case by
//! case. This half holds the dispatch and the two pieces that are a single cut dome plus a brim;
//! `headgear_metal` holds the plumed helm and the headband, `headgear_fancy` the Roman crest, the
//! two hoods and the wizard's hat.
//!
//! The shader dispatches on the unit's *shape id*: a helmet and brim (soldiers, grenadiers), a
//! crest over a helm (Romans), a wide-brimmed hat (snipers), a hood (archers), a deep hood with
//! glowing eyes (necromancers), a crooked wizard's hat (mages), a steel helm with a gold plume
//! (knights), and a red headband with streaming tails (ninjas). Every other shape draws nothing.
//!
//! The ghost calls this with `kind & 63` after `g - (0, 1.27)` and skips it entirely for
//! `kind & 64` (`:22209`), so a unit that lost its hat dies hatless.
//!
//! Two things the shader reads from unit state are fixed here because a corpse has no pose:
//! `sway` (a hat's rock, `v_spring.x`) and `romanV` (`v_more.x`). Both are documented at
//! [`HAT_SWAY`] and [`ROMAN_V`].
//!
//! `sdEllipse(p, r) = 0` is exactly the true ellipse `|p/r| = 1`, since its `k0*(k0-1)` zeroes
//! there, so a contour built from a real ellipse samples the shader's own boundary. Only `smin`
//! is not reproduced: a smooth union is drawn as the two contours it joins.

use super::accents::{GRENADIER_HELMET, OL_BASE, SNIPER_HAT, SOLDIER_HELMET, STEEL};
use super::place::{Frame, Kit, inked, line};

/// The hat's rock, `v_spring.x` in the reference (`:22213`). A corpse has no spring state, so its
/// hat sits square on its head.
pub const HAT_SWAY: f32 = 0.0;
/// The Roman look a corpse wears, `v_more.x` in the reference (`:22213`). The sim carries no
/// `romanV`, so the reference's own default (bronze helm, red plume) is what a dead Roman shows.
pub const ROMAN_V: u8 = 0;

/// Which headgear a shape id draws, or `None` for the ~20 shapes the reference leaves bare.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gear {
    /// `shape == 0` or `8`: a dome and a brim line.
    Helmet,
    /// `shape == 7`: a crest or brush over a bronze or steel helm.
    Crest,
    /// `shape == 6`: a wide brim and a low crown.
    WideHat,
    /// `shape == 11`: a soft hood peaked at the back.
    Hood,
    /// `shape == 45`: a deep hood, its face in shadow, two eyes glowing out.
    DeepHood,
    /// `shape == 21`: a wide brim, a crooked cone, a gold band and a star.
    WizardHat,
    /// `shape == 19`: a steel helm with a gold plume.
    KnightHelm,
    /// `shape == 46`: a red headband, knotted, its tails streaming back.
    Headband,
}

impl Gear {
    /// The reference's dispatch, `beanHeadgear`'s own `if` chain (`:22213`).
    pub fn of(shape: u32) -> Option<Gear> {
        Some(match shape {
            0 | 8 => Gear::Helmet,
            7 => Gear::Crest,
            6 => Gear::WideHat,
            11 => Gear::Hood,
            45 => Gear::DeepHood,
            21 => Gear::WizardHat,
            19 => Gear::KnightHelm,
            46 => Gear::Headband,
            _ => return None,
        })
    }

    /// The colour a case names for itself, where it has one.
    fn kit(self, shape: u32) -> Option<Kit> {
        Some(match self {
            Gear::Helmet if shape == 0 => Kit::inked(SOLDIER_HELMET),
            Gear::Helmet => Kit::inked(GRENADIER_HELMET),
            _ => return None,
        })
    }
}

/// A corpse's hat: whether it has one, and which.
///
/// `kind` is the reference's `v_extra` for a ghost: the shape id in the low six bits, `+64` for a
/// unit that had lost its hat (`:27239`, tested at `:22209`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hat {
    pub gear: Option<Gear>,
    /// The shape id the gear was chosen from, so a helmet knows which colour it wears.
    pub shape: u32,
}

impl Hat {
    /// A ghost's hat for `kind`: `kind & 64` is the hatless bit (`:22209`).
    pub fn of_kind(kind: u32) -> Hat {
        let shape = kind & 63;
        Hat {
            gear: if kind & 64 != 0 {
                None
            } else {
                Gear::of(shape)
            },
            shape,
        }
    }
}

/// Whether a death in this sim should be hatless.
///
/// The reference sets `hatless` when a hat is knocked off (`:11289-11290`) and when a furry unit
/// is set alight (`:11070`, `look.fur`). The sim now carries the first as `Unit::hatless`
/// (`:11290`) and publishes it on the death effect; `burning` remains the second, so either makes
/// the corpse bare. The physical flying-hat pool is still absent. Re-recorded 2026-12-16.
///
/// The brushes that can lose a hat in the reference are the ones with both a hat branch and
/// `hat: true`: Soldier, Grenadier, Roman, Sniper, Archer, Mage, Knight and Ninja. Necromancer
/// declares `hat: false` (`:18352`) and is hooded either way, so the bit changes nothing there.
pub fn hatless(burning: f32, knocked_off: bool) -> bool {
    knocked_off || burning > 0.0
}

/// The reference's `kind` for a corpse: the shape id, `| 64` when it is hatless (`:27239`).
pub fn kind_of(shape: u32, burning: f32, knocked_off: bool) -> u32 {
    let base = shape & 63;
    if hatless(burning, knocked_off) {
        base | 64
    } else {
        base
    }
}

/// Paint one corpse's headgear, in the hat's own frame.
pub fn draw(sh: &mut rune::Shape, f: &Frame, hat: Hat, facing: f32, alpha: f32) {
    let Some(gear) = hat.gear else {
        return;
    };
    if alpha <= 0.0 || f.sy <= 0.0 {
        return;
    }
    let w = OL_BASE * f.sy;
    match gear {
        Gear::Helmet => helmet(sh, f, hat.shape, facing, alpha, w),
        Gear::WideHat => wide_hat(sh, f, facing, alpha, w),
        Gear::KnightHelm => super::headgear_metal::knight_helm(sh, f, facing, alpha, w),
        Gear::Headband => super::headgear_metal::headband(sh, f, facing, alpha),
        Gear::Crest => super::headgear_fancy::crest(sh, f, facing, alpha, w),
        Gear::Hood => super::headgear_fancy::hood(sh, f, facing, alpha, w, false),
        Gear::DeepHood => super::headgear_fancy::hood(sh, f, facing, alpha, w, true),
        Gear::WizardHat => super::headgear_fancy::wizard_hat(sh, f, facing, alpha, w),
    }
}

/// `beanHelmet`: `max(sdEllipse(g-(0,-1.92),(0.98,0.62)), g.y + 1.92)` and its brim line.
fn helmet(sh: &mut rune::Shape, f: &Frame, shape: u32, facing: f32, a: f32, w: f32) {
    let kit = Gear::Helmet.kit(shape).unwrap_or(Kit::inked(STEEL));
    // The dome is cut flat at `g.y + 1.92`, its own middle: the lower half is dropped.
    let mut pts = f.arc(
        facing,
        (0.0, -1.92),
        (0.98, 0.62),
        std::f32::consts::PI,
        std::f32::consts::TAU,
        14,
    );
    pts.push(f.map(facing, 0.98, -1.92));
    pts.push(f.map(facing, -0.98, -1.92));
    inked(sh, &pts, &kit, w, a);
    // `paint(acc, sdSegment(g, (-1.05,-1.92), (1.2,-1.92)) - 0.065, ..)`: the brim's ink line.
    let brim = [f.map(facing, -1.05, -1.92), f.map(facing, 1.2, -1.92)];
    line(sh, &brim, 0.13 * f.sy, rgba(super::INK, a));
}

/// `shape == 6`: a wide brim, then `max(crown, g.y + 2.05)` above it.
fn wide_hat(sh: &mut rune::Shape, f: &Frame, facing: f32, a: f32, w: f32) {
    let kit = Kit::inked(SNIPER_HAT);
    let brim = f.ellipse(facing, (0.0, -1.97), (1.55, 0.26), 24);
    inked(sh, &brim, &kit, 0.18 * f.sy, a);
    let mut pts = f.arc(
        facing,
        (0.0, -2.05),
        (0.7, 0.55),
        std::f32::consts::PI,
        std::f32::consts::TAU,
        14,
    );
    pts.push(f.map(facing, 0.7, -2.05));
    pts.push(f.map(facing, -0.7, -2.05));
    inked(sh, &pts, &kit, w, a);
}

fn rgba(c: (f32, f32, f32), a: f32) -> rune::Color {
    rune::Color {
        r: c.0,
        g: c.1,
        b: c.2,
        a,
    }
}
