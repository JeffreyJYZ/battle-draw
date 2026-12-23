//! Puff geometry against the bundle's own formulas: position, size and alpha at three ages.

use super::puffs::{
    DUST_QUADS, PHASE_RATE, Quad, SMOKE_QUADS, SPRAY_QUADS, TRAIL_MAX, dust, smoke_alpha,
    smoke_quads, smoke_radius, spray, trail,
};

fn close(got: f32, want: f32) {
    assert!((got - want).abs() < 1e-4, "{got} != {want}");
}

/// `writeLandingDust` (`:27818-27837`) at `o = 0`, `0.5`, `1`: six quads, size
/// `(3.5+4c-0.8q)*size`, alpha `1-o` (`:27820-27835`).
#[test]
fn dust_matches_the_bundle_at_three_ages() {
    let mut q = [Quad::default(); DUST_QUADS];
    assert_eq!(dust(100.0, 200.0, 2.0, 0.0, 0, &mut q), DUST_QUADS);
    close(q[0].x, 92.0);
    close(q[0].y, 196.0);
    close(q[0].size, 7.0);
    close(q[0].alpha, 1.0);
    dust(100.0, 200.0, 2.0, 0.275, 0, &mut q);
    close(q[0].x, 71.0);
    close(q[0].y, 188.5);
    close(q[0].size, 13.0);
    close(q[0].alpha, 0.5);
    dust(100.0, 200.0, 2.0, 0.55, 0, &mut q);
    close(q[0].x, 64.0);
    close(q[0].y, 186.0);
    close(q[0].size, 15.0);
    close(q[0].alpha, 0.0);
}

/// `writeExitSpray` (`:27839-27862`) at `r = 0`, `0.5`, `1`: six quads, radial
/// `(3+(10+10c)h)*size`, drop `-8+10r^2*size`, alpha `1-r^2` (`:27841-27860`).
#[test]
fn spray_matches_the_bundle_at_three_ages() {
    let mut q = [Quad::default(); SPRAY_QUADS];
    assert_eq!(spray(0.0, 0.0, 0.0, 1.0, 0.0, 0.35, 0, &mut q), SPRAY_QUADS);
    close(q[0].x, 2.844393);
    close(q[0].y, -8.953641);
    close(q[0].size, 2.690367);
    close(q[0].alpha, 1.0);
    spray(0.0, 0.0, 0.0, 1.0, 0.175, 0.35, 0, &mut q);
    close(q[0].x, 16.509498);
    close(q[0].y, -11.035146);
    close(q[0].size, 1.883257);
    close(q[0].alpha, 0.75);
    spray(0.0, 0.0, 0.0, 1.0, 0.35, 0.35, 0, &mut q);
    close(q[0].x, 21.064533);
    close(q[0].y, -5.062314);
    close(q[0].size, 1.076147);
    close(q[0].alpha, 0.0);
}

/// `writeSmokeTrail` (`:27106-27134`): count `round(size/2.5)` clamped `1..16` at `:27108`,
/// sub-puffs spread along the stored angle (`:27119-27122`).
#[test]
fn trail_matches_the_bundle_at_three_ages() {
    let mut q = [Quad::default(); TRAIL_MAX];
    assert_eq!(
        trail(0.0, 0.0, std::f32::consts::FRAC_PI_4, 10.0, 0.35, &mut q),
        4
    );
    close(q[0].x, 0.734383);
    close(q[0].y, -10.966616);
    close(q[0].size, 2.56);
    close(q[0].alpha, 0.5625);
    trail(0.0, 0.0, std::f32::consts::FRAC_PI_4, 10.0, 0.7, &mut q);
    close(q[0].x, 0.672458);
    close(q[0].y, -12.561545);
    close(q[0].size, 2.957645);
    close(q[0].alpha, 0.25);
    trail(0.0, 0.0, std::f32::consts::FRAC_PI_4, 10.0, 1.05, &mut q);
    close(q[0].x, 0.624941);
    close(q[0].y, -13.785377);
    close(q[0].size, 3.262769);
    close(q[0].alpha, 0.0625);
}

/// The count rule (`:27108`) bounds every length to 1..16.
#[test]
fn the_trail_count_is_bounded_and_lies_along_the_angle() {
    let mut q = [Quad::default(); TRAIL_MAX];
    assert_eq!(trail(0.0, 0.0, 0.0, 0.1, 0.7, &mut q), 1);
    assert_eq!(trail(0.0, 0.0, 0.0, 2.5, 0.7, &mut q), 1);
    assert_eq!(trail(0.0, 0.0, 0.0, 5.0, 0.7, &mut q), 2);
    assert_eq!(trail(0.0, 0.0, 0.0, 1000.0, 0.7, &mut q), TRAIL_MAX);
    // Age 0 has no alpha, so the bundle draws nothing; at 0.7 s the spread is exact.
    assert_eq!(trail(0.0, 0.0, 0.0, 10.0, 0.0, &mut q), 0);
    let angle = std::f32::consts::FRAC_PI_4;
    let n = trail(0.0, 0.0, angle, 10.0, 0.7, &mut q);
    assert_eq!(n, 4);
    let (sn, cs) = angle.sin_cos();
    let d = (0.7f32 / 1.4).sqrt();
    for (i, quad) in q[..n].iter().enumerate() {
        let ax = quad.x - 0.0;
        let ay = quad.y + 8.0 + 8.0 * d;
        let along = ax * cs + ay * sn;
        let across = -ax * sn + ay * cs;
        close(along, ((i as f32 + 0.5) / 4.0) * 10.0);
        assert!(across.abs() <= 3.0 * d + 1e-4, "wobble off the axis");
    }
}

/// A puff's orientation is the depth key the bundle passes as `v_extra`, and the `Smoke` sprite
/// turns its five lobes by `phase * 6` (`:25013`). Two quads with different keys must therefore
/// present different shapes, and the same key the same shape.
#[test]
fn the_puff_orientation_follows_the_stored_angle() {
    // The stored angle reaches the sprite through the sub-quad's position, and the phase through
    // the lobed contour: verify both, since either can silently go constant.
    let mut a = [Quad::default(); TRAIL_MAX];
    let mut b = [Quad::default(); TRAIL_MAX];
    let n = trail(0.0, 0.0, 0.0, 10.0, 0.7, &mut a);
    let m = trail(0.0, 0.0, std::f32::consts::FRAC_PI_2, 10.0, 0.7, &mut b);
    assert_eq!(n, m, "the trail's count followed the angle");
    assert!(
        (a[0].x - b[0].x).abs() > 1.0,
        "two angles drew the same sub-quad"
    );
    // The phase is the entry's depth key, and it differs per sub-quad and per anchor.
    assert!(
        a[0].phase != a[1].phase,
        "the sub-quads share one depth key"
    );
    // The sprite turns by `phase`: two phases give two different radii at the same angle.
    let r0 = smoke_radius(0.0, 0.0);
    let r1 = smoke_radius(0.0, 0.5);
    assert!((r0 - r1).abs() > 1e-3, "the sprite ignored its phase");
    // And the lobe count is the shader's five: a half turn mirrors it.
    let half = smoke_radius(std::f32::consts::PI, 0.0);
    assert!((r0 - half).abs() < 1e-5, "the sprite is not five-lobed");
    // The phase's rate is `6.0`, so a phase step of `TAU/6` is a full turn of the lobes.
    let turned = smoke_radius(0.0, std::f32::consts::TAU / PHASE_RATE);
    assert!((r0 - turned).abs() < 1e-4, "the phase's rate drifted");
}

/// The `Smoke` sprite is a soft disc, not a square: its half-alpha contour lies inside the quad at
/// every angle, and it is not axis-aligned (`:25013`).
#[test]
fn the_smoke_sprite_is_a_lobed_disc() {
    let mut radii = Vec::new();
    for i in 0..64 {
        let ang = std::f32::consts::TAU * i as f32 / 64.0;
        radii.push(smoke_radius(ang, 0.0));
    }
    assert!(
        radii.iter().all(|&r| r > 0.4 && r < 1.0),
        "the sprite left its quad"
    );
    let widest = radii.iter().copied().fold(0.0f32, f32::max);
    let narrowest = radii.iter().copied().fold(f32::MAX, f32::min);
    assert!(
        widest - narrowest > 0.1,
        "the sprite has no lobes: {widest} vs {narrowest}"
    );
    // `smoke_alpha` is its own alpha function: full at the middle, zero outside the quad.
    assert!(smoke_alpha(0.0, 0.0, 0.0) > 0.5, "the sprite is hollow");
    assert_eq!(smoke_alpha(1.5, 1.5, 0.0), 0.0, "the sprite leaked outside");
}

/// The generic smoke arm (`:27053-27077`) at ages `0`, `0.5` and past its
/// window: three sub-quads, each delayed by `0.07` and normalised over `0.9`.
#[test]
fn the_smoke_arm_matches_the_bundle() {
    let mut q = [Quad::default(); SMOKE_QUADS];
    assert_eq!(
        smoke_quads(0.0, 0.0, 0.0, 1.0, 0.0, 0, &mut q),
        1,
        "only the first sub-quad is inside the age window at 0"
    );
    close(q[0].x, 3.0);
    close(q[0].y, -8.0);
    close(q[0].size, 3.0);
    close(q[0].alpha, 0.0);
    assert_eq!(smoke_quads(0.0, 0.0, 0.0, 1.0, 0.5, 0, &mut q), 3);
    close(q[0].x, 9.708204);
    close(q[0].y, -15.777779);
    close(q[0].size, 6.3333335);
    close(q[0].alpha, 0.4444444);
    assert_eq!(q[0].phase, 0.0);
    assert_eq!(
        smoke_quads(0.0, 0.0, 0.0, 1.0, 1.2, 0, &mut q),
        0,
        "drawn past its 1.1 window"
    );
}
