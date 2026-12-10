//! Deterministic `f32` mathematics for the simulation.
//!
//! Every transcendental in `src/sim/` goes through [`Det`]. `std`'s float
//! methods (`sin`, `cos`, `atan2`, `tan`, `hypot`, `exp`, `powf`) call the
//! platform's libm, and macOS's libm and glibc do not return the same last bits.
//! A battle is chaotic, so a one-ulp difference in an aim angle changes which
//! unit wins a coin-flip and the two fights diverge: the same drawing and seed
//! then ends at different ticks, or never ends at all.
//!
//! [`libm`] is a pure-Rust port of musl's libm, so every platform evaluates the
//! same bits with no SIMD and no system libm. The reference behaves the same
//! way: `Math.sin` in V8 is the fdlibm port, identical everywhere, which is why
//! a drawing made on one machine plays the same battle on another.
//!
//! What is deliberately not shimmed:
//!
//! - `abs`, `copysign`, `signum` are bit operations, exact everywhere.
//! - `sqrt` is required by IEEE 754 to be correctly rounded, so `f32::sqrt` is
//!   bit-identical on every conforming platform and compiles to a single
//!   hardware instruction. Routing it through a software port would buy no
//!   determinism and cost a call per unit per tick.
//! - `floor`, `ceil`, `round`, `trunc` are exact rounding, so hardware and musl
//!   agree bit for bit.
//! - `powi` is here anyway, as repeated squaring, because the same source can
//!   lower to a libcall on one target and unrolled multiplies on another.
//!
//! `f32 % f32` is LLVM's `frem`, which lowers to the platform's `fmodf`, so a
//! float remainder goes through [`Det::det_fmod`] or [`Det::det_rem_euclid`]
//! too.

/// Cross-platform `f32` arithmetic, one method per libm-dependent operation.
pub trait Det: Copy {
    fn det_sin(self) -> f32;
    fn det_cos(self) -> f32;
    fn det_tan(self) -> f32;
    fn det_atan2(self, x: f32) -> f32;
    fn det_hypot(self, y: f32) -> f32;
    fn det_exp(self) -> f32;
    fn det_powf(self, y: f32) -> f32;
    fn det_powi(self, n: i32) -> f32;
    fn det_fmod(self, y: f32) -> f32;
    fn det_rem_euclid(self, y: f32) -> f32;
}

impl Det for f32 {
    #[inline]
    fn det_sin(self) -> f32 {
        libm::sinf(self)
    }

    #[inline]
    fn det_cos(self) -> f32 {
        libm::cosf(self)
    }

    #[inline]
    fn det_tan(self) -> f32 {
        libm::tanf(self)
    }

    #[inline]
    fn det_atan2(self, x: f32) -> f32 {
        libm::atan2f(self, x)
    }

    #[inline]
    fn det_hypot(self, y: f32) -> f32 {
        libm::hypotf(self, y)
    }

    #[inline]
    fn det_exp(self) -> f32 {
        libm::expf(self)
    }

    #[inline]
    fn det_powf(self, y: f32) -> f32 {
        libm::powf(self, y)
    }

    /// Integer power by repeated squaring, so the result does not depend on how
    /// a target lowers the `powi` intrinsic. A negative exponent is the
    /// reciprocal of the positive one.
    fn det_powi(self, n: i32) -> f32 {
        let mut e = n.unsigned_abs();
        let mut base = self;
        let mut acc = 1.0f32;
        while e > 0 {
            if e & 1 == 1 {
                acc *= base;
            }
            base *= base;
            e >>= 1;
        }
        if n < 0 { 1.0 / acc } else { acc }
    }

    #[inline]
    fn det_fmod(self, y: f32) -> f32 {
        libm::fmodf(self, y)
    }

    /// `std`'s `rem_euclid` shape, with the remainder itself made deterministic.
    fn det_rem_euclid(self, y: f32) -> f32 {
        let r = libm::fmodf(self, y);
        if r < 0.0 { r + libm::fabsf(y) } else { r }
    }
}

#[cfg(test)]
#[path = "fmath_tests.rs"]
mod tests;
