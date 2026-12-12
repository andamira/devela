// devela::lang::prog::ffi::glsl::scalar
//
//! Defines [`Glsl`], [`GlslScalar`].
//
// TOC
// - struct Glsl
// - trait GlslScalar
// - impls

use crate::{Float, FloatExt, is};
use crate::{g_bvec2, g_bvec3, g_bvec4, g_double, g_dvec2, g_dvec3, g_dvec4, g_float};
use crate::{g_int, g_ivec2, g_ivec3, g_ivec4, g_uint, g_uvec2, g_uvec3, g_uvec4};
use crate::{g_vec2, g_vec3, g_vec4};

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
/// The float vector types implement the same functions as component-wise methods,
/// like [`g_vec2::fract`][crate::g_vec2::fract].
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

#[doc = crate::_tags!(lang)]
/// A GLSL scalar type, associated with its vector types.
#[doc = crate::_doc_meta!{
    location("lang/prog/ffi/glsl", trait GlslScalar),
}]
///
/// It lets [`g_swz!`][crate::g_swz] build a vector of the right type from its components.
pub trait GlslScalar: Copy {
    /// The 2-component vector of this scalar.
    type Vec2: Copy;
    /// The 3-component vector of this scalar.
    type Vec3: Copy;
    /// The 4-component vector of this scalar.
    type Vec4: Copy;

    /// Returns a 2-component vector.
    fn vec2(x: Self, y: Self) -> Self::Vec2;
    /// Returns a 3-component vector.
    fn vec3(x: Self, y: Self, z: Self) -> Self::Vec3;
    /// Returns a 4-component vector.
    fn vec4(x: Self, y: Self, z: Self, w: Self) -> Self::Vec4;
}

macro_rules! _impl_glsl_scalar {
    ($($T:ty: $V2:ident, $V3:ident, $V4:ident);+ $(;)?) => { $(
        #[rustfmt::skip]
        impl GlslScalar for $T {
            type Vec2 = $V2;
            type Vec3 = $V3;
            type Vec4 = $V4;
            #[inline]
            fn vec2(x: Self, y: Self) -> $V2 { $V2 { x, y } }
            #[inline]
            fn vec3(x: Self, y: Self, z: Self) -> $V3 { $V3 { x, y, z } }
            #[inline]
            fn vec4(x: Self, y: Self, z: Self, w: Self) -> $V4 { $V4 { x, y, z, w } }
        }
    )+};
}
_impl_glsl_scalar! {
    bool: g_bvec2, g_bvec3, g_bvec4;
    g_float: g_vec2, g_vec3, g_vec4;
    g_double: g_dvec2, g_dvec3, g_dvec4;
    g_int: g_ivec2, g_ivec3, g_ivec4;
    g_uint: g_uvec2, g_uvec3, g_uvec4;
}
