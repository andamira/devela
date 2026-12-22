//
//! Defines [`FmtNumConf`], [`FmtNumSign`], [`FmtNumRound`].
//
// TOC
// struct FmtNumConf
// enum FmtNumSign
// enum FmtNumRound

use crate::{Cmp, ConstInit, FmtNumShape, Sign, is};

// #[cfg(all(target_pointer_width = "16", target_arch = "z80"))]
// crate::test_size_of!(const FmtNumConf = 7|56; niche Option);

#[doc = crate::_tags!(fmt num)]
/// Configuration for numeric formatting.
#[doc = crate::_doc_meta!{
    location("text/fmt", struct FmtNumConf),
    #[cfg(all(target_pointer_width = "16", target_arch = "z80"))]
    test_size_of(FmtNumConf = 7|56; niche Option),
    #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
    test_size_of(FmtNumConf = 8|64; niche Option),
}]
/// This configuration applies uniformly to integers and floating-point numbers.
/// Fields that do not apply to a given number type are ignored.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FmtNumConf {
    /// Whether to emit a sign and which one (+ / - / none).
    pub sign: FmtNumSign,

    /// Whether the sign prefix participates in zero-padding.
    pub pad_sign: bool,

    /// How to leave out the fractional digits past `fract`.
    ///
    /// Only used for floats. Custom carriers follow their own rule.
    pub round: FmtNumRound,

    /// Minimum number of digits in the integral part (zero-padded).
    pub int: u16,

    /// Number of fractional digits to emit.
    ///
    /// For integers, this is ignored.
    /// For floats, this specifies fixed-point precision.
    pub fract: u16,
}

impl ConstInit for FmtNumConf {
    const INIT: Self = FmtNumConf {
        sign: FmtNumSign::INIT,
        pad_sign: false,
        round: FmtNumRound::INIT,
        int: 0,
        fract: 0,
    };
}

#[rustfmt::skip]
impl FmtNumConf {
    const _SIZE: () = const {
        #[cfg(all(target_pointer_width = "16", target_arch = "z80"))]
        assert![size_of::<Self>() == 7];
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        assert![size_of::<Self>() == 8];
    };

    /* constructors */

    /// Creates a default formatting configuration.
    ///
    /// This sets:
    /// - the default sign policy,
    /// - no minimum integral digit count,
    /// - and zero fractional digits.
    pub const fn new() -> Self { Self::INIT }

    /// Creates a formatting configuration for integers.
    ///
    /// This sets:
    /// - the default sign policy,
    /// - a minimum integral digit count,
    /// - and zero fractional digits.
    pub const fn new_int(int: u16) -> Self { Self::INIT.with_int(int) }

    /// Creates a formatting configuration for fixed-point floating-point numbers.
    ///
    /// This sets:
    /// - the default sign policy,
    /// - a minimum integral digit count,
    /// - and a fixed number of fractional digits.
    pub const fn new_float(int: u16, fract: u16) -> Self { Self::new_int(int).with_fract(fract) }

    //

    /// Sets the sign formatting policy.
    pub const fn set_sign(&mut self, sign: FmtNumSign) { self.sign = sign }
    /// Returns a copy with the given sign formatting policy.
    pub const fn with_sign(mut self, sign: FmtNumSign) -> Self { self.sign = sign; self }

    /// Sets the sign padding influence policy.
    pub const fn set_pad_sign(&mut self, pad_sign: bool) { self.pad_sign = pad_sign }
    /// Returns a copy with the given sign padding influence policy.
    pub const fn with_pad_sign(mut self, pad_sign: bool) -> Self { self.pad_sign = pad_sign; self }

    /// Sets how to leave out the remaining fractional digits.
    pub const fn set_round(&mut self, round: FmtNumRound) { self.round = round }
    /// Returns a copy with the given way to leave out the remaining fractional digits.
    pub const fn with_round(mut self, round: FmtNumRound) -> Self { self.round = round; self }

    /// Sets the minimum number of integral digits (zero-padded).
    pub const fn set_int(&mut self, int: u16) { self.int = int }
    /// Returns a copy with the given minimum integral digit count.
    pub const fn with_int(mut self, int: u16) -> Self { self.int = int; self }

    /// Sets the number of fractional digits to emit.
    ///
    /// For integers, this value is ignored.
    pub const fn set_fract(&mut self, fract: u16) { self.fract = fract }
    /// Returns a copy with the given fractional digit count.
    ///
    /// For integers, this value is ignored.
    pub const fn with_fract(mut self, fract: u16) -> Self { self.fract = fract; self }

    /* queries */

    /// Returns the shape of a number with the given sign and number of integral digits.
    pub const fn shape(self, is_negative: bool, int_digits: u16) -> FmtNumShape {
        let prefix = self.sign.emit_sign(is_negative) as u16;
        let sign_pad = is![self.pad_sign, prefix, 0];
        let left = Cmp(int_digits).max(self.int.saturating_sub(sign_pad));
        FmtNumShape::new(prefix, left, self.fract)
    }
}

#[doc = crate::_tags!(fmt num)]
/// Controls how the sign of a number is formatted.
#[doc = crate::_doc_meta!{
    location("text/fmt", struct FmtNumSign),
    test_size_of(FmtNumSign = 1|8; niche Option),
}]
///
/// This enum specifies whether a sign glyph (`'-'` or `'+'`) is emitted,
/// independently of the numeric magnitude.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FmtNumSign {
    #[doc = crate::_tags!(init)]
    /// Only print '-' for negative numbers.
    /// (`-42 → -42`, `42 → 42`)
    #[default]
    NegativeOnly,

    /// Always print a sign: '-' or '+'.
    /// (`-42 → -42`, `42 → +42`)
    Always,

    /// Never print a sign (absolute value).
    /// (`-42 → 42`, `42 → 42`)
    Never,

    /// Only print '+' for positive numbers.
    /// (`-42 → 42`, `42 → +42`)
    PositiveOnly,
}

impl ConstInit for FmtNumSign {
    const INIT: Self = FmtNumSign::NegativeOnly;
}

impl FmtNumSign {
    /// Returns a formatting sign policy derived from a numeric sign.
    ///
    /// This maps:
    /// - `Negative` → `NegativeOnly`
    /// - `Zero | Positive` → `PositiveOnly`
    pub const fn from_quant(sign: Sign) -> Self {
        match sign {
            Sign::Negative => Self::NegativeOnly,
            Sign::Zero | Sign::Positive => Self::PositiveOnly,
        }
    }

    /// Returns `true` if a sign should be emitted, depending on whether it `is_negative`.
    pub const fn emit_sign(&self, is_negative: bool) -> bool {
        match self {
            Self::NegativeOnly => is_negative,
            Self::Always => true,
            Self::Never => false,
            Self::PositiveOnly => !is_negative,
        }
    }
}

#[doc = crate::_tags!(fmt num)]
/// Controls how the remaining fractional digits of a number are left out.
#[doc = crate::_doc_meta!{
    location("text/fmt", enum FmtNumRound),
    test_size_of(FmtNumRound = 1|8; niche Option),
}]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FmtNumRound {
    #[doc = crate::_tags!(init)]
    /// Round to the nearest, with ties to even.
    /// (`0.125 → 0.12`, `0.375 → 0.38`, `0.996 → 1.00`)
    #[default]
    Nearest,

    /// Leave them out, rounding towards zero. It takes less work.
    /// (`0.125 → 0.12`, `0.375 → 0.37`, `0.996 → 0.99`)
    Truncate,
}

impl ConstInit for FmtNumRound {
    const INIT: Self = FmtNumRound::Nearest;
}
