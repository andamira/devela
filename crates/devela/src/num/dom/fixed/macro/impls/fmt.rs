//
//! Emits the `fmt` operation family for [`fixed!`][crate::fixed].
//

/// Emits the `fmt` family for a `fixed!`-generated type.
///
/// It doesn't depend on `text`, so that fixed-point types only need `num`.
#[doc(hidden)]
#[macro_export]
macro_rules! __fixed_impl_fmt· {
    (policy[$P:ident] vis[$vis:vis] target[$Target:ty] carrier[$C:ty] up[$U:ty] frac[$F:literal]
    ) => {
        /// # Decimal text formatting.
        #[allow(dead_code)]
        impl $Target {
            /// The maximum number of bytes needed to write any value with [`write_to`][Self::write_to].
            $vis const MAX_LEN: usize = {
                // the sign, the integral digits of `MIN`, the dot and the fractional digits
                1 + (<$C>::MIN.unsigned_abs() >> $F).ilog10() as usize + 1 + ($F > 0) as usize + $F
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
                const ONE: $U = 1 << $F;
                const MASK: $U = ONE - 1;
                let fract_len = fract_len as usize;
                let neg = self.0 < 0;
                let abs = self.0.unsigned_abs();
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
                let dot = neg as usize + int_len;
                let needed = dot + (fract_len > 0) as usize + fract_len;
                if buf.len() < needed { return Err(needed); }

                if neg { buf[0] = b'-'; }
                i = dot;
                while i > neg as usize {
                    i -= 1;
                    buf[i] = b'0' + (int % 10) as u8;
                    int /= 10;
                }
                if fract_len > 0 {
                    buf[dot] = b'.';
                    rem = abs as $U & MASK;
                    i = dot + 1;
                    while i < needed {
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

        /// Shows the exact decimal value, or rounded to the given precision.
        impl $crate::Display for $Target {
            fn fmt(&self, f: &mut $crate::Formatter<'_>) -> $crate::FmtResult {
                use $crate::{FmtAlignment as Align, FmtWrite as _};
                // Digits past `FRAC_BITS` are always zeros, written apart from the buffer.
                let fract_len = f.precision().unwrap_or(self.exact_fract_len() as usize);
                let zeros = fract_len.saturating_sub($F);
                let mut buf = [0; Self::MAX_LEN];
                let text = match self.to_str_rounded(&mut buf, (fract_len - zeros) as u16) {
                    Ok(s) => s,
                    Err(_) => unreachable!(), // it always fits in `MAX_LEN`
                };
                let (sign, digits) = match text.strip_prefix('-') {
                    Some(digits) => ("-", digits),
                    None => ($crate::is![f.sign_plus(), "+", ""], text),
                };
                let dot = $crate::is![$F == 0 && zeros > 0, ".", ""];

                let len = sign.len() + digits.len() + dot.len() + zeros;
                let pad = f.width().unwrap_or(0).saturating_sub(len);
                let (fill, zero_pad) = (f.fill(), f.sign_aware_zero_pad());
                let (before, after) = match f.align() {
                    _ if zero_pad => (0, 0),
                    Some(Align::Left) => (0, pad),
                    Some(Align::Center) => (pad / 2, pad - pad / 2),
                    _ => (pad, 0),
                };
                for _ in 0..before { f.write_char(fill)?; }
                f.write_str(sign)?;
                if zero_pad { for _ in 0..pad { f.write_char('0')?; } }
                f.write_str(digits)?;
                f.write_str(dot)?;
                for _ in 0..zeros { f.write_char('0')?; }
                for _ in 0..after { f.write_char(fill)?; }
                Ok(())
            }
        }
    };
}
#[doc(hidden)]
pub use __fixed_impl_fmt· as __fixed_impl_fmt;
