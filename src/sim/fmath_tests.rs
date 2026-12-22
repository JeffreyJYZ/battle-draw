//! The shims against known hard inputs: large arguments that defeat naive range
//! reduction, a `hypot` that would overflow if squared first, `exp` at both ends
//! of the finite range, and `powf` on a negative base. The pinned bit patterns
//! are what catches a swapped or re-ported shim on one machine, since a shim
//! that silently calls `std` again would mostly agree with itself here.

use super::Det;

const PI: f32 = std::f32::consts::PI;
const TAU: f32 = std::f32::consts::TAU;

fn bits(x: f32) -> u32 {
    x.to_bits()
}

#[test]
fn identities_are_exact() {
    assert_eq!(0.0f32.det_sin(), 0.0);
    assert_eq!(0.0f32.det_cos(), 1.0);
    assert_eq!(0.0f32.det_tan(), 0.0);
    assert_eq!(0.0f32.det_exp(), 1.0);
    assert_eq!(3.0f32.det_hypot(4.0), 5.0);
    assert_eq!(2.0f32.det_powf(10.0), 1024.0);
    assert_eq!(2.0f32.det_powi(10), 1024.0);
    assert_eq!(2.0f32.det_powi(-2), 0.25);
    assert_eq!(0.0f32.det_atan2(0.0), 0.0);
}

#[test]
fn hard_inputs_keep_their_bits() {
    // A naive `x - k*TAU` reduction collapses on an argument this large; musl
    // does the full Payne-Hanek path, and these three pins are what notice if
    // the reduction is ever replaced by a cheaper one.
    assert_eq!(
        bits(1.0e9f32.det_sin()),
        0x3f0b_bc65,
        "sinf 1e9 = {}",
        1.0e9f32.det_sin()
    );
    assert_eq!(
        bits(1.0e9f32.det_cos()),
        0x3f56_7fc6,
        "cosf 1e9 = {}",
        1.0e9f32.det_cos()
    );
    assert_eq!(
        bits(1.0e9f32.det_tan()),
        0x3f26_c592,
        "tanf 1e9 = {}",
        1.0e9f32.det_tan()
    );
    // Just short of pi/2: the tangent is huge, not wrapped to the small side.
    #[allow(clippy::approx_constant)]
    // 1.5707 is deliberately just short of pi/2, not the constant.
    let near_half_pi = 1.5707f32;
    assert_eq!(bits(near_half_pi.det_tan()), 0x4622_4a9e);
    assert_eq!(bits((-3.7f32).det_sin()), 0x3f07_a358);
}

#[test]
fn atan2_covers_every_quadrant() {
    assert!((1.0f32.det_atan2(1.0) - PI / 4.0).abs() < 1e-7);
    assert!((1.0f32.det_atan2(-1.0) - 3.0 * PI / 4.0).abs() < 1e-7);
    assert!((-1.0f32.det_atan2(-1.0) + 3.0 * PI / 4.0).abs() < 1e-7);
    assert!((1.0f32.det_atan2(0.0) - PI / 2.0).abs() < 1e-7);
    assert_eq!(bits(1.0f32.det_atan2(-1.0)), 0x4016_cbe4);
    assert_eq!(bits((-0.5f32).det_atan2(0.25)), 0xbf8d_b70d);
}

#[test]
fn hypot_does_not_overflow_before_the_root() {
    // `sqrt(x*x + y*y)` overflows to infinity here; musl rescales first.
    let d = 1.0e30f32.det_hypot(1.0e30);
    assert!(d.is_finite() && d > 1.0e30, "{d}");
    assert_eq!(bits(d), 0x718e_cc90);
    // A tiny vector underflows to zero the naive way; this stays positive.
    assert!(1.0e-30f32.det_hypot(1.0e-30) > 0.0);
}

#[test]
fn hardware_sqrt_is_already_correctly_rounded() {
    // IEEE 754 requires square root to be correctly rounded, so `f32::sqrt` is
    // bit-identical on every conforming platform and stays out of the shim. The
    // pin documents the invariant; it is not exercising a port.
    assert_eq!(4.0f32.sqrt(), 2.0);
    assert_eq!(bits(2.0f32.sqrt()), 0x3fb5_04f3);
    assert!(1.0e-30f32.sqrt() > 0.0);
}

#[test]
fn exp_holds_at_both_ends_of_the_range() {
    // The last normal before the subnormal range: a naive exp flushes it to 0.
    let tiny = (-87.3f32).det_exp();
    assert!(tiny > 0.0 && tiny < 2.0 * f32::MIN_POSITIVE, "{tiny:e}");
    assert_eq!(bits(tiny), 0x0084_c38b);
    // Deep in the subnormals, still positive.
    let sub = (-88.0f32).det_exp();
    assert!(sub > 0.0 && sub < f32::MIN_POSITIVE, "{sub:e}");
    assert_eq!(bits(0.5f32.det_exp()), 0x3fd3_094c);
    assert_eq!(100.0f32.det_exp(), f32::INFINITY);
    // e^-100 is a subnormal, e^-110 underflows to zero.
    assert!((-100.0f32).det_exp() > 0.0);
    assert_eq!((-110.0f32).det_exp(), 0.0);
}

#[test]
fn powf_keeps_its_domain_edges() {
    assert_eq!(bits(1.1f32.det_powf(1.5)), 0x3f93_ac1b);
    // A negative base with a fractional exponent has no real answer.
    assert!((-8.0f32).det_powf(0.5).is_nan());
    assert_eq!(0.0f32.det_powf(0.0), 1.0);
}

#[test]
fn powi_agrees_with_repeated_multiplication() {
    let x = 1.1f32;
    assert_eq!(x.det_powi(5), x * x * x * x * x);
    assert_eq!(x.det_powi(2), x * x);
    assert_eq!(x.det_powi(0), 1.0);
    assert_eq!(3.0f32.det_powi(-1), 1.0 / 3.0);
    // Symmetric to the negative exponent, as `std` is.
    assert!((3.0f32.det_powi(-2) - 1.0 / 9.0).abs() < 1e-9);
}

#[test]
fn remainder_and_wrap_agree_with_the_euclidean_definition() {
    assert_eq!((-7.0f32).det_fmod(3.0), -1.0);
    assert_eq!((-7.0f32).det_rem_euclid(3.0), 2.0);
    assert_eq!(bits((-7.0f32).det_fmod(3.0)), 0xbf80_0000);
    assert_eq!(bits((-7.0f32).det_rem_euclid(3.0)), 0x4000_0000);
    // The shape the sim relies on for an angle difference.
    let d = (3.0f32 - -3.0 + PI).det_rem_euclid(TAU) - PI;
    assert!((-PI..=PI).contains(&d), "{d}");
    assert!((d.abs() - (TAU - 6.0)).abs() < 1e-6, "{d}");
}
