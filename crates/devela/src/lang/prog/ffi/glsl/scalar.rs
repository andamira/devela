// devela::lang::prog::ffi::glsl::scalar
//
//! Defines [`Glsl`], [`GlslFloat`].
//
// TOC
// - struct Glsl
// - trait GlslFloat
// - impls

use crate::{Add, Div, Float, FloatExt, Mul, Neg, Sub, is};
use crate::{g_double, g_float};

#[doc = crate::_tags!(lang num namespace)]
/// GLSL scalar built-in functions with exact GLSL semantics, for [`g_float`].
#[doc = crate::_doc_meta!{
    location("lang/prog/ffi/glsl", struct Glsl),
}]
///
/// Some of these share a name with a Rust float method, but not its meaning:
///
/// | GLSL | Rust | differs for |
/// |------|------|-------------|
/// | `fract(x)` is `x - floor(x)` | `fract` is `x - trunc(x)` | negative `x` |
/// | `mod(x, y)` is `x - y * floor(x / y)` | `x % y` truncates | negative operands |
/// | `sign(0.0)` is `0.0` | `signum(0.0)` is `1.0` | zero |
/// | `clamp(x, lo, hi)` is undefined if `lo > hi` | `f32::clamp` panics | invalid bounds |
///
/// The same functions are available for any [`GlslFloat`] scalar,
/// and as component-wise methods of its vectors, like [`GlslVec2::fract`][crate::GlslVec2::fract].
#[derive(Debug)]
pub struct Glsl;

/// The [`Glsl`] functions for [`g_double`], used by the double vector types.
#[derive(Debug)]
pub(crate) struct GlslF64;

macro_rules! _impl_glsl_scalar_fns {
    ($($Ns:ident: $T:ty),+) => { $(
        #[rustfmt::skip]
        impl $Ns {
            /// Returns the fractional part of `x`: `x - floor(x)`, in `[0, 1)`.
            #[inline]
            pub const fn fract(x: $T) -> $T { x - Float(x).floor().0 }

            /// Returns `x` modulo `y`: `x - y * floor(x / y)`, with the sign of `y`.
            #[doc(alias = "mod")]
            #[inline]
            pub const fn modulo(x: $T, y: $T) -> $T { x - y * Float(x / y).floor().0 }

            /// Returns `1.0` if `x > 0`, `-1.0` if `x < 0`, and `x` otherwise (zero or NaN).
            #[inline]
            pub const fn sign(x: $T) -> $T { is![x > 0.0, 1.0, is![x < 0.0, -1.0, x]] }

            /// Returns `0.0` if `x < edge`, and `1.0` otherwise.
            #[inline]
            pub const fn step(edge: $T, x: $T) -> $T { is![x < edge, 0.0, 1.0] }

            /// Returns `min(max(x, lo), hi)`.
            ///
            /// Never panics. The result is unspecified if `lo > hi`.
            #[inline]
            pub const fn clamp(x: $T, lo: $T, hi: $T) -> $T { x.max(lo).min(hi) }

            /// Returns the linear blend of `x` and `y`: `x * (1 - a) + y * a`.
            #[inline]
            pub const fn mix(x: $T, y: $T, a: $T) -> $T { x * (1.0 - a) + y * a }

            /// Returns `0.0` below `edge0`, `1.0` above `edge1`,
            /// and a smooth Hermite interpolation in between.
            ///
            /// The result is unspecified if `edge0 >= edge1`.
            #[inline]
            pub const fn smoothstep(edge0: $T, edge1: $T, x: $T) -> $T {
                let t = Self::clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            }

            /// Converts `degrees` to radians.
            #[inline]
            pub const fn radians(degrees: $T) -> $T { degrees.to_radians() }

            /// Converts `radians` to degrees.
            #[inline]
            pub const fn degrees(radians: $T) -> $T { radians.to_degrees() }

            /// Returns `1 / sqrt(x)`.
            #[inline]
            pub fn inversesqrt(x: $T) -> $T { 1.0 / <$T as FloatExt>::sqrt(x) }
        }
    )+};
}
_impl_glsl_scalar_fns![Glsl: g_float, GlslF64: g_double];

#[doc = crate::_tags!(lang num)]
/// A float-like GLSL scalar, for writing shader math once for any number representation.
#[doc = crate::_doc_meta!{
    location("lang/prog/ffi/glsl", trait GlslFloat),
}]
///
/// Its methods have GLSL semantics, like the [`Glsl`] namespace.
/// The vectors of a `GlslFloat` scalar ([`GlslVec2`][crate::GlslVec2], etc.)
/// implement GLSL's operators and built-in functions component-wise.
///
/// It's implemented for [`g_float`] and [`g_double`].
/// Other representations, like lanes of floats or fixed-point numbers,
/// can implement it to run the same shader code.
///
/// # Notes
/// - Methods take the value as `self`, and keep GLSL's order for the rest of arguments,
///   except `step` and `smoothstep`, whose `x` becomes `self`.
/// - In generic code, write literals with [`from_f32`][Self::from_f32].
/// - On a concrete `f32`, Rust's inherent methods take priority over these,
///   so `x.fract()` there is Rust's `fract`. Use `GlslFloat::fract(x)` or [`Glsl`].
#[rustfmt::skip]
pub trait GlslFloat: Copy
    + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self>
    + Neg<Output = Self> {
    /// Zero.
    const ZERO: Self;
    /// One.
    const ONE: Self;

    /// Converts an `f32`, e.g. a literal, to this scalar.
    fn from_f32(value: f32) -> Self;

    /* common functions */

    /// Returns the absolute value.
    fn abs(self) -> Self;
    /// Returns `-1`, `0` or `1`. See [`Glsl::sign`].
    fn sign(self) -> Self;
    /// Returns the largest integer `<=` self.
    fn floor(self) -> Self;
    /// Returns the smallest integer `>=` self.
    fn ceil(self) -> Self;
    /// Returns the integer part, rounding towards zero.
    fn trunc(self) -> Self;
    /// Returns `self - floor(self)`. See [`Glsl::fract`].
    fn fract(self) -> Self;
    /// Returns `self - y * floor(self / y)`. See [`Glsl::modulo`].
    #[doc(alias = "mod")]
    fn modulo(self, y: Self) -> Self;
    /// Returns the minimum.
    fn min(self, y: Self) -> Self;
    /// Returns the maximum.
    fn max(self, y: Self) -> Self;
    /// Returns `0` if `self < edge`, and `1` otherwise. GLSL's `step(edge, x)`.
    fn step(self, edge: Self) -> Self;
    /// Returns `min(max(self, lo), hi)`. See [`Glsl::clamp`].
    fn clamp(self, lo: Self, hi: Self) -> Self { self.max(lo).min(hi) }
    /// Returns `self * (1 - a) + y * a`.
    fn mix(self, y: Self, a: Self) -> Self { self * (Self::ONE - a) + y * a }
    /// Returns the smooth Hermite interpolation between the edges.
    /// GLSL's `smoothstep(edge0, edge1, x)`. See [`Glsl::smoothstep`].
    fn smoothstep(self, edge0: Self, edge1: Self) -> Self {
        let t = ((self - edge0) / (edge1 - edge0)).clamp(Self::ZERO, Self::ONE);
        t * t * (Self::from_f32(3.0) - Self::from_f32(2.0) * t)
    }

    /* exponential and trigonometric functions */

    /// Returns the square root.
    fn sqrt(self) -> Self;
    /// Returns `1 / sqrt(self)`.
    fn inversesqrt(self) -> Self { Self::ONE / self.sqrt() }
    /// Returns self raised to `y`.
    fn pow(self, y: Self) -> Self;
    /// Returns `e^self`.
    fn exp(self) -> Self;
    /// Returns `2^self`.
    fn exp2(self) -> Self;
    /// Returns the natural logarithm.
    fn log(self) -> Self;
    /// Returns the base 2 logarithm.
    fn log2(self) -> Self;
    /// Returns the sine, in radians.
    fn sin(self) -> Self;
    /// Returns the cosine, in radians.
    fn cos(self) -> Self;
    /// Returns the tangent, in radians.
    fn tan(self) -> Self;
    /// Returns the arcsine.
    fn asin(self) -> Self;
    /// Returns the arccosine.
    fn acos(self) -> Self;
    /// Returns the arctangent.
    fn atan(self) -> Self;
    /// Returns the angle of the point (`x`, `self`). GLSL's `atan(y, x)`.
    fn atan2(self, x: Self) -> Self;
    /// Returns the hyperbolic sine.
    fn sinh(self) -> Self;
    /// Returns the hyperbolic cosine.
    fn cosh(self) -> Self;
    /// Returns the hyperbolic tangent.
    fn tanh(self) -> Self;
    /// Converts degrees to radians.
    fn radians(self) -> Self;
    /// Converts radians to degrees.
    fn degrees(self) -> Self;
}

macro_rules! _impl_glsl_float {
    ($($T:ty: $Ns:ident),+) => { $(
        #[rustfmt::skip]
        impl GlslFloat for $T {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            #[inline] fn from_f32(value: f32) -> Self { value as $T }

            #[inline] fn abs(self) -> Self { Float(self).abs().0 }
            #[inline] fn sign(self) -> Self { $Ns::sign(self) }
            #[inline] fn floor(self) -> Self { Float(self).floor().0 }
            #[inline] fn ceil(self) -> Self { Float(self).ceil().0 }
            #[inline] fn trunc(self) -> Self { Float(self).trunc().0 }
            #[inline] fn fract(self) -> Self { $Ns::fract(self) }
            #[inline] fn modulo(self, y: Self) -> Self { $Ns::modulo(self, y) }
            #[inline] fn min(self, y: Self) -> Self { Float(self).min(y).0 }
            #[inline] fn max(self, y: Self) -> Self { Float(self).max(y).0 }
            #[inline] fn step(self, edge: Self) -> Self { $Ns::step(edge, self) }
            #[inline] fn clamp(self, lo: Self, hi: Self) -> Self { $Ns::clamp(self, lo, hi) }
            #[inline] fn mix(self, y: Self, a: Self) -> Self { $Ns::mix(self, y, a) }
            #[inline] fn smoothstep(self, edge0: Self, edge1: Self) -> Self {
                $Ns::smoothstep(edge0, edge1, self)
            }

            #[inline] fn sqrt(self) -> Self { <$T as FloatExt>::sqrt(self) }
            #[inline] fn inversesqrt(self) -> Self { $Ns::inversesqrt(self) }
            #[inline] fn pow(self, y: Self) -> Self { <$T as FloatExt>::powf(self, y) }
            #[inline] fn exp(self) -> Self { <$T as FloatExt>::exp(self) }
            #[inline] fn exp2(self) -> Self { <$T as FloatExt>::exp2(self) }
            #[inline] fn log(self) -> Self { <$T as FloatExt>::ln(self) }
            #[inline] fn log2(self) -> Self { <$T as FloatExt>::log2(self) }
            #[inline] fn sin(self) -> Self { <$T as FloatExt>::sin(self) }
            #[inline] fn cos(self) -> Self { <$T as FloatExt>::cos(self) }
            #[inline] fn tan(self) -> Self { <$T as FloatExt>::tan(self) }
            #[inline] fn asin(self) -> Self { <$T as FloatExt>::asin(self) }
            #[inline] fn acos(self) -> Self { <$T as FloatExt>::acos(self) }
            #[inline] fn atan(self) -> Self { <$T as FloatExt>::atan(self) }
            #[inline] fn atan2(self, x: Self) -> Self { <$T as FloatExt>::atan2(self, x) }
            #[inline] fn sinh(self) -> Self { <$T as FloatExt>::sinh(self) }
            #[inline] fn cosh(self) -> Self { <$T as FloatExt>::cosh(self) }
            #[inline] fn tanh(self) -> Self { <$T as FloatExt>::tanh(self) }
            #[inline] fn radians(self) -> Self { $Ns::radians(self) }
            #[inline] fn degrees(self) -> Self { $Ns::degrees(self) }
        }
    )+};
}
_impl_glsl_float![g_float: Glsl, g_double: GlslF64];
