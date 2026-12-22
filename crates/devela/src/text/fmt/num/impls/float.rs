// Generated from the current FmtNum method implementations.
// Only requested families expand into methods.
#[doc(hidden)]
#[macro_export]
macro_rules! __fmt_num_impl_float· {
    (core $Type:ty, $t:ty | $u:ty) => {
        impl $Type {
            /// Writes the floating-point number in fixed-point decimal form into `buf`
            /// starting at `pos`, using exactly `fract_len` fractional digits.
            ///
            /// Returns the number of bytes written, or `0` if the buffer is too small.
            ///
            /// The operation is atomic: on failure, nothing is written.
            /// Negative values are preceded by the `'-'` sign.
            ///
            /// The value is rounded to the nearest, with ties to even, like Rust does in `{:.2}`.
            /// Use [`write_fmt`][Self::write_fmt] with `FmtNumRound::Truncate`
            /// to leave out the remaining digits instead, which is faster.
            pub const fn write(self, buf: &mut [u8], pos: usize, fract_len: u16) -> usize {
                self.write_fmt(buf, pos, $crate::FmtNumConf::new_float(0, fract_len))
            }

            /// Writes the floating-point number in fixed-point decimal form into `buf`
            /// starting at `pos`, using the given formatting configuration.
            ///
            /// Returns the number of bytes written, or `0` if the buffer is too small.
            ///
            /// The operation is atomic: on failure, nothing is written.
            ///
            /// The emitted sign, any leading zero-padding, the number of fractional digits
            /// and how they are rounded are controlled by `conf`.
            pub const fn write_fmt(self, buf: &mut [u8], mut pos: usize, conf: $crate::FmtNumConf)
                -> usize {
                use $crate::{Digits, is, whilst, write_at};
                let neg = self.0.is_sign_negative();
                let (integ, mut fract, round_up) = self._parts(conf);
                let int_digits = Digits(integ).count_digits10() as u16;
                let shape = conf.shape(neg, int_digits);
                let needed = shape.total();
                if needed > buf.len().saturating_sub(pos) { return 0; }
                // emit sign, zero padding, int digits, dot and fract digits
                if shape.prefix > 0 { write_at![buf, +=pos, is![neg, b'-', b'+']]; }
                whilst! { _i in 0..(shape.left - int_digits); { write_at![buf, +=pos, b'0']; }}
                pos += Digits(integ).write_digits10(buf, pos);
                if conf.fract > 0 {
                    write_at![buf, +=pos, b'.'];
                    whilst! { _i in 0..conf.fract; {
                        fract *= 10;
                        write_at![buf, +=pos, b'0' + (fract >> Self::_FRACT_BITS) as u8];
                        fract &= Self::_FRACT_MASK;
                    }}
                    // increment the last digit, carrying over the nines
                    let mut left = is![round_up, conf.fract, 0];
                    while left > 0 {
                        pos -= 1;
                        if buf[pos] != b'9' { buf[pos] += 1; break; }
                        buf[pos] = b'0';
                        left -= 1;
                    }
                }
                needed
            }

            /// Returns the measured shape of the floating-point to be formatted.
            pub const fn measure(self, fract_len: u16) -> $crate::FmtNumShape {
                self.measure_fmt($crate::FmtNumConf::new_float(0, fract_len))
            }

            /// Returns the measured shape of the floating-point to be formatted,
            /// using the given formatting configuration.
            pub const fn measure_fmt(self, conf: $crate::FmtNumConf) -> $crate::FmtNumShape {
                let int_digits = $crate::Digits(self._parts(conf).0).count_digits10() as u16;
                conf.shape(self.0.is_sign_negative(), int_digits)
            }

            // The fraction bits of the scaled fractional part, leaving room to multiply by 10.
            const _FRACT_BITS: u32 = <$u>::BITS - 4;
            const _FRACT_MASK: $u = (1 << Self::_FRACT_BITS) - 1;

            // Returns the integral part once rounded, the fractional part scaled by
            // `2^_FRACT_BITS`, and whether the last fractional digit has to be incremented.
            const fn _parts(self, conf: $crate::FmtNumConf) -> ($u, $u, bool) {
                use $crate::is;
                let mut integ = self.0.abs() as $u;
                let fract = self._fract();
                if fract == 0 || matches!(conf.round, $crate::FmtNumRound::Truncate) {
                    return (integ, fract, false);
                }
                const HALF: $u = 1 << (<$u>::BITS - 5);
                let (mut rem, mut nines, mut odd) = (fract, true, integ % 2 == 1);
                let mut i = 0;
                while i < conf.fract && rem != 0 {
                    rem *= 10;
                    let digit = (rem >> Self::_FRACT_BITS) as u8;
                    rem &= Self::_FRACT_MASK;
                    nines &= digit == 9;
                    odd = digit % 2 == 1;
                    i += 1;
                }
                let round_up = rem > HALF || (rem == HALF && odd);
                is![round_up && nines, integ += 1];
                (integ, fract, round_up)
            }

            // Returns the magnitude of the fractional part, scaled by `2^_FRACT_BITS`.
            //
            // It's exact unless the number is too small, when the lowest bit
            // is set if any of the bits left out is.
            const fn _fract(self) -> $u {
                use $crate::is;
                const MANT: u32 = <$t>::MANTISSA_DIGITS - 1;
                const MAX_EXP: u32 = <$t>::MAX_EXP as u32;
                let bits = self.0.to_bits();
                let exp = (bits >> MANT) as u32 & (2 * MAX_EXP - 1);
                let mant = (bits & ((1 << MANT) - 1)) as $u;
                let (mant, exp) = is![exp == 0, (mant, 1), (mant | (1 << MANT), exp)];
                // The magnitude is `mant / 2^scale`.
                if exp >= MAX_EXP - 1 + MANT { return 0; } // an integer, infinite or NaN
                let scale = MAX_EXP - 1 + MANT - exp;
                let fract = is![scale <= MANT, mant & ((1 << scale) - 1), mant];
                if scale <= Self::_FRACT_BITS { return fract << (Self::_FRACT_BITS - scale); }
                let lost = scale - Self::_FRACT_BITS;
                is![lost > MANT, return (fract != 0) as $u];
                (fract >> lost) | (fract & ((1 << lost) - 1) != 0) as $u
            }
        }
    };
    (group $Type:ty, $t:ty | $u:ty) => {
        impl $Type {
            /// Writes the formatted number with optional digit grouping.
            ///
            /// Grouping is applied to the *rendered* digit sequences on both sides of the radix,
            /// after sign emission, zero-padding, and precision handling have been accounted for.
            ///
            /// # Invariants
            /// - Grouping assumes 1-byte separators and ASCII digits.
            /// - `conf.int` specifies the minimum width of the *entire* left block
            ///   (integral digits + zero padding + grouping separators), excluding the sign.
            /// - `conf.fract` specifies the fractional precision before grouping is applied
            ///   to the rendered fractional digit sequence.
            /// - On failure, nothing is written (atomic operation).
            pub const fn write_group(self, buf: &mut [u8], pos: usize,
                conf: $crate::FmtNumConf, group: $crate::FmtNumGroup) -> usize {
                use $crate::{Boundary1d, is};
                // Fast path: grouping disabled on both sides.
                if (group.left_len == 0 || group.left_sep.is_none())
                    && (group.right_len == 0 || group.right_sep.is_none())
                {
                    return self.write_fmt(buf, pos, conf);
                }
                // Sign and digit count, without zero-padding.
                let bare = self.measure_fmt(conf.with_int(0));
                let (emit_sign, integ_digits) = (bare.prefix > 0, bare.left);

                /* left (integral) side */

                // Target minimum width of the left block (excluding sign unless pad_sign is set).
                let mut target_left = conf.int;
                if conf.pad_sign && emit_sign && target_left > 0 {
                    target_left -= 1;
                }
                // Compute minimal digit count so that: digits + grouping seps >= target_left.
                let left_digits = group.digits_for_grouped_width(Boundary1d::Lower,
                    integ_digits, target_left);

                /* right (fractional) side */

                // Fractional digit count is fixed by configuration.
                let fract_digits = conf.fract;
                // Compute minimal digit count so that: digits + grouping seps >= target_right.
                let right_digits = group.digits_for_grouped_width(Boundary1d::Upper,
                    fract_digits, fract_digits);

                // Adjusted configuration.
                let conf2 = $crate::FmtNumConf {
                    int: is![conf.pad_sign && emit_sign, left_digits + 1, left_digits],
                    fract: right_digits,
                    ..conf
                };

                // Measure final layout.
                let raw_shape = self.measure_fmt(conf2);
                let g_shape = self.measure_group(conf2, group);
                let (raw_len, final_len) = (raw_shape.total(), g_shape.total());
                if final_len > buf.len().saturating_sub(pos) { return 0; }

                // Write ungrouped.
                let written = self.write_fmt(buf, pos, conf2);
                if written == 0 { return 0; }

                /* Backward expansion */

                let mut src = pos + raw_len;
                let mut dst = pos + final_len;
                // Counters for both sides of the radix.
                let mut left_left = raw_shape.left;
                let mut right_left = raw_shape.right;
                let mut left_group = 0u16;
                let left_len = group.left_len as u16;
                let right_len = group.right_len as u16;
                let has_left = group.left_len != 0 && group.left_sep.is_some();
                let has_right = group.right_len != 0 && group.right_sep.is_some();
                while src > pos {
                    src -= 1;
                    dst -= 1;
                    let b = buf[src];
                    buf[dst] = b;
                    // Fractional side (right of radix)
                    if b >= b'0' && b <= b'9' && right_left > 0 {
                        right_left -= 1;
                        // (groups count from the radix, so the last one can be shorter)
                        if has_right && right_left > 0 && right_left % right_len == 0 {
                            dst -= 1;
                            buf[dst] = $crate::unwrap![some group.right_sep] as u8;
                        }
                        continue;
                    }
                    // Integral side (left of radix)
                    if b >= b'0' && b <= b'9' && left_left > 0 {
                        left_left -= 1;
                        if has_left {
                            left_group += 1;
                            if left_left > 0 && left_group == left_len {
                                dst -= 1;
                                buf[dst] = $crate::unwrap![some group.left_sep] as u8;
                                left_group = 0;
                            }
                        }
                    }
                }
                final_len
            }

            /// Returns the measured shape of the number after applying digit grouping.
            ///
            /// This first measures the formatted number using `measure_fmt`, then
            /// accounts for any additional separator glyphs introduced by grouping.
            ///
            /// Grouping assumes 1-byte separators and ASCII digits.
            pub const fn measure_group(self, conf: $crate::FmtNumConf, group: $crate::FmtNumGroup)
                -> $crate::FmtNumShape {
                let mut shape = self.measure_fmt(conf);
                if group.left_len > 0 && group.left_sep.is_some() && shape.left > 0 {
                    let groups = (shape.left.saturating_sub(1)) / group.left_len as u16;
                    shape.left += groups;
                }
                if group.right_len > 0 && group.right_sep.is_some() && shape.right > 0 {
                    let groups = (shape.right.saturating_sub(1)) / group.right_len as u16;
                    shape.right += groups;
                }
                shape
            }
        }
    };
    (bytes $Type:ty, $t:ty | $u:ty) => {
        impl $Type {
            /// Formats the number into a provided buffer and returns it as a byte slice.
            ///
            /// This operation is atomic: if the buffer is too small, nothing is written.
            pub const fn as_bytes_into<'b>(&self, buf: &'b mut [u8], fract_len: u16) -> &'b [u8] {
                let len = self.write(buf, 0, fract_len); $crate::Slice::range_to(buf, len)
            }

            /// Formats the number into a provided buffer and returns it as a byte slice,
            /// using the given formatting configuration.
            ///
            /// This operation is atomic: if the buffer is too small, nothing is written.
            pub const fn as_bytes_into_fmt<'b>(&self, buf: &'b mut [u8], conf: $crate::FmtNumConf)
                -> &'b [u8] {
                let len = self.write_fmt(buf, 0, conf); $crate::Slice::range_to(buf, len)
            }

            /// Formats the number into a provided buffer and returns it as a byte slice.
            ///
            /// This operation is atomic: if the buffer is too small, nothing is written
            /// and it returns `None`.
            pub const fn as_bytes_into_checked<'b>(&self, buf: &'b mut [u8], fract_len: u16)
            -> Option<&'b [u8]> {
                let len = self.write(buf, 0, fract_len);
                if len == 0 { None } else { Some($crate::Slice::range_to(buf, len)) }
            }

            /// Formats the number into a provided buffer and returns it as a byte slice,
            /// using the given formatting configuration.
            ///
            /// This operation is atomic: if the buffer is too small, nothing is written
            /// and it returns `None`.
            pub const fn as_bytes_into_checked_fmt<'b>(&self, buf: &'b mut [u8],
                conf: $crate::FmtNumConf) -> Option<&'b [u8]> {
                let len = self.write_fmt(buf, 0, conf);
                if len == 0 { None } else { Some($crate::Slice::range_to(buf, len)) }
            }
        }
    };
    (str $Type:ty, $t:ty | $u:ty) => {
        impl $Type {
            const fn _as_str(slice: &[u8]) -> &str {
                match $crate::Str::from_utf8(slice) {
                    Ok(s) => s,
                    Err(_) => panic!("numeric formatter produced invalid UTF-8"),
                }
            }

            /// Formats the number into a provided buffer and returns it as a string slice.
            ///
            /// This operation is atomic: if the buffer is too small, nothing is written.
            /// # Features
            /// Uses the `unsafe_str` feature to avoid duplicated validation.
            pub const fn as_str_into<'b>(&self, buf: &'b mut [u8], fract_len: u16) -> &'b str {
                let len = self.write(buf, 0, fract_len);
                Self::_as_str($crate::Slice::range_to(buf, len))
            }

            /// Formats the number into a provided buffer and returns it as a string slice,
            /// using the given formatting configuration.
            ///
            /// This operation is atomic: if the buffer is too small, nothing is written.
            /// # Features
            /// Uses the `unsafe_str` feature to avoid duplicated validation.
            pub const fn as_str_into_fmt<'b>(&self, buf: &'b mut [u8],
                conf: $crate::FmtNumConf) -> &'b str {
                let len = self.write_fmt(buf, 0, conf);
                Self::_as_str($crate::Slice::range_to(buf, len))
            }

            /// Formats the number into a provided buffer and returns it as a string slice.
            ///
            /// This operation is atomic: if the buffer is too small, nothing is written
            /// and it returns `None`.
            /// # Features
            /// Uses the `unsafe_str` feature to avoid duplicated validation.
            pub const fn as_str_into_checked<'b>(&self, buf: &'b mut [u8], fract_len: u16)
            -> Option<&'b str> {
                let len = self.write(buf, 0, fract_len);
                $crate::is![len == 0, None, Some(Self::_as_str($crate::Slice::range_to(buf, len)))]
            }

            /// Formats the number into a provided buffer and returns it as a string slice,
            /// using the given formatting configuration.
            ///
            /// This operation is atomic: if the buffer is too small, nothing is written
            /// and it returns `None`.
            /// # Features
            /// Uses the `unsafe_str` feature to avoid duplicated validation.
            pub const fn as_str_into_checked_fmt<'b>(&self, buf: &'b mut [u8],
                conf: $crate::FmtNumConf) -> Option<&'b str> {
                let len = self.write_fmt(buf, 0, conf);
                $crate::is![len == 0, None, Some(Self::_as_str($crate::Slice::range_to(buf, len)))]
            }
        }
    };
    (string $Type:ty, $t:ty | $u:ty) => {
        impl $Type {
            /// Converts the number into an owned fixed-size string.
            ///
            /// This operation is atomic: if the buffer is too small, it returns an empty string.
            pub const fn as_string<const N: usize>(&self, fract_len: u16) -> $crate::StringU8<N> {
                let mut buf = [0u8; N]; let len = self.write(&mut buf, 0, fract_len);
                match $crate::StringU8::<N>::from_array_nleft(buf, len as u8) {
                    Ok(s) => s,
                    Err(_) => panic!("invalid numeric string or capacity"),
                }
            }

            /// Converts the number into an owned fixed-size string,
            /// using the given formatting configuration.
            ///
            /// This operation is atomic: if the buffer is too small, it returns an empty string.
            pub const fn as_string_fmt<const N: usize>(&self, conf: $crate::FmtNumConf)
                -> $crate::StringU8<N> {
                let mut buf = [0u8; N]; let len = self.write_fmt(&mut buf, 0, conf);
                match $crate::StringU8::<N>::from_array_nleft(buf, len as u8) {
                    Ok(s) => s,
                    Err(_) => panic!("invalid numeric string or capacity"),
                }
            }

            /// Converts the number into an owned fixed-size string.
            ///
            /// This operation is atomic: if the buffer is too small, it returns `None`.
            pub const fn as_string_checked<const N: usize>(&self, fract_len: u16)
                -> Option<$crate::StringU8<N>> {
                let mut buf = [0u8; N]; let len = self.write(&mut buf, 0, fract_len);
                if len == 0 { None }
                else { Some(match $crate::StringU8::<N>::from_array_nleft(buf, len as u8) {
                    Ok(s) => s,
                    Err(_) => panic!("invalid numeric string or capacity"),
                }) }
            }

            /// Converts the number into an owned fixed-size string,
            /// using the given formatting configuration.
            ///
            /// This operation is atomic: if the buffer is too small, it returns `None`.
            pub const fn as_string_checked_fmt<const N: usize>(&self, conf: $crate::FmtNumConf)
                -> Option<$crate::StringU8<N>> {
                let mut buf = [0u8; N]; let len = self.write_fmt(&mut buf, 0, conf);
                if len == 0 { None }
                else { Some(match $crate::StringU8::<N>::from_array_nleft(buf, len as u8) {
                    Ok(s) => s,
                    Err(_) => panic!("invalid numeric string or capacity"),
                }) }
            }
        }
    };
}

#[doc(inline)]
pub use __fmt_num_impl_float· as __fmt_num_impl_float;
