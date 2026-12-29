// NOTES
// Design of `take_ascii_decimal`:
// - It only delimits. Conversion is up to the caller, like `str::parse::<f64>` (not const).
// - Strict grammar: `[+-] D+ [. D+] [(e|E) [+-] D+]`. Requiring digits on both sides
//   of the dot keeps ranges like `1..5` whole, and matches JSON and TOML.
// - An incomplete tail, as in `1.` or `1e+`, is left unread instead of being an error.
// - Integers match too: a caller that cares checks the range for `.`, `e` or `E`.
// - With no errors to report, it returns an `Option`, like `take_ascii_ident`.
// - Rules of each format (leading zeros, `+`, `_`, `inf`, `nan`) belong to its own layer.
//
// Possible improvements and extensions, mostly gaps against `fmt_num!`:
// - Digit groups: the output of `write_group`, like `1,234.567_8`, isn't read back,
//   neither here nor by the integer methods. It needs the separators of `FmtNumGroup`,
//   and a buffer of the caller to remove them, since the range can't be parsed as is.
// - Non-finite values: `inf` and `nan` aren't recognized. `fmt_num!` doesn't write
//   them either: infinity saturates to the largest integer and NaN writes `0`.
//   That should be decided there first.
// - Lenient forms accepted by `f64::from_str`, like `.5` and `1.`.
// - Const conversion to floats, and to `fixed!` types.
// - Report the parts found (sign, integral, fraction, exponent), like `FmtNumShape`.
// - Integers of 128 bits, which `fmt_num!` writes.

#[cfg(doc)]
use crate::TextParseErrorKind;
use crate::{Ascii, TextParseError, TextRange, TextScanner, TextUnit, is, unwrap, whilst};

/// ASCII numeric parsing.
impl<'a> TextScanner<'a> {
    /* unsigned 64-bit */

    /// Consumes an ASCII unsigned decimal 64-bit integer prefix.
    ///
    /// Returns:
    /// - `Ok(Some(value))` if one or more digits were consumed.
    /// - `Ok(None)` if the next byte is not an ASCII decimal digit.
    /// - `Err(...)` on numeric overflow.
    ///
    /// On overflow, the scanner stops before the offending digit.
    pub const fn take_ascii_u64(&mut self) -> Result<Option<u64>, TextParseError> {
        self.take_ascii_u64_radix(10)
    }
    /// Consumes an ASCII unsigned decimal 64-bit integer, or returns an error.
    ///
    /// Returns [`InvalidDigit`][TextParseErrorKind::InvalidDigit] if no
    /// decimal integer starts at the current cursor.
    pub const fn expect_ascii_u64(&mut self) -> Result<u64, TextParseError> {
        match unwrap![ok self.take_ascii_u64()] {
            Some(value) => Ok(value),
            None => Err(TextParseError::invalid_digit(self.cursor)),
        }
    }

    /// Consumes an ASCII unsigned 64-bit integer prefix in `radix`.
    ///
    /// Radices from 2 through 36 are supported. ASCII letters are
    /// case-insensitive and represent digits 10 through 35.
    ///
    /// Base prefixes and digit separators are not recognized. For example,
    /// hexadecimal input should be `FF`, not `0xFF`.
    ///
    /// Returns:
    /// - `Ok(Some(value))` if one or more valid digits were consumed.
    /// - `Ok(None)` if the next byte is not a digit in `radix`.
    /// - `Err(...)` on numeric overflow.
    ///
    /// On overflow, the scanner stops before the offending digit.
    ///
    /// # Panics
    /// Panics if `radix` is outside `2..=36`.
    pub const fn take_ascii_u64_radix(
        &mut self,
        radix: u32,
    ) -> Result<Option<u64>, TextParseError> {
        assert_ascii_radix(radix);
        let radix_u64 = radix as u64;
        let (mut value, mut saw_digit) = (0_u64, false);
        whilst! { let Some(byte) = self.peek_byte(); {
            let digit = match Ascii::digit_value(byte) {
                Some(digit) if (digit as u32) < radix => digit as u64,
                _ => break,
            };
            let Some(next) = value.checked_mul(radix_u64) else {
                return Err(TextParseError::overflow(self.cursor));
            };
            let Some(next) = next.checked_add(digit) else {
                return Err(TextParseError::overflow(self.cursor));
            };
            value = next;
            self._cursor_bump(1);
            saw_digit = true;
        }}
        if saw_digit { Ok(Some(value)) } else { Ok(None) }
    }

    /// Consumes an ASCII unsigned 64-bit integer in `radix`, or returns an error.
    ///
    /// Returns [`InvalidDigit`][TextParseErrorKind::InvalidDigit] if no
    /// integer in `radix` starts at the current cursor.
    ///
    /// # Panics
    /// Panics if `radix` is outside `2..=36`.
    pub const fn expect_ascii_u64_radix(&mut self, radix: u32) -> Result<u64, TextParseError> {
        match unwrap![ok self.take_ascii_u64_radix(radix)] {
            Some(value) => Ok(value),
            None => Err(TextParseError::invalid_digit(self.cursor)),
        }
    }

    /* signed 64-bit */

    /// Consumes an ASCII signed decimal 64-bit integer prefix.
    ///
    /// An optional leading `+` or `-` is accepted.
    ///
    /// A sign not followed by a decimal digit is not consumed and produces
    /// `Ok(None)`.
    ///
    /// On overflow, the scanner stops before the offending digit.
    pub const fn take_ascii_i64(&mut self) -> Result<Option<i64>, TextParseError> {
        self.take_ascii_i64_radix(10)
    }
    /// Consumes an ASCII signed decimal 64-bit integer, or returns an error.
    ///
    /// Returns [`InvalidDigit`][TextParseErrorKind::InvalidDigit] if no
    /// signed decimal integer starts at the current cursor.
    pub const fn expect_ascii_i64(&mut self) -> Result<i64, TextParseError> {
        match unwrap![ok self.take_ascii_i64()] {
            Some(value) => Ok(value),
            None => Err(TextParseError::invalid_digit(self.cursor)),
        }
    }

    /// Consumes an ASCII signed 64-bit integer prefix in `radix`.
    ///
    /// An optional leading `+` or `-` is accepted. A sign is consumed only
    /// when immediately followed by a valid digit in `radix`.
    ///
    /// Radices from 2 through 36 are supported. ASCII letters are
    /// case-insensitive and represent digits 10 through 35.
    ///
    /// Base prefixes and digit separators are not recognized.
    ///
    /// On overflow, the scanner stops before the offending digit.
    ///
    /// # Panics
    /// Panics if `radix` is outside `2..=36`.
    pub const fn take_ascii_i64_radix(
        &mut self,
        radix: u32,
    ) -> Result<Option<i64>, TextParseError> {
        assert_ascii_radix(radix);
        let negative = match self.peek_byte() {
            Some(b'-') => {
                is! { !is_ascii_digit_in_radix(self.peek_byte_at(1), radix), return Ok(None) }
                self._cursor_bump(1);
                true
            }
            Some(b'+') => {
                is! { !is_ascii_digit_in_radix(self.peek_byte_at(1), radix), return Ok(None) }
                self._cursor_bump(1);
                false
            }
            byte if is_ascii_digit_in_radix(byte, radix) => false,
            _ => return Ok(None),
        };
        let radix_i64 = radix as i64;
        let mut value = 0_i64;
        whilst! { let Some(byte) = self.peek_byte(); {
            let digit = match Ascii::digit_value(byte) {
                Some(digit) if (digit as u32) < radix => digit as i64,
                _ => break,
            };
            let Some(next) = value.checked_mul(radix_i64) else {
                return Err(TextParseError::overflow(self.cursor));
            };
            // Accumulating negative values directly allows i64::MIN without
            // requiring an intermediate positive magnitude that cannot fit.
            let next = if negative { next.checked_sub(digit) } else { next.checked_add(digit) };
            let Some(next) = next else {
                return Err(TextParseError::overflow(self.cursor));
            };
            value = next;
            self._cursor_bump(1);
        }}
        Ok(Some(value))
    }
    /// Consumes an ASCII signed 64-bit integer in `radix`, or returns an error.
    ///
    /// Returns [`InvalidDigit`][TextParseErrorKind::InvalidDigit] if no
    /// signed integer in `radix` starts at the current cursor.
    ///
    /// # Panics
    /// Panics if `radix` is outside `2..=36`.
    pub const fn expect_ascii_i64_radix(&mut self, radix: u32) -> Result<i64, TextParseError> {
        match unwrap![ok self.take_ascii_i64_radix(radix)] {
            Some(value) => Ok(value),
            None => Err(TextParseError::invalid_digit(self.cursor)),
        }
    }

    /* pointer-sized unsigned */

    /// Consumes an ASCII unsigned decimal pointer-sized integer prefix.
    ///
    /// Returns:
    /// - `Ok(Some(value))` if one or more digits were consumed.
    /// - `Ok(None)` if the next byte is not an ASCII decimal digit.
    /// - `Err(...)` on numeric overflow.
    ///
    /// On overflow, the scanner stops before the offending digit.
    pub const fn take_ascii_usize(&mut self) -> Result<Option<usize>, TextParseError> {
        let (mut value, mut saw_digit) = (0_usize, false);
        whilst! { let Some(byte) = self.peek_byte(); {
            let digit = match byte {
                b'0'..=b'9' => (byte - b'0') as usize,
                _ => break,
            };
            let Some(next) = value.checked_mul(10) else {
                return Err(TextParseError::overflow(self.cursor));
            };
            let Some(next) = next.checked_add(digit) else {
                return Err(TextParseError::overflow(self.cursor));
            };
            value = next;
            self._cursor_bump(1);
            saw_digit = true;
        }}
        if saw_digit { Ok(Some(value)) } else { Ok(None) }
    }

    /// Consumes an ASCII unsigned decimal pointer-sized integer.
    ///
    /// Returns [`InvalidDigit`][TextParseErrorKind::InvalidDigit] if no
    /// decimal integer starts at the current cursor.
    pub const fn expect_ascii_usize(&mut self) -> Result<usize, TextParseError> {
        match unwrap![ok self.take_ascii_usize()] {
            Some(value) => Ok(value),
            None => Err(TextParseError::invalid_digit(self.cursor)),
        }
    }
}

/// ASCII decimal lexing.
impl<'a> TextScanner<'a> {
    /// Consumes and returns the range of an ASCII decimal literal.
    ///
    /// The syntax is:
    /// - an optional sign, `+` or `-`;
    /// - one or more digits;
    /// - optionally a `.` followed by one or more digits;
    /// - optionally an `e` or `E`, an optional sign, and one or more digits.
    ///
    /// A fraction or exponent that isn't complete is left unread:
    /// from `1.` or `1e+` only `1` is consumed.
    ///
    /// The value isn't converted, so it can have any number of digits.
    /// The range is valid input for the `FromStr` implementations of `f32` and `f64`.
    ///
    /// Returns `None`, without advancing, if no literal starts at the current cursor.
    #[must_use]
    pub const fn take_ascii_decimal(&mut self) -> Option<TextRange> {
        let start = self.mark();
        let sign = matches!(self.peek_byte(), Some(b'+' | b'-')) as TextUnit;
        let mut len = sign + self._ascii_digits_at(sign);
        is! { len == sign, return None }
        if let Some(b'.') = self.peek_byte_at(len) {
            let digits = self._ascii_digits_at(len + 1);
            is! { digits > 0, len += 1 + digits }
        }
        if let Some(b'e' | b'E') = self.peek_byte_at(len) {
            let sign = matches!(self.peek_byte_at(len + 1), Some(b'+' | b'-')) as TextUnit;
            let digits = self._ascii_digits_at(len + 1 + sign);
            is! { digits > 0, len += 1 + sign + digits }
        }
        self._cursor_bump(len);
        Some(self.range_from(start))
    }

    // Returns the number of consecutive decimal digits starting at `offset`.
    const fn _ascii_digits_at(&self, offset: TextUnit) -> TextUnit {
        let mut len = 0;
        whilst! { let Some(b'0'..=b'9') = self.peek_byte_at(offset + len); { len += 1; }}
        len
    }
}

/* private helpers */

const fn assert_ascii_radix(radix: u32) {
    assert!(radix >= 2 && radix <= 36, "ASCII integer radix must be in 2..=36");
}
const fn is_ascii_digit_in_radix(byte: Option<u8>, radix: u32) -> bool {
    match byte {
        Some(byte) => match Ascii::digit_value(byte) {
            Some(digit) => (digit as u32) < radix,
            None => false,
        },
        None => false,
    }
}

#[cfg(test)]
mod _test {
    use crate::{TextParseErrorKind, TextScanner, assert_matches};

    #[test]
    fn ascii_u64_edge_cases() {
        let mut s = TextScanner::new("abc");
        assert_eq!(s.take_ascii_u64(), Ok(None));
        assert!(s.expect_ascii_u64().is_err());
        assert_eq!(s.pos().as_usize(), 0);
        let mut s = TextScanner::new("18446744073709551615!");
        assert_eq!(s.take_ascii_u64(), Ok(Some(u64::MAX)));
        assert_eq!(s.peek_byte(), Some(b'!'));
        let mut s = TextScanner::new("18446744073709551616!");
        assert!(s.take_ascii_u64().is_err());
        assert_eq!(s.pos().as_usize(), 19); // stops before the offending digit
        assert_eq!(s.peek_byte(), Some(b'6'));
    }
    #[test]
    fn ascii_i64_edge_cases() {
        let mut s = TextScanner::new("abc");
        assert_eq!(s.take_ascii_i64(), Ok(None));
        assert_eq!(s.pos().as_usize(), 0);
        let err = s.expect_ascii_i64().unwrap_err();
        assert_matches!(err.kind, TextParseErrorKind::InvalidDigit);
        assert_eq!(err.at.index.as_usize(), 0);
        assert_eq!(s.pos().as_usize(), 0);
        let mut s = TextScanner::new("9223372036854775807!");
        assert_eq!(s.take_ascii_i64(), Ok(Some(i64::MAX)));
        assert_eq!(s.peek_byte(), Some(b'!'));
        let mut s = TextScanner::new("-9223372036854775808!");
        assert_eq!(s.take_ascii_i64(), Ok(Some(i64::MIN)));
        assert_eq!(s.peek_byte(), Some(b'!'));
        let mut s = TextScanner::new("+42!");
        assert_eq!(s.take_ascii_i64(), Ok(Some(42)));
        assert_eq!(s.peek_byte(), Some(b'!'));
        let mut s = TextScanner::new("-0!");
        assert_eq!(s.take_ascii_i64(), Ok(Some(0)));
        assert_eq!(s.peek_byte(), Some(b'!'));
    }
    #[test]
    fn ascii_i64_bare_sign_does_not_advance() {
        for text in ["+", "-", "+x", "-x"] {
            let mut s = TextScanner::new(text);
            assert_eq!(s.take_ascii_i64(), Ok(None), "{text:?}");
            assert_eq!(s.pos().as_usize(), 0, "{text:?}");
            let err = s.expect_ascii_i64().unwrap_err();
            assert_matches!(err.kind, TextParseErrorKind::InvalidDigit);
            assert_eq!(err.at.index.as_usize(), 0);
            assert_eq!(s.pos().as_usize(), 0);
        }
    }
    #[test]
    fn ascii_i64_overflow_stops_before_offending_digit() {
        let mut positive = TextScanner::new("9223372036854775808!");
        let err = positive.take_ascii_i64().unwrap_err();
        assert_matches!(err.kind, TextParseErrorKind::Overflow);
        assert_eq!(err.at.index.as_usize(), 18);
        assert_eq!(positive.pos().as_usize(), 18);
        assert_eq!(positive.peek_byte(), Some(b'8'));
        let mut negative = TextScanner::new("-9223372036854775809!");
        let err = negative.take_ascii_i64().unwrap_err();
        assert_matches!(err.kind, TextParseErrorKind::Overflow);
        assert_eq!(err.at.index.as_usize(), 19);
        assert_eq!(negative.pos().as_usize(), 19);
        assert_eq!(negative.peek_byte(), Some(b'9'));
    }
    #[test]
    fn ascii_u64_radix() {
        let mut hex = TextScanner::new("fFa0!");
        assert_eq!(hex.take_ascii_u64_radix(16), Ok(Some(0xFFA0)));
        assert_eq!(hex.peek_byte(), Some(b'!'));
        let mut binary = TextScanner::new("1011012");
        assert_eq!(binary.take_ascii_u64_radix(2), Ok(Some(0b101101)));
        assert_eq!(binary.peek_byte(), Some(b'2'));
        let mut octal = TextScanner::new("8");
        assert_eq!(octal.take_ascii_u64_radix(8), Ok(None));
        assert_eq!(octal.pos().as_usize(), 0);
    }
    #[test]
    fn ascii_u64_radix_overflow() {
        let mut max = TextScanner::new("FFFFFFFFFFFFFFFF!");
        assert_eq!(max.take_ascii_u64_radix(16), Ok(Some(u64::MAX)));
        assert_eq!(max.peek_byte(), Some(b'!'));
        let mut overflow = TextScanner::new("10000000000000000!");
        let err = overflow.take_ascii_u64_radix(16).unwrap_err();
        assert_matches!(err.kind, TextParseErrorKind::Overflow);
        assert_eq!(err.at.index.as_usize(), 16);
        assert_eq!(overflow.pos().as_usize(), 16);
        assert_eq!(overflow.peek_byte(), Some(b'0'));
    }
    #[test]
    fn ascii_i64_radix() {
        let mut max = TextScanner::new("7FFFFFFFFFFFFFFF!");
        assert_eq!(max.take_ascii_i64_radix(16), Ok(Some(i64::MAX)));
        assert_eq!(max.peek_byte(), Some(b'!'));
        let mut min = TextScanner::new("-8000000000000000!");
        assert_eq!(min.take_ascii_i64_radix(16), Ok(Some(i64::MIN)));
        assert_eq!(min.peek_byte(), Some(b'!'));
        let mut signed = TextScanner::new("+7f!");
        assert_eq!(signed.take_ascii_i64_radix(16), Ok(Some(127)));
        assert_eq!(signed.peek_byte(), Some(b'!'));
    }
    #[test]
    fn ascii_usize_edge_cases() {
        let mut none = TextScanner::new("x");
        assert_eq!(none.take_ascii_usize(), Ok(None));
        assert_eq!(none.pos().as_usize(), 0);
        #[cfg(target_pointer_width = "16")]
        let (max, overflow, overflow_at) = ("65535!", "65536!", 4);
        #[cfg(target_pointer_width = "32")]
        let (max, overflow, overflow_at) = ("4294967295!", "4294967296!", 9);
        #[cfg(target_pointer_width = "64")]
        let (max, overflow, overflow_at) = ("18446744073709551615!", "18446744073709551616!", 19);
        let mut s = TextScanner::new(max);
        assert_eq!(s.take_ascii_usize(), Ok(Some(usize::MAX)));
        assert_eq!(s.peek_byte(), Some(b'!'));
        let mut s = TextScanner::new(overflow);
        let err = s.take_ascii_usize().unwrap_err();
        assert_matches!(err.kind, TextParseErrorKind::Overflow);
        assert_eq!(err.at.index.as_usize(), overflow_at);
        assert_eq!(s.pos().as_usize(), overflow_at);
    }
    #[test]
    #[should_panic(expected = "ASCII integer radix must be in 2..=36")]
    fn ascii_integer_rejects_invalid_radix() {
        let mut s = TextScanner::new("10");
        let _ = s.take_ascii_u64_radix(1);
    }
    #[test]
    fn ascii_decimal() {
        for (input, literal) in [
            ("0", "0"),
            ("+42,", "+42"),
            ("-0.50 ", "-0.50"),
            ("007.5", "007.5"),
            ("6.02e23", "6.02e23"),
            ("-1.5E+3]", "-1.5E+3"),
            ("2e-9", "2e-9"),
            ("1.", "1"),
            ("1..5", "1"),
            ("1.e5", "1"),
            ("1e", "1"),
            ("1e+", "1"),
            ("1.2.3", "1.2"),
            ("1_000", "1"),
        ] {
            let mut s = TextScanner::new(input);
            let range = s.take_ascii_decimal().unwrap();
            assert_eq!(s.slice_str(range), Some(literal), "{input:?}");
            assert_eq!(s.pos().as_usize(), literal.len(), "{input:?}");
            assert!(literal.parse::<f64>().is_ok(), "{input:?}");
        }
    }
    #[test]
    fn ascii_decimal_mismatch_does_not_advance() {
        for input in ["", "+", "-", "-x", "+-1", ".5", "-.5", "e5", "inf", "nan", " 1"] {
            let mut s = TextScanner::new(input);
            assert_eq!(s.take_ascii_decimal(), None, "{input:?}");
            assert_eq!(s.pos().as_usize(), 0, "{input:?}");
        }
    }
    #[test]
    fn ascii_decimal_from_the_cursor() {
        const RANGE: Option<crate::TextRange> = {
            let mut s = TextScanner::new("x=-12.5e3;");
            let _ = s.advance(2);
            s.take_ascii_decimal()
        };
        assert_eq!(RANGE, Some(crate::TextRange::from_prim(2, 9)));
    }
}
