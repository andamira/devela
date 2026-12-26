//
//! Emits the `trig` operation family for [`fixed!`][crate::fixed].
//

/// Emits the `trig` family for a `fixed!`-generated type.
///
/// Uses methods of the `base` family.
#[doc(hidden)]
#[macro_export]
macro_rules! __fixed_impl_trig· {
    (policy[$P:ident] vis[$vis:vis] target[$Target:ty] carrier[$C:ty] up[$U:ty] frac[$F:literal]
    ) => {
        #[allow(dead_code)]
        impl $Target {
            /* tables: 256 intervals, built at compile time */

            /// `sin(2π·i/256)`.
            const TABLE_SIN: [$C; 257] = Self::table(0);
            /// `2^(i/256) - 1`.
            const TABLE_EXP2: [$C; 257] = Self::table(1);
            /// `log2(1 + i/256)`.
            const TABLE_LOG2: [$C; 257] = Self::table(2);
            /// `tanh(i/32)`.
            const TABLE_TANH: [$C; 257] = Self::table(3);

            const fn table(kind: u8) -> [$C; 257] {
                let mut table = [0; 257];
                let mut i = 0;
                while i < 257 {
                    let x = i as f64 / 256.0;
                    let y = match kind {
                        0 => $crate::__FixedMath::sin_turn(x),
                        1 => $crate::__FixedMath::exp2(x) - 1.0,
                        2 => $crate::__FixedMath::log2_1_2(1.0 + x),
                        _ => $crate::__FixedMath::tanh(x * 8.0),
                    };
                    table[i] = Self::from_f64(y).0;
                    i += 1;
                }
                table
            }
            /// Reads a table at `pos`, which has `FRAC_BITS` fraction bits and is below 256.
            const fn lerp(table: &[$C; 257], pos: $U) -> $U {
                let i = (pos >> $F) as usize;
                let (a, b) = (table[i], table[i + 1]);
                a as $U + (Self::mul_bits(b - a, pos as $C & Self::FRAC_MASK) >> $F)
            }
            /// The product of two carriers, extended from them instead of calculated
            /// in the wide one, which is much cheaper on small CPUs.
            const fn mul_bits(a: $C, b: $C) -> $U {
                $crate::is![<$C>::BITS == 16,
                    $crate::__FixedMath::mul_16(a as i16, b as i16) as $U, a as $U * b as $U]
            }

            /* constants with extra precision */

            /// A constant `k` scaled by `2^G`, with the largest `G` that keeps
            /// its products with any value within the wide carrier.
            const fn konst(k: f64) -> ($U, u32) {
                let g = <$C>::BITS - 1 - $crate::__FixedMath::int_bits(k);
                ((k * (1_u128 << g) as f64 + 0.5) as $U, g)
            }
            const K_INV_TAU: ($U, u32) = Self::konst(1.0 / core::f64::consts::TAU);
            const K_LOG2_E: ($U, u32) = Self::konst(core::f64::consts::LOG2_E);
            const K_LN_2: ($U, u32) = Self::konst(core::f64::consts::LN_2);
            /// Multiplies the bits `x` by a constant, keeping the fraction bits.
            const fn mul_konst(x: $C, k: ($U, u32)) -> $U {
                let product = Self::mul_bits(x, k.0 as $C);
                if cfg!(target_pointer_width = "16") && <$C>::BITS == 16 && k.1 >= 8 && k.1 < 16 {
                    return $crate::__FixedMath::shr_product(product as i32, k.1) as $U;
                }
                product >> k.1
            }

            /* trigonometric */

            /// Returns the sine of the value, in radians.
            $vis const fn sin(self) -> Self {
                if Self::NARROW_SIN { return self.sin_narrow(0); }
                Self::sin_turns(self.turns())
            }
            /// Returns the cosine of the value, in radians.
            $vis const fn cos(self) -> Self {
                if Self::NARROW_SIN { return self.sin_narrow(64); }
                Self::sin_turns(self.turns() + ((64 as $U) << $F))
            }
            /// Returns the tangent of the value, in radians, saturating where it diverges.
            $vis const fn tan(self) -> Self { self.sin().div_saturating(self.cos()) }

            /// Whether the sine can be calculated without products, in 16 bits.
            const NARROW_SIN: bool = <$C>::BITS == 16 && $F <= 8;
            /// Returns the sine of the value plus some 256ths of a turn.
            const fn sin_narrow(self, offset: u8) -> Self {
                // With 8 fraction bits, the low byte is the fraction. The rest wraps around.
                let turns = $crate::__FixedMath::turns_16(self.0 as i16) << (8 - $crate::is![$F < 8, $F, 8]);
                let [fraction, i] = turns.to_le_bytes();
                let (table, i) = (&Self::TABLE_SIN, i.wrapping_add(offset) as usize);
                let (a, b) = (table[i] as i16, table[i + 1] as i16);
                Self($crate::__FixedMath::lerp_3_bits(a, b, fraction) as $C)
            }

            /// Returns the angle in 256ths of a turn, with `FRAC_BITS` fraction bits.
            const fn turns(self) -> $U {
                let q = self.0 as $U * Self::K_INV_TAU.0; // turns · 2^(F+G)
                let g = Self::K_INV_TAU.1;
                $crate::is![g >= 8, q >> (g - 8), q << (8 - g)]
            }
            const fn sin_turns(pos: $U) -> Self {
                let pos = pos & (((256 as $U) << $F) - 1); // wraps negative angles too
                Self(Self::lerp(&Self::TABLE_SIN, pos) as $C)
            }

            /* exponential */

            /// Returns `2^self`, saturating.
            $vis const fn exp2(self) -> Self { Self::exp2_wide(self.0 as $U) }
            /// Returns `e^self`, saturating.
            $vis const fn exp(self) -> Self {
                Self::exp2_wide(Self::mul_konst(self.0, Self::K_LOG2_E))
            }
            /// Returns `2^x` for the bits `x`, saturating.
            const fn exp2_wide(x: $U) -> Self {
                if cfg!(target_pointer_width = "16") && Self::NARROW_EXP {
                    return Self::exp2_narrow(x);
                }
                let int = x >> $F;
                let frac = x & Self::FRAC_MASK as $U;
                // 2^frac in [1, 2), with FRAC_BITS fraction bits
                let m = ((1 as $U) << $F) + Self::lerp(&Self::TABLE_EXP2, frac << 8);
                let wide_bits = <$U>::BITS as $U;
                if int >= 0 {
                    $crate::is![int >= wide_bits - $F - 2, Self::MAX,
                        Self::narrow_saturating(m << int)]
                } else {
                    $crate::is![-int > $F + 1, Self::ZERO, Self((m >> -int) as $C)]
                }
            }

            /// Whether the exponential fits in 16 bits, and needs no interpolation.
            const NARROW_EXP: bool = <$C>::BITS == 16 && $F <= 8;
            /// The same bits, only with 16-bit shifts.
            const fn exp2_narrow(x: $U) -> Self {
                if x > <$C>::MAX as $U { return Self::MAX; }
                if x < <$C>::MIN as $U { return Self::ZERO; }
                let x = x as i16;
                let int = x >> ($F % 16); // (the `%` only matters in wider carriers)
                if int >= 15 - $F { return Self::MAX; }
                if int < -$F - 1 { return Self::ZERO; }
                // each fraction is exactly an entry of the table
                let i = (x as u16 & Self::FRAC_MASK as u16) << (8 - $crate::is![$F < 8, $F, 8]);
                let m = (1_u16 << ($F % 16)) + Self::TABLE_EXP2_REF[i as usize] as u16;
                Self($crate::is![int >= 0, m << int as u8, m >> int.unsigned_abs() as u8] as $C)
            }
            const TABLE_EXP2_REF: &[$C; 257] = &Self::TABLE_EXP2;

            /// Returns the base 2 logarithm, saturating. Zero and below give `MIN`.
            $vis const fn log2(self) -> Self {
                if self.0 <= 0 { return Self::MIN; }
                Self::narrow_saturating(self.log2_wide())
            }
            /// Returns the natural logarithm, saturating. Zero and below give `MIN`.
            $vis const fn ln(self) -> Self {
                if self.0 <= 0 { return Self::MIN; }
                Self::narrow_saturating(Self::mul_konst(self.log2().0, Self::K_LN_2))
            }
            /// Returns the base 2 logarithm, for a positive value, as wide bits.
            const fn log2_wide(self) -> $U {
                if cfg!(target_pointer_width = "16") && <$C>::BITS == 16 {
                    return self.log2_wide_narrow();
                }
                let r = self.0 as $U;
                let msb = (<$U>::BITS - 1 - r.leading_zeros()) as i32;
                let m = <$C>::BITS as i32; // normalize the mantissa to 1 at bit m
                let frac = (r << (m - msb)) - ((1 as $U) << m);
                let shift = m - 8 - $F; // to 256ths with FRAC_BITS fraction bits
                let pos = $crate::is![shift >= 0, frac >> shift, frac << -shift];
                (((msb - $F) as $U) << $F) + Self::lerp(&Self::TABLE_LOG2, pos)
            }
            /// The same bits, for CPUs that can't count leading zeros.
            const fn log2_wide_narrow(self) -> $U {
                let (msb, frac) = $crate::__FixedMath::normalize_16(self.0 as u16);
                // to 256ths with FRAC_BITS fraction bits (the `%` only matters in wider carriers)
                let pos = (((frac as u32) << 8) >> (16 - $F % 16)) as $U;
                (((msb as i32 - $F) as $U) << $F) + Self::lerp(&Self::TABLE_LOG2, pos)
            }
            /// Returns `self^y`, saturating. Zero and below give zero.
            $vis const fn pow(self, y: Self) -> Self {
                if self.0 <= 0 { return Self::ZERO; }
                let l = self.log2();
                Self::exp2_wide((l.0 as $U * y.0 as $U) >> $F)
            }
            /// Returns the square root, rounded down. Zero and below give zero.
            $vis const fn sqrt(self) -> Self {
                if self.0 <= 0 { return Self::ZERO; }
                let n = (self.0 as $U) << $F;
                if cfg!(target_pointer_width = "16") && $F + 3 <= <$C>::BITS && <$C>::BITS > 8 {
                    return Self(Self::sqrt_by_digits(n) as $C);
                }
                Self(n.isqrt() as $C)
            }
            /// The same root, for CPUs without wide products and quotients.
            const fn sqrt_by_digits(n: $U) -> $U {
                match <$C>::BITS {
                    8 | 16 => $crate::__FixedMath::sqrt_32(n as u32) as $U,
                    32 => $crate::__FixedMath::sqrt_64(n as u64) as $U,
                    _ => $crate::__FixedMath::sqrt_128(n as u128) as $U,
                }
            }

            /* hyperbolic */

            /// Returns the hyperbolic sine, saturating.
            $vis const fn sinh(self) -> Self {
                let (e, ei) = (self.exp().0 as $U, self.neg_saturating().exp().0 as $U);
                Self::narrow_saturating((e - ei) >> 1)
            }
            /// Returns the hyperbolic cosine, saturating.
            $vis const fn cosh(self) -> Self {
                let (e, ei) = (self.exp().0 as $U, self.neg_saturating().exp().0 as $U);
                Self::narrow_saturating((e + ei) >> 1)
            }
            /// Returns the hyperbolic tangent.
            $vis const fn tanh(self) -> Self {
                let pos = (self.abs_saturating().0 as $U) << 5; // 32nds
                let t = $crate::is![pos >> $F >= 256, (1 as $U) << $F,
                    Self::lerp(&Self::TABLE_TANH, pos)];
                Self($crate::is![self.0 < 0, -t, t] as $C)
            }

            /* angles */

            /// Converts degrees to radians.
            $vis const fn radians(self) -> Self {
                Self::narrow_saturating(Self::mul_konst(self.0, Self::K_RADIANS))
            }
            /// Converts radians to degrees, saturating.
            $vis const fn degrees(self) -> Self {
                Self::narrow_saturating(Self::mul_konst(self.0, Self::K_DEGREES))
            }
            const K_RADIANS: ($U, u32) = Self::konst(core::f64::consts::PI / 180.0);
            const K_DEGREES: ($U, u32) = Self::konst(180.0 / core::f64::consts::PI);
        }
    };
}
#[doc(hidden)]
pub use __fixed_impl_trig· as __fixed_impl_trig;
