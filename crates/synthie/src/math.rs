//! Transcendental math wrappers.
//!
//! Under the `std` feature these delegate to the native `f32` methods (which in
//! turn call the platform libm or use hardware instructions).  Without `std` they
//! call into the `libm` crate, which is `no_std`-compatible and ships its own
//! portable implementations.
//!
//! For `no_std` builds, enable the `libm` feature alongside disabling `std`:
//! `--no-default-features --features libm`

#[cfg(all(not(feature = "std"), not(feature = "libm")))]
compile_error!(
    "Either the `std` or `libm` feature must be enabled. \
     For no_std targets, use: --no-default-features --features libm"
);

#[cfg(feature = "std")]
/// Backend that delegates to the inherent `f32` methods of `std`.
mod imp {
    /// Sine of `x` radians.
    #[inline]
    pub fn sinf(x: f32) -> f32 {
        x.sin()
    }
    /// Tangent of `x` radians; unbounded near odd multiples of pi/2.
    #[inline]
    pub fn tanf(x: f32) -> f32 {
        x.tan()
    }
    /// `e` raised to the power `x`.
    #[inline]
    pub fn expf(x: f32) -> f32 {
        x.exp()
    }
    /// `base` raised to the power `exp`.
    #[inline]
    pub fn powf(base: f32, exp: f32) -> f32 {
        base.powf(exp)
    }
    /// Non-negative square root of `x`; `NaN` for negative `x`.
    #[inline]
    pub fn sqrtf(x: f32) -> f32 {
        x.sqrt()
    }
    /// Sine and cosine of `x` radians, as `(sin, cos)`.
    #[inline]
    pub fn sin_cos(x: f32) -> (f32, f32) {
        x.sin_cos()
    }
}

#[cfg(not(feature = "std"))]
/// Backend that delegates to the portable `no_std` implementations in [`libm`].
mod imp {
    /// Sine of `x` radians.
    #[inline]
    pub fn sinf(x: f32) -> f32 {
        libm::sinf(x)
    }
    /// Tangent of `x` radians; unbounded near odd multiples of pi/2.
    #[inline]
    pub fn tanf(x: f32) -> f32 {
        libm::tanf(x)
    }
    /// `e` raised to the power `x`.
    #[inline]
    pub fn expf(x: f32) -> f32 {
        libm::expf(x)
    }
    /// `base` raised to the power `exp`.
    #[inline]
    pub fn powf(base: f32, exp: f32) -> f32 {
        libm::powf(base, exp)
    }
    /// Non-negative square root of `x`; `NaN` for negative `x`.
    #[inline]
    pub fn sqrtf(x: f32) -> f32 {
        // f32::sqrt() is a core compiler intrinsic — available in no_std.
        x.sqrt()
    }
    /// Sine and cosine of `x` radians, as `(sin, cos)`.
    #[inline]
    pub fn sin_cos(x: f32) -> (f32, f32) {
        (libm::sinf(x), libm::cosf(x))
    }
}

pub use imp::*;
