//
//! Emits the `base` operation family for [`fixed!`][crate::fixed].
//

/// Emits the `base` family for a `fixed!`-generated type.
#[doc(hidden)]
#[macro_export]
macro_rules! __fixed_impl_base· {
    (sign[$S:ident] policy[$P:ident] vis[$vis:vis] target[$Target:ty]
        carrier[$C:ty] up[$U:ty] frac[$F:literal]
    ) => {
        const _: () = assert![$F + 1 + (<$C>::MIN != 0) as u32 <= <$C>::BITS,
            "fixed!: the fraction bits must be at most the carrier's bits minus 1, \
            or minus 2 if it's signed"];

        #[allow(dead_code)]
        impl $Target {
            /* constants */

            /// The number of fraction bits.
            $vis const FRAC_BITS: u32 = $F;
            /// The value `0`.
            $vis const ZERO: Self = Self(0);
            /// The value `1`.
            $vis const ONE: Self = Self(1 << $F);
            /// The smallest positive value, `2^-FRAC_BITS`.
            $vis const EPSILON: Self = Self(1);
            /// The smallest value.
            $vis const MIN: Self = Self(<$C>::MIN);
            /// The largest value.
            $vis const MAX: Self = Self(<$C>::MAX);

            /// The mask of the fraction bits.
            const FRAC_MASK: $C = (1 << $F) - 1;
            /// The scale, `2^FRAC_BITS`.
            const SCALE: f64 = (1_u128 << $F) as f64;

            /* conversions */

            /// Creates a value from the bits of its carrier.
            $vis const fn from_bits(bits: $C) -> Self { Self(bits) }
            /// Returns the bits of its carrier.
            $vis const fn to_bits(self) -> $C { self.0 }

            /// Creates a value from an integer, following the default overflow policy.
            $vis const fn from_int(int: $C) -> Self {
                $crate::__fixed!(%default $P Self::from_int(int))
            }
            /// Creates a value from an integer, wrapping on overflow.
            $vis const fn from_int_wrapping(int: $C) -> Self {
                Self(int.wrapping_shl($F))
            }
            /// Creates a value from an integer, saturating on overflow.
            $vis const fn from_int_saturating(int: $C) -> Self {
                Self::narrow_saturating((int as $U) << $F)
            }
            /// Creates a value from an integer, or `None` on overflow.
            $vis const fn from_int_checked(int: $C) -> Option<Self> {
                Self::narrow_checked((int as $U) << $F)
            }
            /// Creates a value from an integer.
            /// # Panics
            /// Panics on overflow.
            $vis const fn from_int_strict(int: $C) -> Self {
                Self::narrow_strict((int as $U) << $F, "attempt to convert with overflow")
            }
            /// Returns the integer part, rounded towards negative infinity.
            $vis const fn to_int(self) -> $C { self.0 >> $F }

            /// Creates a value from the nearest representable one, saturating.
            ///
            /// NaN becomes zero. Folds at compile time for constant arguments.
            #[inline]
            $vis const fn from_f32(value: f32) -> Self { Self::from_f64(value as f64) }
            /// Creates a value from the nearest representable one, saturating.
            ///
            /// NaN becomes zero. Folds at compile time for constant arguments.
            #[inline]
            $vis const fn from_f64(value: f64) -> Self {
                let scaled = value * Self::SCALE;
                Self($crate::is![scaled < 0.0, scaled - 0.5, scaled + 0.5] as $C)
            }
            /// Returns the value as an `f32`, rounded if it doesn't fit.
            $vis const fn to_f32(self) -> f32 { self.to_f64() as f32 }
            /// Returns the value as an `f64`.
            $vis const fn to_f64(self) -> f64 { self.0 as f64 / Self::SCALE }

            /* overflow helpers */

            const fn narrow_wrapping(value: $U) -> Self { Self(value as $C) }
            const fn narrow_saturating(value: $U) -> Self {
                $crate::is![value > <$C>::MAX as $U, Self::MAX,
                    $crate::is![value < <$C>::MIN as $U, Self::MIN, Self(value as $C)]]
            }
            const fn narrow_checked(value: $U) -> Option<Self> {
                $crate::is![value > <$C>::MAX as $U || value < <$C>::MIN as $U,
                    None, Some(Self(value as $C))]
            }
            const fn narrow_strict(value: $U, msg: &'static str) -> Self {
                match Self::narrow_checked(value) { Some(v) => v, None => panic!("{}", msg) }
            }

            /* arithmetic */

            $crate::__fixed_impl_base!(%carrier_op $vis $P, add, "Adds `rhs`",
                checked_add, "attempt to add with overflow", wrapping_add, saturating_add);
            $crate::__fixed_impl_base!(%carrier_op $vis $P, sub, "Subtracts `rhs`",
                checked_sub, "attempt to subtract with overflow", wrapping_sub, saturating_sub);

            /// Returns the product, rounded towards negative infinity,
            /// following the default overflow policy.
            $vis const fn mul(self, rhs: Self) -> Self {
                $crate::__fixed!(%default $P Self::mul(self, rhs))
            }
            /// Returns the product, rounded towards negative infinity, wrapping on overflow.
            $vis const fn mul_wrapping(self, rhs: Self) -> Self {
                Self::narrow_wrapping(self.mul_wide(rhs))
            }
            /// Returns the product, rounded towards negative infinity, saturating on overflow.
            $vis const fn mul_saturating(self, rhs: Self) -> Self {
                Self::narrow_saturating(self.mul_wide(rhs))
            }
            /// Returns the product, rounded towards negative infinity, or `None` on overflow.
            $vis const fn mul_checked(self, rhs: Self) -> Option<Self> {
                Self::narrow_checked(self.mul_wide(rhs))
            }
            /// Returns the product, rounded towards negative infinity.
            /// # Panics
            /// Panics on overflow.
            $vis const fn mul_strict(self, rhs: Self) -> Self {
                Self::narrow_strict(self.mul_wide(rhs), "attempt to multiply with overflow")
            }
            const fn mul_wide(self, rhs: Self) -> $U { (self.0 as $U * rhs.0 as $U) >> $F }

            /// Returns the product, rounded to the nearest with ties up,
            /// following the default overflow policy.
            $vis const fn mul_round(self, rhs: Self) -> Self {
                $crate::__fixed!(%default $P Self::mul_round(self, rhs))
            }
            /// Returns the product, rounded to the nearest with ties up, wrapping on overflow.
            $vis const fn mul_round_wrapping(self, rhs: Self) -> Self {
                Self::narrow_wrapping(self.mul_round_wide(rhs))
            }
            /// Returns the product, rounded to the nearest with ties up, saturating on overflow.
            $vis const fn mul_round_saturating(self, rhs: Self) -> Self {
                Self::narrow_saturating(self.mul_round_wide(rhs))
            }
            /// Returns the product, rounded to the nearest with ties up, or `None` on overflow.
            $vis const fn mul_round_checked(self, rhs: Self) -> Option<Self> {
                Self::narrow_checked(self.mul_round_wide(rhs))
            }
            /// Returns the product, rounded to the nearest with ties up.
            /// # Panics
            /// Panics on overflow.
            $vis const fn mul_round_strict(self, rhs: Self) -> Self {
                Self::narrow_strict(self.mul_round_wide(rhs), "attempt to multiply with overflow")
            }
            const fn mul_round_wide(self, rhs: Self) -> $U {
                const HALF: $U = (1 << $F) >> 1;
                (self.0 as $U * rhs.0 as $U + HALF) >> $F
            }

            /// Returns the quotient, rounded towards zero, following the default overflow policy.
            /// # Panics
            /// Panics if `rhs` is zero, unless the policy is `saturating`.
            $vis const fn div(self, rhs: Self) -> Self {
                $crate::__fixed!(%default $P Self::div(self, rhs))
            }
            /// Returns the quotient, rounded towards zero, wrapping on overflow.
            /// # Panics
            /// Panics if `rhs` is zero.
            $vis const fn div_wrapping(self, rhs: Self) -> Self {
                if cfg!(target_pointer_width = "16")
                    && <$C>::BITS == 16 && <$C>::MIN != 0 && $F == 8 && rhs.0 != 0
                {
                    return self.div_wrapping_q8_8(rhs);
                }
                Self::narrow_wrapping(self.div_wide(rhs))
            }
            /// Returns the quotient, rounded towards zero, saturating on overflow.
            ///
            /// Dividing by zero returns `MAX`, `MIN` or zero, by the sign of `self`.
            $vis const fn div_saturating(self, rhs: Self) -> Self {
                if rhs.0 == 0 {
                    return $crate::is![self.0 > 0, Self::MAX, $crate::is![self.is_negative(),
                        Self::MIN, Self::ZERO]];
                }
                Self::narrow_saturating(self.div_wide(rhs))
            }
            /// Returns the quotient, rounded towards zero,
            /// or `None` on overflow or if `rhs` is zero.
            $vis const fn div_checked(self, rhs: Self) -> Option<Self> {
                $crate::is![rhs.0 == 0, None, Self::narrow_checked(self.div_wide(rhs))]
            }
            /// Returns the quotient, rounded towards zero.
            /// # Panics
            /// Panics on overflow or if `rhs` is zero.
            $vis const fn div_strict(self, rhs: Self) -> Self {
                Self::narrow_strict(self.div_wide(rhs), "attempt to divide with overflow")
            }
            const fn div_wide(self, rhs: Self) -> $U {
                if rhs.0 == 0 { panic!("attempt to divide by zero") }
                if cfg!(target_pointer_width = "16") && <$C>::BITS > 8 {
                    return self.div_wide_by_bytes(rhs);
                }
                ((self.0 as $U) << $F) / rhs.0 as $U
            }
            /// The same quotient, wrapping, for signed Q8.8 in CPUs without a division instruction.
            const fn div_wrapping_q8_8(self, rhs: Self) -> Self {
                let quotient = $crate::__FixedMath::div_q8_8(
                    $crate::__fixed!(%abs $S self.0) as u16,
                    $crate::__fixed!(%abs $S rhs.0) as u16) as $C;
                Self($crate::is![self.is_negative() != rhs.is_negative(),
                    (0 as $C).wrapping_sub(quotient), quotient])
            }
            /// The same quotient, for CPUs without a division instruction.
            const fn div_wide_by_bytes(self, rhs: Self) -> $U {
                let dividend = ($crate::__fixed!(%abs $S self.0) as $U) << $F;
                let divisor = $crate::__fixed!(%abs $S rhs.0);
                let quotient = match <$C>::BITS {
                    8 | 16 => $crate::__FixedMath::div_32_by_16(
                        dividend as u32, divisor as u16) as $U,
                    32 => $crate::__FixedMath::div_64_by_32(
                        dividend as u64, divisor as u32) as $U,
                    _ => $crate::__FixedMath::div_128_by_64(
                        dividend as u128, divisor as u64) as $U,
                };
                $crate::is![self.is_negative() != rhs.is_negative(),
                    (0 as $U).wrapping_sub(quotient), quotient]
            }

            /* comparison */

            /// Returns the smaller value.
            $vis const fn min(self, other: Self) -> Self { $crate::is![other.0 < self.0, other, self] }
            /// Returns the larger value.
            $vis const fn max(self, other: Self) -> Self { $crate::is![other.0 > self.0, other, self] }
            /// Returns the value clamped between `lo` and `hi`.
            $vis const fn clamp(self, lo: Self, hi: Self) -> Self { self.max(lo).min(hi) }
            /// Returns `true` if the value is negative.
            $vis const fn is_negative(self) -> bool {
                $crate::__fixed!(%is_negative $S self.0)
            }

            /* rounding */

            /// Returns the largest integer less than or equal to the value.
            $vis const fn floor(self) -> Self { Self(self.0 & !Self::FRAC_MASK) }
            /// Returns the smallest integer greater than or equal to the value,
            /// following the default overflow policy.
            $vis const fn ceil(self) -> Self {
                let floor = self.floor();
                $crate::is![floor.0 == self.0, floor, floor.add(Self::ONE)]
            }
            /// Returns the integer part, rounded towards zero.
            $vis const fn trunc(self) -> Self {
                $crate::is![self.is_negative(), self.ceil(), self.floor()]
            }
            /// Returns the nearest integer, rounding half up,
            /// following the default overflow policy.
            $vis const fn round(self) -> Self { self.add(Self(Self::ONE.0 >> 1)).floor() }
            /// Returns the fractional part, `self - floor(self)`, in `[0, 1)`.
            $vis const fn fract(self) -> Self { Self(self.0 & Self::FRAC_MASK) }
        }

        $crate::__fixed_impl_base!(%op $Target, Add add AddAssign add_assign);
        $crate::__fixed_impl_base!(%op $Target, Sub sub SubAssign sub_assign);
        $crate::__fixed_impl_base!(%op $Target, Mul mul MulAssign mul_assign);
        $crate::__fixed_impl_base!(%op $Target, Div div DivAssign div_assign);
        $crate::__fixed_impl_base!(%sign $S $vis $P $Target, $F);
    };

    // operations that need negative values
    (%sign unsigned $vis:vis $P:ident $Target:ty, $F:literal) => {};
    (%sign signed $vis:vis $P:ident $Target:ty, $F:literal) => {
        /// # Signed operations.
        #[allow(dead_code)]
        impl $Target {
            $crate::__fixed_impl_base!(%carrier_unary $vis $P, neg, "Returns the negation",
                checked_neg, "attempt to negate with overflow", wrapping_neg, saturating_neg);
            $crate::__fixed_impl_base!(%carrier_unary $vis $P, abs, "Returns the absolute value",
                checked_abs, "attempt to take the absolute value with overflow",
                wrapping_abs, saturating_abs);

            /// Returns `-ONE`, `ZERO` or `ONE`, by the sign.
            $vis const fn signum(self) -> Self {
                $crate::is![self.0 > 0, Self::ONE, $crate::is![self.0 < 0, Self(-(1 << $F)),
                    Self::ZERO]]
            }
        }
        impl $crate::Neg for $Target {
            type Output = Self;
            fn neg(self) -> Self { Self::neg(self) }
        }
    };

    // binary operation implemented by the carrier, in every policy
    (%carrier_op $vis:vis $P:ident, $op:ident, $doc:literal,
        $checked:ident, $msg:literal, $wrapping:ident, $saturating:ident) => { $crate::paste! {
        #[doc = $doc ", following the default overflow policy."]
        $vis const fn $op(self, rhs: Self) -> Self {
            $crate::__fixed!(%default $P Self::$op(self, rhs))
        }
        #[doc = $doc ", wrapping on overflow."]
        $vis const fn [<$op _wrapping>](self, rhs: Self) -> Self { Self(self.0.$wrapping(rhs.0)) }
        #[doc = $doc ", saturating on overflow."]
        $vis const fn [<$op _saturating>](self, rhs: Self) -> Self {
            Self(self.0.$saturating(rhs.0))
        }
        #[doc = $doc ", or `None` on overflow."]
        $vis const fn [<$op _checked>](self, rhs: Self) -> Option<Self> {
            match self.0.$checked(rhs.0) { Some(v) => Some(Self(v)), None => None }
        }
        #[doc = $doc "."]
        /// # Panics
        /// Panics on overflow.
        $vis const fn [<$op _strict>](self, rhs: Self) -> Self {
            match self.0.$checked(rhs.0) { Some(v) => Self(v), None => panic!($msg) }
        }
    }};
    // unary operation implemented by the carrier, in every policy
    (%carrier_unary $vis:vis $P:ident, $op:ident, $doc:literal,
        $checked:ident, $msg:literal, $wrapping:ident, $saturating:ident) => { $crate::paste! {
        #[doc = $doc ", following the default overflow policy."]
        $vis const fn $op(self) -> Self { $crate::__fixed!(%default $P Self::$op(self)) }
        #[doc = $doc ", wrapping on overflow."]
        $vis const fn [<$op _wrapping>](self) -> Self { Self(self.0.$wrapping()) }
        #[doc = $doc ", saturating on overflow."]
        $vis const fn [<$op _saturating>](self) -> Self { Self(self.0.$saturating()) }
        #[doc = $doc ", or `None` on overflow."]
        $vis const fn [<$op _checked>](self) -> Option<Self> {
            match self.0.$checked() { Some(v) => Some(Self(v)), None => None }
        }
        #[doc = $doc "."]
        /// # Panics
        /// Panics on overflow.
        $vis const fn [<$op _strict>](self) -> Self {
            match self.0.$checked() { Some(v) => Self(v), None => panic!($msg) }
        }
    }};
    // operator traits, following the default overflow policy
    (%op $Target:ty, $Op:ident $op:ident $OpAs:ident $op_as:ident) => {
        impl $crate::$Op for $Target {
            type Output = Self;
            fn $op(self, rhs: Self) -> Self { Self::$op(self, rhs) }
        }
        impl $crate::$OpAs for $Target {
            fn $op_as(&mut self, rhs: Self) { *self = Self::$op(*self, rhs); }
        }
    };
}
#[doc(hidden)]
pub use __fixed_impl_base· as __fixed_impl_base;
