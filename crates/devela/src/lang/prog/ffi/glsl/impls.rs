// devela::lang::prog::ffi::glsl::impls
//
//! Implements operators and built-in functions for the float vector types.
//
// TOC
// - macro _impl_g_fvec!
// - macro _impl_g_fvec_dims!
// - impls
// - raster interop

use super::scalar::GlslF64;
use crate::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};
use crate::{Float, FloatExt, Glsl};
use crate::{g_double, g_dvec2, g_dvec3, g_dvec4, g_float, g_vec2, g_vec3, g_vec4};

/// Sums the given expressions without a leading zero.
macro_rules! _g_sum {
    ($first:expr $(, $rest:expr)*) => { $first $(+ $rest)* };
}

/// Implements the shared float vector API.
///
/// $V:  the vector type.
/// $T:  the scalar type.
/// $Ns: the namespace with the scalar GLSL semantics.
/// $N:  the number of components.
/// $c:  the component names.
macro_rules! _impl_g_fvec {
    ($( $V:ident, $T:ty, $Ns:ident, $N:literal: $($c:ident),+ );+ $(;)?) => { $(
        #[rustfmt::skip]
        /// # Construction
        impl $V {
            /// A vector with all components set to `0.0`.
            pub const ZERO: Self = Self::splat(0.0);
            /// A vector with all components set to `1.0`.
            pub const ONE: Self = Self::splat(1.0);

            /// Returns a new vector from its components.
            #[inline]
            pub const fn new($($c: $T),+) -> Self { Self { $($c),+ } }
            /// Returns a new vector with all components set to `v`.
            #[inline]
            pub const fn splat(v: $T) -> Self { Self { $($c: v),+ } }
            /// Returns a new vector from an array of components.
            #[inline]
            pub const fn from_array(array: [$T; $N]) -> Self {
                let [$($c),+] = array; Self { $($c),+ }
            }
            /// Returns the components as an array.
            #[inline]
            pub const fn to_array(self) -> [$T; $N] { [$(self.$c),+] }

            /// Returns a vector with `f` applied to each component.
            #[inline]
            pub fn map(self, f: impl Fn($T) -> $T) -> Self { Self { $($c: f(self.$c)),+ } }
        }

        #[rustfmt::skip]
        /// # Common functions
        ///
        /// Arguments taking `impl Into<Self>` also accept a scalar,
        /// like GLSL's overloads (e.g. `v.clamp(0.0, 1.0)`).
        impl $V {
            /// Returns the absolute value of each component.
            #[inline]
            pub const fn abs(self) -> Self { Self { $($c: Float(self.$c).abs().0),+ } }
            /// Returns the sign of each component: `-1.0`, `0.0` or `1.0`.
            ///
            /// See [`Glsl::sign`][crate::Glsl::sign].
            #[inline]
            pub const fn sign(self) -> Self { Self { $($c: $Ns::sign(self.$c)),+ } }
            /// Returns the largest integer `<=` each component.
            #[inline]
            pub const fn floor(self) -> Self { Self { $($c: Float(self.$c).floor().0),+ } }
            /// Returns the smallest integer `>=` each component.
            #[inline]
            pub const fn ceil(self) -> Self { Self { $($c: Float(self.$c).ceil().0),+ } }
            /// Returns the integer part of each component, rounding towards zero.
            #[inline]
            pub const fn trunc(self) -> Self { Self { $($c: Float(self.$c).trunc().0),+ } }
            /// Returns the fractional part of each component: `x - floor(x)`.
            ///
            /// See [`Glsl::fract`][crate::Glsl::fract].
            #[inline]
            pub const fn fract(self) -> Self { Self { $($c: $Ns::fract(self.$c)),+ } }

            /// Returns each component modulo `y`: `x - y * floor(x / y)`.
            ///
            /// See [`Glsl::modulo`][crate::Glsl::modulo].
            #[doc(alias = "mod")]
            #[inline]
            pub fn modulo(self, y: impl Into<Self>) -> Self {
                let y = y.into(); Self { $($c: $Ns::modulo(self.$c, y.$c)),+ }
            }
            /// Returns the component-wise minimum.
            #[inline]
            pub fn min(self, y: impl Into<Self>) -> Self {
                let y = y.into(); Self { $($c: Float(self.$c).min(y.$c).0),+ }
            }
            /// Returns the component-wise maximum.
            #[inline]
            pub fn max(self, y: impl Into<Self>) -> Self {
                let y = y.into(); Self { $($c: Float(self.$c).max(y.$c).0),+ }
            }
            /// Returns each component clamped: `min(max(x, lo), hi)`.
            ///
            /// See [`Glsl::clamp`][crate::Glsl::clamp].
            #[inline]
            pub fn clamp(self, lo: impl Into<Self>, hi: impl Into<Self>) -> Self {
                let (lo, hi) = (lo.into(), hi.into());
                Self { $($c: $Ns::clamp(self.$c, lo.$c, hi.$c)),+ }
            }
            /// Returns the linear blend with `y`: `x * (1 - a) + y * a`.
            #[inline]
            pub fn mix(self, y: Self, a: impl Into<Self>) -> Self {
                let a = a.into(); Self { $($c: $Ns::mix(self.$c, y.$c, a.$c)),+ }
            }
            /// Returns `0.0` for each component `< edge`, and `1.0` otherwise.
            ///
            /// GLSL's `step(edge, x)`.
            #[inline]
            pub fn step(self, edge: impl Into<Self>) -> Self {
                let e = edge.into(); Self { $($c: $Ns::step(e.$c, self.$c)),+ }
            }
            /// Returns the smooth Hermite interpolation of each component between the edges.
            ///
            /// GLSL's `smoothstep(edge0, edge1, x)`.
            /// See [`Glsl::smoothstep`][crate::Glsl::smoothstep].
            #[inline]
            pub fn smoothstep(self, edge0: impl Into<Self>, edge1: impl Into<Self>) -> Self {
                let (e0, e1) = (edge0.into(), edge1.into());
                Self { $($c: $Ns::smoothstep(e0.$c, e1.$c, self.$c)),+ }
            }
        }

        #[rustfmt::skip]
        /// # Geometric functions
        impl $V {
            /// Returns the dot product.
            #[inline]
            pub const fn dot(self, rhs: Self) -> $T { _g_sum!($(self.$c * rhs.$c),+) }
            /// Returns the length.
            #[inline]
            pub fn length(self) -> $T { <$T as FloatExt>::sqrt(self.dot(self)) }
            /// Returns the distance to `rhs`.
            #[inline]
            pub fn distance(self, rhs: Self) -> $T { (self - rhs).length() }
            /// Returns a vector in the same direction with a length of 1.
            #[inline]
            pub fn normalize(self) -> Self { self / self.length() }
            /// Returns the reflection of the incident vector `self` on the normal `n`.
            ///
            /// The normal must be normalized: `self - 2.0 * dot(n, self) * n`.
            #[inline]
            pub const fn reflect(self, n: Self) -> Self {
                let d = 2.0 * n.dot(self); Self { $($c: self.$c - d * n.$c),+ }
            }
            /// Returns the refraction of the incident vector `self` through the normal `n`,
            /// with a ratio of indices of refraction `eta`.
            ///
            /// Both vectors must be normalized. Returns zero on total internal reflection.
            #[inline]
            pub fn refract(self, n: Self, eta: $T) -> Self {
                let d = n.dot(self);
                let k = 1.0 - eta * eta * (1.0 - d * d);
                if k < 0.0 { return Self::ZERO; }
                let s = eta * d + <$T as FloatExt>::sqrt(k);
                Self { $($c: eta * self.$c - s * n.$c),+ }
            }
        }

        #[rustfmt::skip]
        /// # Exponential and trigonometric functions
        impl $V {
            /// Returns the square root of each component.
            #[inline]
            pub fn sqrt(self) -> Self { Self { $($c: <$T as FloatExt>::sqrt(self.$c)),+ } }
            /// Returns `1 / sqrt(x)` for each component.
            #[inline]
            pub fn inversesqrt(self) -> Self { Self { $($c: $Ns::inversesqrt(self.$c)),+ } }
            /// Returns each component raised to the corresponding component of `y`.
            #[inline]
            pub fn pow(self, y: Self) -> Self {
                Self { $($c: <$T as FloatExt>::powf(self.$c, y.$c)),+ }
            }
            /// Returns `e^x` for each component.
            #[inline]
            pub fn exp(self) -> Self { Self { $($c: <$T as FloatExt>::exp(self.$c)),+ } }
            /// Returns `2^x` for each component.
            #[inline]
            pub fn exp2(self) -> Self { Self { $($c: <$T as FloatExt>::exp2(self.$c)),+ } }
            /// Returns the natural logarithm of each component.
            #[inline]
            pub fn log(self) -> Self { Self { $($c: <$T as FloatExt>::ln(self.$c)),+ } }
            /// Returns the base 2 logarithm of each component.
            #[inline]
            pub fn log2(self) -> Self { Self { $($c: <$T as FloatExt>::log2(self.$c)),+ } }

            /// Returns the sine of each component, in radians.
            #[inline]
            pub fn sin(self) -> Self { Self { $($c: <$T as FloatExt>::sin(self.$c)),+ } }
            /// Returns the cosine of each component, in radians.
            #[inline]
            pub fn cos(self) -> Self { Self { $($c: <$T as FloatExt>::cos(self.$c)),+ } }
            /// Returns the tangent of each component, in radians.
            #[inline]
            pub fn tan(self) -> Self { Self { $($c: <$T as FloatExt>::tan(self.$c)),+ } }
            /// Returns the arcsine of each component.
            #[inline]
            pub fn asin(self) -> Self { Self { $($c: <$T as FloatExt>::asin(self.$c)),+ } }
            /// Returns the arccosine of each component.
            #[inline]
            pub fn acos(self) -> Self { Self { $($c: <$T as FloatExt>::acos(self.$c)),+ } }
            /// Returns the arctangent of each component.
            #[inline]
            pub fn atan(self) -> Self { Self { $($c: <$T as FloatExt>::atan(self.$c)),+ } }
            /// Returns the angle of each point (`x`, `self`), in `[-π, π]`.
            ///
            /// GLSL's `atan(y, x)`, with `self` as `y`.
            #[inline]
            pub fn atan2(self, x: Self) -> Self {
                Self { $($c: <$T as FloatExt>::atan2(self.$c, x.$c)),+ }
            }
            /// Returns the hyperbolic sine of each component.
            #[inline]
            pub fn sinh(self) -> Self { Self { $($c: <$T as FloatExt>::sinh(self.$c)),+ } }
            /// Returns the hyperbolic cosine of each component.
            #[inline]
            pub fn cosh(self) -> Self { Self { $($c: <$T as FloatExt>::cosh(self.$c)),+ } }
            /// Returns the hyperbolic tangent of each component.
            #[inline]
            pub fn tanh(self) -> Self { Self { $($c: <$T as FloatExt>::tanh(self.$c)),+ } }

            /// Converts each component from degrees to radians.
            #[inline]
            pub const fn radians(self) -> Self { Self { $($c: $Ns::radians(self.$c)),+ } }
            /// Converts each component from radians to degrees.
            #[inline]
            pub const fn degrees(self) -> Self { Self { $($c: $Ns::degrees(self.$c)),+ } }
        }

        /* conversions */

        impl From<$T> for $V {
            /// Returns a vector with all components set to `v`, like GLSL's `vecN(v)`.
            #[inline]
            fn from(v: $T) -> Self { Self::splat(v) }
        }
        impl From<[$T; $N]> for $V {
            #[inline]
            fn from(array: [$T; $N]) -> Self { Self::from_array(array) }
        }
        impl From<$V> for [$T; $N] {
            #[inline]
            fn from(v: $V) -> Self { v.to_array() }
        }

        /* operators */

        _impl_g_fvec!(%ops $V, $T: Add add AddAssign add_assign +, $($c),+);
        _impl_g_fvec!(%ops $V, $T: Sub sub SubAssign sub_assign -, $($c),+);
        _impl_g_fvec!(%ops $V, $T: Mul mul MulAssign mul_assign *, $($c),+);
        _impl_g_fvec!(%ops $V, $T: Div div DivAssign div_assign /, $($c),+);

        impl Neg for $V {
            type Output = Self;
            #[inline]
            fn neg(self) -> Self { Self { $($c: -self.$c),+ } }
        }
    )+};
    (
    // component-wise binary operators, with vectors and broadcast scalars on either side.
    %ops $V:ident, $T:ty: $Op:ident $op:ident $OpA:ident $op_a:ident $tok:tt, $($c:ident),+) => {
        impl $Op for $V {
            type Output = Self;
            #[inline]
            fn $op(self, rhs: Self) -> Self { Self { $($c: self.$c $tok rhs.$c),+ } }
        }
        impl $Op<$T> for $V {
            type Output = Self;
            #[inline]
            fn $op(self, rhs: $T) -> Self { Self { $($c: self.$c $tok rhs),+ } }
        }
        impl $Op<$V> for $T {
            type Output = $V;
            #[inline]
            fn $op(self, rhs: $V) -> $V { $V { $($c: self $tok rhs.$c),+ } }
        }
        impl $OpA for $V {
            #[inline]
            fn $op_a(&mut self, rhs: Self) { *self = $Op::$op(*self, rhs); }
        }
        impl $OpA<$T> for $V {
            #[inline]
            fn $op_a(&mut self, rhs: $T) { *self = $Op::$op(*self, rhs); }
        }
    };
}
_impl_g_fvec! {
    g_vec2, g_float, Glsl, 2: x, y;
    g_vec3, g_float, Glsl, 3: x, y, z;
    g_vec4, g_float, Glsl, 4: x, y, z, w;
    g_dvec2, g_double, GlslF64, 2: x, y;
    g_dvec3, g_double, GlslF64, 3: x, y, z;
    g_dvec4, g_double, GlslF64, 4: x, y, z, w;
}

/// Implements the methods that relate vectors of different sizes.
macro_rules! _impl_g_fvec_dims {
    ($($V2:ident, $V3:ident, $V4:ident, $T:ty);+ $(;)?) => { $(
        #[rustfmt::skip]
        impl $V2 {
            /// Returns a 3-component vector with `z` appended, like GLSL's `vec3(v, z)`.
            #[inline]
            pub const fn extend(self, z: $T) -> $V3 { $V3 { x: self.x, y: self.y, z } }
        }
        #[rustfmt::skip]
        impl $V3 {
            /// Returns a 4-component vector with `w` appended, like GLSL's `vec4(v, w)`.
            #[inline]
            pub const fn extend(self, w: $T) -> $V4 { $V4 { x: self.x, y: self.y, z: self.z, w } }
            /// Returns the first 2 components, like GLSL's `v.xy`.
            #[inline]
            pub const fn truncate(self) -> $V2 { $V2 { x: self.x, y: self.y } }
            /// Returns the cross product.
            #[inline]
            pub const fn cross(self, rhs: Self) -> Self {
                Self {
                    x: self.y * rhs.z - self.z * rhs.y,
                    y: self.z * rhs.x - self.x * rhs.z,
                    z: self.x * rhs.y - self.y * rhs.x,
                }
            }
        }
        #[rustfmt::skip]
        impl $V4 {
            /// Returns the first 3 components, like GLSL's `v.xyz`.
            #[inline]
            pub const fn truncate(self) -> $V3 { $V3 { x: self.x, y: self.y, z: self.z } }
        }
    )+};
}
_impl_g_fvec_dims! {
    g_vec2, g_vec3, g_vec4, g_float;
    g_dvec2, g_dvec3, g_dvec4, g_double;
}

/* raster interop */

#[rustfmt::skip]
impl g_vec2 {
    /// Returns the fragment coordinate (GLSL's `gl_FragCoord.xy`)
    /// of the raster cell at `x`, `y`, in a raster `height` cells tall.
    ///
    /// Raster cells have an upper-left origin, with `y` growing downward,
    /// while fragment coordinates are cell centers, with `y` growing upward.
    #[inline]
    pub const fn frag_coord(x: u32, y: u32, height: u32) -> Self {
        Self::new(x as g_float + 0.5, height as g_float - y as g_float - 0.5)
    }
}
#[rustfmt::skip]
impl g_vec3 {
    /// Returns the components as 8-bit normalized values, like a `RGB8` color output.
    ///
    /// Each component is clamped to `[0, 1]`, scaled by 255 and rounded to nearest,
    /// as GLSL's `packUnorm4x8` does.
    #[inline]
    pub const fn to_unorm8(self) -> [u8; 3] { [unorm8(self.x), unorm8(self.y), unorm8(self.z)] }
}
#[rustfmt::skip]
impl g_vec4 {
    /// Returns the components as 8-bit normalized values, like a `RGBA8` color output.
    ///
    /// Each component is clamped to `[0, 1]`, scaled by 255 and rounded to nearest,
    /// as GLSL's `packUnorm4x8` does.
    #[inline]
    pub const fn to_unorm8(self) -> [u8; 4] {
        [unorm8(self.x), unorm8(self.y), unorm8(self.z), unorm8(self.w)]
    }
}
/// Converts a float to an 8-bit normalized value. NaN becomes 0.
#[inline]
const fn unorm8(x: g_float) -> u8 {
    (Glsl::clamp(x, 0.0, 1.0) * 255.0 + 0.5) as u8
}
