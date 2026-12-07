//! `#result`'s entry animation, exactly as `1ba73cf.js` declares it.

use super::*;

/// Extracted: `#result`'s `result-in` is 0.35 s, `cubic-bezier(.3,1.6,.6,1)`, from
/// `opacity: 0` and `scale(.6)` (`1ba73cf.js`). y1 = 1.6 is what makes the screen pop past
/// its final size instead of landing flat.
#[test]
fn result_in_is_the_reference_keyframe() {
    let (effect, curve) = result_in();
    assert_eq!(
        curve,
        rune::Curve::tween(0.35, rune::Easing::cubic(0.3, 1.6, 0.6, 1.0))
    );
    let (_, fast) = result_in_with(0.1);
    assert_ne!(fast, curve, "duration is not carried");

    // The reference starts at scale .6 and opacity 0. kit_rules clamps scale to
    // [0.9, 1.1] without allow_small_scale, so an unclamped .6 proves the flag is set.
    let enter = effect.insertion.kit_rules(false);
    assert_eq!(enter.scale, 0.6, "scale .6 was clamped away");
    assert_eq!(enter.opacity, 0.0, "not fading in from zero");
}
