//
//! Emits the `glsl` operation family for [`fixed!`][crate::fixed].
//

/// Emits the `glsl` family for a `fixed!`-generated type.
///
/// Uses methods of the `base` and `trig` families.
#[doc(hidden)]
#[macro_export]
macro_rules! __fixed_impl_glsl· {
    (policy[$P:ident] vis[$vis:vis] target[$Target:ty] carrier[$C:ty] up[$U:ty] frac[$F:literal]
    ) => {
        /// GLSL scalar semantics over fixed-point.
        ///
        /// Overflow follows the type's default policy, transcendental functions saturate,
        /// and `asin`, `acos`, `atan` and `atan2` convert through `f32`.
        #[rustfmt::skip]
        impl $crate::GlslFloat for $Target {
            const ZERO: Self = <$Target>::ZERO;
            const ONE: Self = <$Target>::ONE;
            #[inline] fn from_f32(value: f32) -> Self { <$Target>::from_f32(value) }

            #[inline] fn abs(self) -> Self { <$Target>::abs(self) }
            #[inline] fn sign(self) -> Self { self.signum() }
            #[inline] fn floor(self) -> Self { <$Target>::floor(self) }
            #[inline] fn ceil(self) -> Self { <$Target>::ceil(self) }
            #[inline] fn trunc(self) -> Self { <$Target>::trunc(self) }
            #[inline] fn fract(self) -> Self { <$Target>::fract(self) }
            #[inline] fn modulo(self, y: Self) -> Self {
                self - y * <$Target>::floor(self / y)
            }
            #[inline] fn min(self, y: Self) -> Self { <$Target>::min(self, y) }
            #[inline] fn max(self, y: Self) -> Self { <$Target>::max(self, y) }
            #[inline] fn step(self, edge: Self) -> Self {
                $crate::is![self.to_bits() < edge.to_bits(), Self::ZERO, Self::ONE]
            }
            #[inline] fn clamp(self, lo: Self, hi: Self) -> Self { <$Target>::clamp(self, lo, hi) }

            #[inline] fn sqrt(self) -> Self { <$Target>::sqrt(self) }
            #[inline] fn pow(self, y: Self) -> Self { <$Target>::pow(self, y) }
            #[inline] fn exp(self) -> Self { <$Target>::exp(self) }
            #[inline] fn exp2(self) -> Self { <$Target>::exp2(self) }
            #[inline] fn log(self) -> Self { <$Target>::ln(self) }
            #[inline] fn log2(self) -> Self { <$Target>::log2(self) }
            #[inline] fn sin(self) -> Self { <$Target>::sin(self) }
            #[inline] fn cos(self) -> Self { <$Target>::cos(self) }
            #[inline] fn tan(self) -> Self { <$Target>::tan(self) }
            fn asin(self) -> Self { Self::from_f32(<f32 as $crate::GlslFloat>::asin(self.to_f32())) }
            fn acos(self) -> Self { Self::from_f32(<f32 as $crate::GlslFloat>::acos(self.to_f32())) }
            fn atan(self) -> Self { Self::from_f32(<f32 as $crate::GlslFloat>::atan(self.to_f32())) }
            fn atan2(self, x: Self) -> Self {
                Self::from_f32(<f32 as $crate::GlslFloat>::atan2(self.to_f32(), x.to_f32()))
            }
            #[inline] fn sinh(self) -> Self { <$Target>::sinh(self) }
            #[inline] fn cosh(self) -> Self { <$Target>::cosh(self) }
            #[inline] fn tanh(self) -> Self { <$Target>::tanh(self) }
            #[inline] fn radians(self) -> Self { <$Target>::radians(self) }
            #[inline] fn degrees(self) -> Self { <$Target>::degrees(self) }
        }
    };
}
#[doc(hidden)]
pub use __fixed_impl_glsl· as __fixed_impl_glsl;
