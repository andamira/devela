// devela::lang::prog::ffi::glsl::impls
//
//! Implements constructors, operators and built-in functions for the vector types.
//
// TOC
// - macro _impl_glsl_vec!
// - macro _impl_glsl_vec_dims!
// - impls
// - raster interop

use crate::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};
use crate::{Glsl, GlslFloat, GlslVec2, GlslVec3, GlslVec4, g_double, g_float};

/// Sums the given expressions without a leading zero.
macro_rules! _g_sum {
    ($first:expr $(, $rest:expr)*) => { $first $(+ $rest)* };
}

/// Implements the vector API that is shared by all sizes.
///
/// $V: the vector type.
/// $N: the number of components.
/// $c: the component names.
macro_rules! _impl_glsl_vec {
    ($( $V:ident, $N:literal: $($c:ident),+ );+ $(;)?) => { $(
        #[rustfmt::skip]
        /// # Construction
        impl<S> $V<S> {
            /// Returns a new vector from its components.
            #[inline]
            pub const fn new($($c: S),+) -> Self { Self { $($c),+ } }
        }
        #[rustfmt::skip]
        impl<S: Copy> $V<S> {
            /// Returns a new vector from an array of components.
            #[inline]
            pub const fn from_array(array: [S; $N]) -> Self {
                let [$($c),+] = array; Self { $($c),+ }
            }
            /// Returns a new vector with all components set to `v`.
            #[inline]
            pub const fn splat(v: S) -> Self { Self { $($c: v),+ } }
            /// Returns the components as an array.
            #[inline]
            pub const fn to_array(self) -> [S; $N] { [$(self.$c),+] }
            /// Returns a vector with `f` applied to each component.
            #[inline]
            pub fn map(self, f: impl Fn(S) -> S) -> Self { Self { $($c: f(self.$c)),+ } }
        }
        #[rustfmt::skip]
        impl<S: GlslFloat> $V<S> {
            /// A vector with all components set to zero.
            pub const ZERO: Self = Self::splat(S::ZERO);
            /// A vector with all components set to one.
            pub const ONE: Self = Self::splat(S::ONE);
        }

        #[rustfmt::skip]
        /// # Common functions
        ///
        /// Arguments taking `impl Into<Self>` also accept a scalar,
        /// like GLSL's overloads (e.g. `v.clamp(0.0, 1.0)`).
        impl<S: GlslFloat> $V<S> {
            /// Returns the absolute value of each component.
            #[inline]
            pub fn abs(self) -> Self { Self { $($c: self.$c.abs()),+ } }
            /// Returns the sign of each component: `-1`, `0` or `1`.
            ///
            /// See [`Glsl::sign`].
            #[inline]
            pub fn sign(self) -> Self { Self { $($c: self.$c.sign()),+ } }
            /// Returns the largest integer `<=` each component.
            #[inline]
            pub fn floor(self) -> Self { Self { $($c: self.$c.floor()),+ } }
            /// Returns the smallest integer `>=` each component.
            #[inline]
            pub fn ceil(self) -> Self { Self { $($c: self.$c.ceil()),+ } }
            /// Returns the integer part of each component, rounding towards zero.
            #[inline]
            pub fn trunc(self) -> Self { Self { $($c: self.$c.trunc()),+ } }
            /// Returns the fractional part of each component: `x - floor(x)`.
            ///
            /// See [`Glsl::fract`].
            #[inline]
            pub fn fract(self) -> Self { Self { $($c: self.$c.fract()),+ } }

            /// Returns each component modulo `y`: `x - y * floor(x / y)`.
            ///
            /// See [`Glsl::modulo`].
            #[doc(alias = "mod")]
            #[inline]
            pub fn modulo(self, y: impl Into<Self>) -> Self {
                let y = y.into(); Self { $($c: self.$c.modulo(y.$c)),+ }
            }
            /// Returns the component-wise minimum.
            #[inline]
            pub fn min(self, y: impl Into<Self>) -> Self {
                let y = y.into(); Self { $($c: self.$c.min(y.$c)),+ }
            }
            /// Returns the component-wise maximum.
            #[inline]
            pub fn max(self, y: impl Into<Self>) -> Self {
                let y = y.into(); Self { $($c: self.$c.max(y.$c)),+ }
            }
            /// Returns each component clamped: `min(max(x, lo), hi)`.
            ///
            /// See [`Glsl::clamp`].
            #[inline]
            pub fn clamp(self, lo: impl Into<Self>, hi: impl Into<Self>) -> Self {
                let (lo, hi) = (lo.into(), hi.into());
                Self { $($c: self.$c.clamp(lo.$c, hi.$c)),+ }
            }
            /// Returns the linear blend with `y`: `x * (1 - a) + y * a`.
            #[inline]
            pub fn mix(self, y: Self, a: impl Into<Self>) -> Self {
                let a = a.into(); Self { $($c: self.$c.mix(y.$c, a.$c)),+ }
            }
            /// Returns `0` for each component `< edge`, and `1` otherwise.
            ///
            /// GLSL's `step(edge, x)`.
            #[inline]
            pub fn step(self, edge: impl Into<Self>) -> Self {
                let e = edge.into(); Self { $($c: self.$c.step(e.$c)),+ }
            }
            /// Returns the smooth Hermite interpolation of each component between the edges.
            ///
            /// GLSL's `smoothstep(edge0, edge1, x)`.
            /// See [`Glsl::smoothstep`].
            #[inline]
            pub fn smoothstep(self, edge0: impl Into<Self>, edge1: impl Into<Self>) -> Self {
                let (e0, e1) = (edge0.into(), edge1.into());
                Self { $($c: self.$c.smoothstep(e0.$c, e1.$c)),+ }
            }
        }

        #[rustfmt::skip]
        /// # Geometric functions
        impl<S: GlslFloat> $V<S> {
            /// Returns the dot product.
            #[inline]
            pub fn dot(self, rhs: Self) -> S { _g_sum!($(self.$c * rhs.$c),+) }
            /// Returns the length.
            #[inline]
            pub fn length(self) -> S { self.dot(self).sqrt() }
            /// Returns the distance to `rhs`.
            #[inline]
            pub fn distance(self, rhs: Self) -> S { (self - rhs).length() }
            /// Returns a vector in the same direction with a length of 1.
            #[inline]
            pub fn normalize(self) -> Self { self / self.length() }
            /// Returns the reflection of the incident vector `self` on the normal `n`.
            ///
            /// The normal must be normalized: `self - 2 * dot(n, self) * n`.
            #[inline]
            pub fn reflect(self, n: Self) -> Self {
                let d = S::from_f32(2.0) * n.dot(self); Self { $($c: self.$c - d * n.$c),+ }
            }
            /// Returns the refraction of the incident vector `self` through the normal `n`,
            /// with a ratio of indices of refraction `eta`.
            ///
            /// Both vectors must be normalized. Returns zero on total internal reflection.
            #[inline]
            pub fn refract(self, n: Self, eta: S) -> Self {
                let d = n.dot(self);
                let k = S::ONE - eta * eta * (S::ONE - d * d);
                let valid = k.step(S::ZERO); // 0 on total internal reflection
                let s = eta * d + k.max(S::ZERO).sqrt();
                Self { $($c: (eta * self.$c - s * n.$c) * valid),+ }
            }
        }

        #[rustfmt::skip]
        /// # Exponential and trigonometric functions
        impl<S: GlslFloat> $V<S> {
            /// Returns the square root of each component.
            #[inline]
            pub fn sqrt(self) -> Self { Self { $($c: self.$c.sqrt()),+ } }
            /// Returns `1 / sqrt(x)` for each component.
            #[inline]
            pub fn inversesqrt(self) -> Self { Self { $($c: self.$c.inversesqrt()),+ } }
            /// Returns each component raised to the corresponding component of `y`.
            #[inline]
            pub fn pow(self, y: Self) -> Self { Self { $($c: self.$c.pow(y.$c)),+ } }
            /// Returns `e^x` for each component.
            #[inline]
            pub fn exp(self) -> Self { Self { $($c: self.$c.exp()),+ } }
            /// Returns `2^x` for each component.
            #[inline]
            pub fn exp2(self) -> Self { Self { $($c: self.$c.exp2()),+ } }
            /// Returns the natural logarithm of each component.
            #[inline]
            pub fn log(self) -> Self { Self { $($c: self.$c.log()),+ } }
            /// Returns the base 2 logarithm of each component.
            #[inline]
            pub fn log2(self) -> Self { Self { $($c: self.$c.log2()),+ } }

            /// Returns the sine of each component, in radians.
            #[inline]
            pub fn sin(self) -> Self { Self { $($c: self.$c.sin()),+ } }
            /// Returns the cosine of each component, in radians.
            #[inline]
            pub fn cos(self) -> Self { Self { $($c: self.$c.cos()),+ } }
            /// Returns the tangent of each component, in radians.
            #[inline]
            pub fn tan(self) -> Self { Self { $($c: self.$c.tan()),+ } }
            /// Returns the arcsine of each component.
            #[inline]
            pub fn asin(self) -> Self { Self { $($c: self.$c.asin()),+ } }
            /// Returns the arccosine of each component.
            #[inline]
            pub fn acos(self) -> Self { Self { $($c: self.$c.acos()),+ } }
            /// Returns the arctangent of each component.
            #[inline]
            pub fn atan(self) -> Self { Self { $($c: self.$c.atan()),+ } }
            /// Returns the angle of each point (`x`, `self`), in `[-π, π]`.
            ///
            /// GLSL's `atan(y, x)`, with `self` as `y`.
            #[inline]
            pub fn atan2(self, x: Self) -> Self { Self { $($c: self.$c.atan2(x.$c)),+ } }
            /// Returns the hyperbolic sine of each component.
            #[inline]
            pub fn sinh(self) -> Self { Self { $($c: self.$c.sinh()),+ } }
            /// Returns the hyperbolic cosine of each component.
            #[inline]
            pub fn cosh(self) -> Self { Self { $($c: self.$c.cosh()),+ } }
            /// Returns the hyperbolic tangent of each component.
            #[inline]
            pub fn tanh(self) -> Self { Self { $($c: self.$c.tanh()),+ } }

            /// Converts each component from degrees to radians.
            #[inline]
            pub fn radians(self) -> Self { Self { $($c: self.$c.radians()),+ } }
            /// Converts each component from radians to degrees.
            #[inline]
            pub fn degrees(self) -> Self { Self { $($c: self.$c.degrees()),+ } }
        }

        /* conversions */

        impl<S: Copy> From<S> for $V<S> {
            /// Returns a vector with all components set to `v`, like GLSL's `vecN(v)`.
            #[inline]
            fn from(v: S) -> Self { Self::splat(v) }
        }
        impl<S: Copy> From<[S; $N]> for $V<S> {
            #[inline]
            fn from(array: [S; $N]) -> Self { Self::from_array(array) }
        }
        impl<S: Copy> From<$V<S>> for [S; $N] {
            #[inline]
            fn from(v: $V<S>) -> Self { v.to_array() }
        }

        /* operators */

        _impl_glsl_vec!(%ops $V: Add add AddAssign add_assign +, $($c),+);
        _impl_glsl_vec!(%ops $V: Sub sub SubAssign sub_assign -, $($c),+);
        _impl_glsl_vec!(%ops $V: Mul mul MulAssign mul_assign *, $($c),+);
        _impl_glsl_vec!(%ops $V: Div div DivAssign div_assign /, $($c),+);

        impl<S: GlslFloat> Neg for $V<S> {
            type Output = Self;
            #[inline]
            fn neg(self) -> Self { Self { $($c: -self.$c),+ } }
        }
    )+};
    (
    // component-wise binary operators, with vectors and broadcast scalars.
    %ops $V:ident: $Op:ident $op:ident $OpA:ident $op_a:ident $tok:tt, $($c:ident),+) => {
        impl<S: GlslFloat> $Op for $V<S> {
            type Output = Self;
            #[inline]
            fn $op(self, rhs: Self) -> Self { Self { $($c: self.$c $tok rhs.$c),+ } }
        }
        impl<S: GlslFloat> $Op<S> for $V<S> {
            type Output = Self;
            #[inline]
            fn $op(self, rhs: S) -> Self { Self { $($c: self.$c $tok rhs),+ } }
        }
        impl<S: GlslFloat> $OpA for $V<S> {
            #[inline]
            fn $op_a(&mut self, rhs: Self) { *self = $Op::$op(*self, rhs); }
        }
        impl<S: GlslFloat> $OpA<S> for $V<S> {
            #[inline]
            fn $op_a(&mut self, rhs: S) { *self = $Op::$op(*self, rhs); }
        }
        // scalars on the left side, only for concrete scalars
        _impl_glsl_vec!(%ops_left $V: $Op $op $tok, $($c),+; g_float);
        _impl_glsl_vec!(%ops_left $V: $Op $op $tok, $($c),+; g_double);
    };
    (%ops_left $V:ident: $Op:ident $op:ident $tok:tt, $($c:ident),+; $T:ty) => {
        impl $Op<$V<$T>> for $T {
            type Output = $V<$T>;
            #[inline]
            fn $op(self, rhs: $V<$T>) -> $V<$T> { $V { $($c: self $tok rhs.$c),+ } }
        }
    };
}
_impl_glsl_vec! {
    GlslVec2, 2: x, y;
    GlslVec3, 3: x, y, z;
    GlslVec4, 4: x, y, z, w;
}

#[rustfmt::skip]
impl<S: Copy> GlslVec2<S> {
    /// Returns a 3-component vector with `z` appended, like GLSL's `vec3(v, z)`.
    #[inline]
    pub const fn extend(self, z: S) -> GlslVec3<S> { GlslVec3 { x: self.x, y: self.y, z } }
}
#[rustfmt::skip]
impl<S: Copy> GlslVec3<S> {
    /// Returns a 4-component vector with `w` appended, like GLSL's `vec4(v, w)`.
    #[inline]
    pub const fn extend(self, w: S) -> GlslVec4<S> {
        GlslVec4 { x: self.x, y: self.y, z: self.z, w }
    }
    /// Returns the first 2 components, like GLSL's `v.xy`.
    #[inline]
    pub const fn truncate(self) -> GlslVec2<S> { GlslVec2 { x: self.x, y: self.y } }
}
#[rustfmt::skip]
impl<S: Copy> GlslVec4<S> {
    /// Returns the first 3 components, like GLSL's `v.xyz`.
    #[inline]
    pub const fn truncate(self) -> GlslVec3<S> { GlslVec3 { x: self.x, y: self.y, z: self.z } }
}
#[rustfmt::skip]
impl<S: GlslFloat> GlslVec3<S> {
    /// Returns the cross product.
    #[inline]
    pub fn cross(self, rhs: Self) -> Self {
        Self {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x,
        }
    }
}

/* raster interop */

#[rustfmt::skip]
impl GlslVec2<g_float> {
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
impl GlslVec3<g_float> {
    /// Returns the components as 8-bit normalized values, like a `RGB8` color output.
    ///
    /// Each component is clamped to `[0, 1]`, scaled by 255 and rounded to nearest,
    /// as GLSL's `packUnorm4x8` does.
    #[inline]
    pub const fn to_unorm8(self) -> [u8; 3] { [unorm8(self.x), unorm8(self.y), unorm8(self.z)] }
}
#[rustfmt::skip]
impl GlslVec4<g_float> {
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
