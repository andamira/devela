//
//! Emits the `fmt` operation family for [`fixed!`][crate::fixed].
//

/// Emits the `fmt` family for a `fixed!`-generated type.
///
/// It doesn't depend on `text`, so that fixed-point types only need `num`.
#[doc(hidden)]
#[macro_export]
macro_rules! __fixed_impl_fmt· {
    (sign[$S:ident] policy[$P:ident] vis[$vis:vis] target[$Target:ty]
        carrier[$C:ty] up[$U:ty] frac[$F:literal]
    ) => {
        /// # Decimal text formatting.
        #[allow(dead_code)]
        impl $Target {
            /// The maximum number of bytes needed to write any value with [`write_to`][Self::write_to].
            $vis const MAX_LEN: usize = {
                // the sign, the largest integral digits, the dot and the fractional digits
                let int = $crate::__fixed!(%max_abs $S $C) >> $F;
                (<$C>::MIN != 0) as usize + int.ilog10() as usize + 1 + ($F > 0) as usize + $F
            };

            /// Writes the exact decimal value, without trailing zeros.
            ///
            /// Every value has a finite decimal form, of at most `FRAC_BITS` fractional digits.
            /// Returns the number of bytes written.
            ///
            /// # Errors
            /// Returns the required length if `buf` is too small, leaving it unmodified.
            $vis const fn write_to(self, buf: &mut [u8]) -> Result<usize, usize> {
                self.write_to_rounded(buf, self.exact_fract_len())
            }
            /// Writes the decimal value with exactly `fract_len` fractional digits,
            /// rounded to the nearest, with ties to even, like the precision in `{:.2}`.
            ///
            /// Returns the number of bytes written.
            ///
            /// # Errors
            /// Returns the required length if `buf` is too small, leaving it unmodified.
            $vis const fn write_to_rounded(self, buf: &mut [u8], fract_len: u16)
                -> Result<usize, usize> {
                let neg = $crate::__fixed!(%is_negative $S self.0) as usize;
                match self.write_abs(buf, neg, fract_len) {
                    Ok(len) => {
                        if neg == 1 { buf[0] = b'-'; }
                        Ok(neg + len)
                    }
                    Err(needed) => Err(neg + needed),
                }
            }
            /// Writes the magnitude from `pos`, without a sign, rounded like
            /// [`write_to_rounded`][Self::write_to_rounded].
            ///
            /// Returns the number of bytes written. This is the method that
            /// `fmt_num!` needs from a custom carrier, with `is_negative`.
            ///
            /// # Errors
            /// Returns the length of the magnitude if it doesn't fit in `buf` from `pos`,
            /// leaving it unmodified.
            $vis const fn write_abs(self, buf: &mut [u8], pos: usize, fract_len: u16)
                -> Result<usize, usize> {
                const ONE: $U = 1 << $F;
                const MASK: $U = ONE - 1;
                let fract_len = fract_len as usize;
                let abs = $crate::__fixed!(%abs $S self.0);
                let mut int = abs >> $F;

                // Find out how the digits left out round, and whether that reaches the integer.
                let mut rem = abs as $U & MASK;
                let (mut i, mut nines, mut odd) = (0, true, int % 2 == 1);
                while i < fract_len && rem != 0 {
                    rem *= 10;
                    let digit = rem >> $F;
                    rem &= MASK;
                    nines &= digit == 9;
                    odd = digit % 2 == 1;
                    i += 1;
                }
                let round_up = rem * 2 > ONE || (rem * 2 == ONE && odd);
                if round_up && nines { int += 1; }

                let int_len = $crate::is![int == 0, 1, int.ilog10() as usize + 1];
                let needed = int_len + (fract_len > 0) as usize + fract_len;
                if buf.len().saturating_sub(pos) < needed { return Err(needed); }

                let (dot, end) = (pos + int_len, pos + needed);
                i = dot;
                while i > pos {
                    i -= 1;
                    buf[i] = b'0' + (int % 10) as u8;
                    int /= 10;
                }
                if fract_len > 0 {
                    buf[dot] = b'.';
                    rem = abs as $U & MASK;
                    i = dot + 1;
                    while i < end {
                        rem *= 10;
                        buf[i] = b'0' + (rem >> $F) as u8;
                        rem &= MASK;
                        i += 1;
                    }
                    while round_up && i > dot + 1 {
                        i -= 1;
                        if buf[i] != b'9' { buf[i] += 1; break; }
                        buf[i] = b'0';
                    }
                }
                Ok(needed)
            }

            /// Writes the exact decimal value, and returns the written string slice.
            ///
            /// # Errors
            /// Returns the required length if `buf` is too small, leaving it unmodified.
            $vis const fn to_str(self, buf: &mut [u8]) -> Result<&str, usize> {
                self.to_str_rounded(buf, self.exact_fract_len())
            }
            /// Writes the decimal value with exactly `fract_len` fractional digits,
            /// rounded to the nearest, with ties to even, and returns the written string slice.
            ///
            /// # Errors
            /// Returns the required length if `buf` is too small, leaving it unmodified.
            $vis const fn to_str_rounded(self, buf: &mut [u8], fract_len: u16)
                -> Result<&str, usize> {
                match self.write_to_rounded(buf, fract_len) {
                    Ok(len) => match ::core::str::from_utf8($crate::Slice::range_to(buf, len)) {
                        Ok(s) => Ok(s),
                        Err(_) => unreachable!(), // only ASCII is written
                    },
                    Err(needed) => Err(needed),
                }
            }

            /// Returns how many fractional digits the exact decimal value has.
            const fn exact_fract_len(self) -> u16 {
                // `n / 2^k`, with `n` odd, has exactly `k` fractional digits
                u32::saturating_sub($F, self.0.trailing_zeros()) as u16
            }
        }

        /// Shows the exact decimal value.
        ///
        /// A precision set in the format string, as in `{:.2}`, rounds it to at most that many
        /// fractional digits. It never shows more than `FRAC_BITS`, since the rest are zeros.
        impl $crate::Display for $Target {
            fn fmt(&self, f: &mut $crate::Formatter<'_>) -> $crate::FmtResult {
                let fract_len = match f.precision() {
                    Some(precision) => precision.min($F) as u16,
                    None => self.exact_fract_len(),
                };
                let neg = $crate::__fixed!(%is_negative $S self.0);
                let mut buf = [0; Self::MAX_LEN];
                match self.to_str_rounded(&mut buf, fract_len) {
                    // it adds the sign, width, fill and alignment
                    Ok(s) => f.pad_integral(!neg, "", s.trim_start_matches('-')),
                    Err(_) => unreachable!(), // it always fits in `MAX_LEN`
                }
            }
        }
    };
}
#[doc(hidden)]
pub use __fixed_impl_fmt· as __fixed_impl_fmt;
