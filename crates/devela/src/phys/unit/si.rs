//
//! SI unit prefixes.
//

use super::_helper::__phys_unit_impl_try_from;
use crate::whilst;

#[doc = crate::_tags!(num)]
/// SI (metric) unit prefixes.
#[doc = crate::_doc_meta!{
    location("phys/unit", enum PrefixSi),
    test_size_of2(PrefixSi = 1 align 1; niche Option),
}]
/// - <https://en.wikipedia.org/wiki/Metric_prefix>
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PrefixSi {
    /// 10^30
    Quetta,
    /// 10^27
    Ronna,
    /// 10^24
    Yotta,
    /// 10^21
    Zetta,
    /// 10^18
    Exa,
    /// 10^15
    Peta,
    /// 10^12
    Tera,
    /// 10^9
    Giga,
    /// 10^6
    Mega,
    /// 10^3
    Kilo,
    /// 10^2
    Hecto,
    /// 10^1
    Deca,

    #[doc = crate::_tags!(init)]
    /// 10^0 (no prefix)
    #[default]
    One,

    /// 10^-1
    Deci,
    /// 10^-2
    Centi,
    /// 10^-3
    Milli,
    /// 10^-6
    Micro,
    /// 10^-9
    Nano,
    /// 10^-12
    Pico,
    /// 10^-15
    Femto,
    /// 10^-18
    Atto,
    /// 10^-21
    Zepto,
    /// 10^-24
    Yocto,
    /// 10^-27
    Ronto,
    /// 10^-30
    Quecto,
}

/// # Aliases.
#[allow(non_upper_case_globals)]
impl PrefixSi {
    /// Alias of `Quetta`.
    pub const Q: Self = Self::Quetta;
    /// Alias of `Ronna`.
    pub const R: Self = Self::Ronna;
    /// Alias of `Yotta`.
    pub const Y: Self = Self::Yotta;
    /// Alias of `Zetta`.
    pub const Z: Self = Self::Zetta;
    /// Alias of `Exa`.
    pub const E: Self = Self::Exa;
    /// Alias of `Peta`.
    pub const P: Self = Self::Peta;
    /// Alias of `Tera`.
    pub const T: Self = Self::Tera;
    /// Alias of `Giga`.
    pub const G: Self = Self::Giga;
    /// Alias of `Mega`.
    pub const M: Self = Self::Mega;
    /// Alias of `Kilo`.
    pub const k: Self = Self::Kilo;
    /// Alias of `Kilo` (alternative).
    pub const K: Self = Self::Kilo;
    /// Alias of `Hecto`.
    pub const h: Self = Self::Hecto;
    /// Alias of `Hecto` (alternative).
    pub const H: Self = Self::Hecto;
    /// Alias of `Deca`.
    pub const da: Self = Self::Deca;
    /// Alias of `Deca` (alternative).
    pub const D: Self = Self::Deca;
    //
    /// Alias of `Deci`.
    pub const d: Self = Self::Deci;
    /// Alias of `Centi`.
    pub const c: Self = Self::Centi;
    /// Alias of `Milli`.
    pub const m: Self = Self::Milli;
    /// Alias of `Micro` (alternative to µ).
    pub const u: Self = Self::Micro;
    /// Alias of `Nano`.
    pub const n: Self = Self::Nano;
    /// Alias of `Pico`.
    pub const p: Self = Self::Pico;
    /// Alias of `Femto`.
    pub const f: Self = Self::Femto;
    /// Alias of `Atto`.
    pub const a: Self = Self::Atto;
    /// Alias of `Zepto`.
    pub const z: Self = Self::Zepto;
    /// Alias of `Yocto`.
    pub const y: Self = Self::Yocto;
    /// Alias of `Ronto`.
    pub const r: Self = Self::Ronto;
    /// Alias of `Quecto`.
    pub const q: Self = Self::Quecto;
}

impl PrefixSi {
    /// Returns the symbol of the prefix.
    ///
    /// # Examples
    /// ```
    /// use devela::PrefixSi;
    ///
    /// assert_eq![PrefixSi::Giga.symbol(), "G"];
    /// assert_eq![PrefixSi::Micro.symbol(), "µ"];
    /// ```
    #[must_use]
    pub const fn symbol(&self) -> &'static str {
        match self {
            PrefixSi::Quetta => "Q",
            PrefixSi::Ronna => "R",
            PrefixSi::Yotta => "Y",
            PrefixSi::Zetta => "Z",
            PrefixSi::Exa => "E",
            PrefixSi::Peta => "P",
            PrefixSi::Tera => "T",
            PrefixSi::Giga => "G",
            PrefixSi::Mega => "M",
            PrefixSi::Kilo => "k",
            PrefixSi::Hecto => "h",
            PrefixSi::Deca => "da",
            PrefixSi::One => "",
            PrefixSi::Deci => "d",
            PrefixSi::Centi => "c",
            PrefixSi::Milli => "m",
            PrefixSi::Micro => "µ",
            PrefixSi::Nano => "n",
            PrefixSi::Pico => "p",
            PrefixSi::Femto => "f",
            PrefixSi::Atto => "a",
            PrefixSi::Zepto => "z",
            PrefixSi::Yocto => "y",
            PrefixSi::Ronto => "r",
            PrefixSi::Quecto => "q",
        }
    }
    /// Returns the ASCII symbol of the prefix.
    #[must_use]
    pub const fn symbol_ascii(&self) -> &'static str {
        match self {
            PrefixSi::Micro => "u",
            _ => self.symbol(),
        }
    }

    /// Returns the name of the prefix.
    #[must_use]
    pub const fn name(&self) -> &str {
        match self {
            PrefixSi::Quetta => "quetta",
            PrefixSi::Ronna => "ronna",
            PrefixSi::Yotta => "yotta",
            PrefixSi::Zetta => "zetta",
            PrefixSi::Exa => "exa",
            PrefixSi::Peta => "peta",
            PrefixSi::Tera => "tera",
            PrefixSi::Giga => "giga",
            PrefixSi::Mega => "mega",
            PrefixSi::Kilo => "kilo",
            PrefixSi::Hecto => "hecto",
            PrefixSi::Deca => "deca",
            PrefixSi::One => "",
            PrefixSi::Deci => "deci",
            PrefixSi::Centi => "centi",
            PrefixSi::Milli => "milli",
            PrefixSi::Micro => "micro",
            PrefixSi::Nano => "nano",
            PrefixSi::Pico => "pico",
            PrefixSi::Femto => "femto",
            PrefixSi::Atto => "atto",
            PrefixSi::Zepto => "zepto",
            PrefixSi::Yocto => "yocto",
            PrefixSi::Ronto => "ronto",
            PrefixSi::Quecto => "quecto",
        }
    }

    /// The base value for SI unit prefixes.
    pub const BASE: i32 = 10;

    /// Returns the exponent associated with the SI unit prefix.
    pub const fn exp(&self) -> i32 {
        match self {
            PrefixSi::Quetta => 30,
            PrefixSi::Ronna => 27,
            PrefixSi::Yotta => 24,
            PrefixSi::Zetta => 21,
            PrefixSi::Exa => 18,
            PrefixSi::Peta => 15,
            PrefixSi::Tera => 12,
            PrefixSi::Giga => 9,
            PrefixSi::Mega => 6,
            PrefixSi::Kilo => 3,
            PrefixSi::Hecto => 2,
            PrefixSi::Deca => 1,
            PrefixSi::One => 0,
            PrefixSi::Deci => -1,
            PrefixSi::Centi => -2,
            PrefixSi::Milli => -3,
            PrefixSi::Micro => -6,
            PrefixSi::Nano => -9,
            PrefixSi::Pico => -12,
            PrefixSi::Femto => -15,
            PrefixSi::Atto => -18,
            PrefixSi::Zepto => -21,
            PrefixSi::Yocto => -24,
            PrefixSi::Ronto => -27,
            PrefixSi::Quecto => -30,
        }
    }

    /// Returns the multiplication factor for the SI prefix as an `f64`.
    pub const fn factor(&self) -> f64 {
        match self {
            PrefixSi::Quetta => 1e30,
            PrefixSi::Ronna => 1e27,
            PrefixSi::Yotta => 1e24,
            PrefixSi::Zetta => 1e21,
            PrefixSi::Exa => 1e18,
            PrefixSi::Peta => 1e15,
            PrefixSi::Tera => 1e12,
            PrefixSi::Giga => 1e9,
            PrefixSi::Kilo => 1e3,
            PrefixSi::Mega => 1e6,
            PrefixSi::Hecto => 1e2,
            PrefixSi::Deca => 1e1,
            PrefixSi::One => 1e0,
            PrefixSi::Deci => 1e-1,
            PrefixSi::Centi => 1e-2,
            PrefixSi::Milli => 1e-3,
            PrefixSi::Micro => 1e-6,
            PrefixSi::Nano => 1e-9,
            PrefixSi::Pico => 1e-12,
            PrefixSi::Femto => 1e-15,
            PrefixSi::Atto => 1e-18,
            PrefixSi::Zepto => 1e-21,
            PrefixSi::Yocto => 1e-24,
            PrefixSi::Ronto => 1e-27,
            PrefixSi::Quecto => 1e-30,
        }
    }

    /// Returns the factor as an `i64`, or `None` for fractions and beyond `Exa`.
    #[must_use]
    pub const fn factor_i64(&self) -> Option<i64> {
        match self.exp() {
            exp @ 0..=18 => Some(10_i64.pow(exp as u32)),
            _ => None,
        }
    }

    /// Returns the factor as an `i128`, or `None` for fractions.
    #[must_use]
    pub const fn factor_i128(&self) -> Option<i128> {
        match self.exp() {
            exp @ 0.. => Some(10_i128.pow(exp as u32)),
            _ => None,
        }
    }

    /// Converts a value from one SI prefix to another,
    /// returning the converted value.
    #[must_use]
    pub fn convert(value: f64, from: Self, to: Self) -> f64 {
        if from == to {
            return value;
        }
        let (from_factor, to_factor) = (from.factor(), to.factor());
        value * (from_factor / to_factor)
    }

    /// Converts an integer value from one prefix to another,
    /// returning the converted value and the remainder, in units of `from`.
    ///
    /// Results out of range saturate.
    #[must_use]
    pub const fn convert_i64(value: i64, from: Self, to: Self) -> (i64, i64) {
        let (converted, remainder) = Self::convert_i128(value as i128, from, to);
        // the remainder is never larger than the value
        let converted = if converted > i64::MAX as i128 {
            i64::MAX
        } else if converted < i64::MIN as i128 {
            i64::MIN
        } else {
            converted as i64
        };
        (converted, remainder as i64)
    }

    /// Converts an integer value from one prefix to another,
    /// returning the converted value and the remainder, in units of `from`.
    ///
    /// Results out of range saturate.
    #[must_use]
    pub const fn convert_i128(value: i128, from: Self, to: Self) -> (i128, i128) {
        let exp = from.exp() - to.exp();
        if exp >= 0 {
            (value.saturating_mul(10_i128.saturating_pow(exp as u32)), 0)
        } else {
            match 10_i128.checked_pow(-exp as u32) {
                Some(div) => (value / div, value % div),
                None => (0, value),
            }
        }
    }

    /// Reduces `value`, in base units, to the largest prefix that fits in it,
    /// returning the reduced value and the prefix.
    ///
    /// It only uses the prefixes of the powers of 1000, so it never returns
    /// `Hecto`, `Deca`, `Deci` or `Centi`.
    /// Zero, NaN and values under `Quecto` keep [`One`][Self::One].
    #[must_use]
    pub fn reduce(value: f64) -> (f64, Self) {
        const PREFIXES: [PrefixSi; 21] = [
            PrefixSi::Quetta,
            PrefixSi::Ronna,
            PrefixSi::Yotta,
            PrefixSi::Zetta,
            PrefixSi::Exa,
            PrefixSi::Peta,
            PrefixSi::Tera,
            PrefixSi::Giga,
            PrefixSi::Mega,
            PrefixSi::Kilo,
            PrefixSi::One,
            PrefixSi::Milli,
            PrefixSi::Micro,
            PrefixSi::Nano,
            PrefixSi::Pico,
            PrefixSi::Femto,
            PrefixSi::Atto,
            PrefixSi::Zepto,
            PrefixSi::Yocto,
            PrefixSi::Ronto,
            PrefixSi::Quecto,
        ];
        let abs = value.abs();
        whilst! { i in 0..PREFIXES.len(); {
            let factor = PREFIXES[i].factor();
            if abs >= factor {
                return (value / factor, PREFIXES[i]);
            }
        }}
        (value, PrefixSi::One)
    }

    /// Reduces `value`, in base units, to the largest prefix that fits in it,
    /// returning the whole part, the prefix and the remainder.
    ///
    /// Negative values give the same prefix, with a negative whole part and remainder.
    #[must_use]
    pub const fn reduce_i64(value: i64) -> (i64, Self, i64) {
        let abs = value.unsigned_abs();
        const PREFIXES: [PrefixSi; 6] = [
            PrefixSi::Exa,
            PrefixSi::Peta,
            PrefixSi::Tera,
            PrefixSi::Giga,
            PrefixSi::Mega,
            PrefixSi::Kilo,
        ];
        whilst! { i in 0..PREFIXES.len(); {
            let factor = 10_i64.pow(PREFIXES[i].exp() as u32);
            if abs >= factor as u64 {
                return (value / factor, PREFIXES[i], value % factor);
            }
        }}
        (value, PrefixSi::One, 0)
    }

    /// Reduces `value`, in base units, to the largest prefix that fits in it,
    /// returning the whole part, the prefix and the remainder.
    ///
    /// Negative values give the same prefix, with a negative whole part and remainder.
    #[must_use]
    pub const fn reduce_i128(value: i128) -> (i128, Self, i128) {
        let abs = value.unsigned_abs();
        const PREFIXES: [PrefixSi; 10] = [
            PrefixSi::Quetta,
            PrefixSi::Ronna,
            PrefixSi::Yotta,
            PrefixSi::Zetta,
            PrefixSi::Exa,
            PrefixSi::Peta,
            PrefixSi::Tera,
            PrefixSi::Giga,
            PrefixSi::Mega,
            PrefixSi::Kilo,
        ];
        whilst! { i in 0..PREFIXES.len(); {
            let factor = 10_i128.pow(PREFIXES[i].exp() as u32);
            if abs >= factor as u128 {
                return (value / factor, PREFIXES[i], value % factor);
            }
        }}
        (value, PrefixSi::One, 0)
    }
}

impl PrefixSi {
    /// Returns an iterator in ascending order of magnitude.
    pub fn asc_iter() -> impl Iterator<Item = Self> {
        const UNITS: [PrefixSi; 25] = [
            PrefixSi::Quecto,
            PrefixSi::Ronto,
            PrefixSi::Yocto,
            PrefixSi::Zepto,
            PrefixSi::Atto,
            PrefixSi::Femto,
            PrefixSi::Pico,
            PrefixSi::Nano,
            PrefixSi::Micro,
            PrefixSi::Milli,
            PrefixSi::Centi,
            PrefixSi::Deci,
            PrefixSi::One,
            PrefixSi::Deca,
            PrefixSi::Hecto,
            PrefixSi::Kilo,
            PrefixSi::Mega,
            PrefixSi::Giga,
            PrefixSi::Tera,
            PrefixSi::Peta,
            PrefixSi::Exa,
            PrefixSi::Zetta,
            PrefixSi::Yotta,
            PrefixSi::Ronna,
            PrefixSi::Quetta,
        ];
        UNITS.iter().copied()
    }

    /// Returns an iterator in descending order of magnitude.
    pub fn desc_iter() -> impl Iterator<Item = Self> {
        const UNITS: [PrefixSi; 25] = [
            PrefixSi::Quetta,
            PrefixSi::Ronna,
            PrefixSi::Yotta,
            PrefixSi::Zetta,
            PrefixSi::Exa,
            PrefixSi::Peta,
            PrefixSi::Tera,
            PrefixSi::Giga,
            PrefixSi::Mega,
            PrefixSi::Kilo,
            PrefixSi::Hecto,
            PrefixSi::Deca,
            PrefixSi::One,
            PrefixSi::Deci,
            PrefixSi::Centi,
            PrefixSi::Milli,
            PrefixSi::Micro,
            PrefixSi::Nano,
            PrefixSi::Pico,
            PrefixSi::Femto,
            PrefixSi::Atto,
            PrefixSi::Zepto,
            PrefixSi::Yocto,
            PrefixSi::Ronto,
            PrefixSi::Quecto,
        ];
        UNITS.iter().copied()
    }
}

impl From<PrefixSi> for f32 {
    fn from(from: PrefixSi) -> f32 {
        from.factor() as f32
    }
}
impl From<PrefixSi> for f64 {
    fn from(from: PrefixSi) -> f64 {
        from.factor()
    }
}
impl TryFrom<PrefixSi> for i64 {
    type Error = crate::Overflow;
    /// Fails if the factor isn't an integer that fits.
    fn try_from(from: PrefixSi) -> Result<i64, Self::Error> {
        from.factor_i64().ok_or(crate::Overflow(None))
    }
}
impl TryFrom<PrefixSi> for i128 {
    type Error = crate::Overflow;
    /// Fails if the factor isn't an integer that fits.
    fn try_from(from: PrefixSi) -> Result<i128, Self::Error> {
        from.factor_i128().ok_or(crate::Overflow(None))
    }
}
__phys_unit_impl_try_from![PrefixSi, i64 => i32, i16, u64, u32, u16];
__phys_unit_impl_try_from![PrefixSi, i128 => u128];

#[cfg(test)]
mod _test {
    #![allow(unused_imports)]
    use super::PrefixSi::{
        self, Centi, Deca, Deci, Giga, Hecto, Kilo, Mega, Micro, Milli, Nano, Quetta, Ronna, Tera,
        Yotta, Zetta,
    };

    /* reduce */

    #[test]
    fn unit_si_reduce_i64() {
        let value = 4 * i64::try_from(Tera).unwrap();
        let (reduced_value, unit, remainder) = PrefixSi::reduce_i64(value);
        assert_eq!(reduced_value, 4);
        assert_eq!(unit, Tera);
        assert_eq!(remainder, 0);

        let value = 15 * i64::try_from(Kilo).unwrap() + 500; // 15.5 k
        let (reduced_value, unit, remainder) = PrefixSi::reduce_i64(value);
        assert_eq!(reduced_value, 15);
        assert_eq!(unit, Kilo);
        assert_eq!(remainder, 500);

        let value = 1; // Base unit
        let (reduced_value, unit, remainder) = PrefixSi::reduce_i64(value);
        assert_eq!(reduced_value, 1);
        assert_eq!(unit, PrefixSi::One);
        assert_eq!(remainder, 0);

        let value = 999; // no prefix between powers of 1000
        assert_eq!(PrefixSi::reduce_i64(value), (999, PrefixSi::One, 0));
    }

    #[test]
    fn unit_si_reduce_i128() {
        let value = 3000 * i128::try_from(Ronna).unwrap() + 5 * i128::try_from(Mega).unwrap();
        let (reduced_value, unit, remainder) = PrefixSi::reduce_i128(value);
        assert_eq!(reduced_value, 3);
        assert_eq!(unit, Quetta);
        assert_eq!(remainder, 5 * i128::try_from(Mega).unwrap());

        let value = 900_033; // Between Kilo and Mega
        let (reduced_value, unit, remainder) = PrefixSi::reduce_i128(value);
        assert_eq!(reduced_value, 900);
        assert_eq!(unit, Kilo);
        assert_eq!(remainder, 33);
    }

    #[test]
    fn integer_conversions() {
        use PrefixSi::{Kilo, Mega, One};
        assert_eq!(PrefixSi::convert_i64(5, Mega, Kilo), (5 * 1000, 0));
        assert_eq!(PrefixSi::convert_i64(5 * 1000 + 7, Kilo, Mega), (5, 7));
        assert_eq!(PrefixSi::convert_i64(i64::MAX, Mega, One).0, i64::MAX);
        assert_eq!(PrefixSi::convert_i128(-3, Kilo, One), (-3 * 1000, 0));
    }
    #[test]
    fn reduce_keeps_the_sign() {
        assert_eq!(PrefixSi::reduce(-5.0 * PrefixSi::Kilo.factor()), (-5.0, PrefixSi::Kilo));
        assert_eq!(PrefixSi::reduce_i64(-5 * 1000 - 1), (-5, PrefixSi::Kilo, -1));
        assert_eq!(PrefixSi::reduce_i64(i64::MIN).1, PrefixSi::Exa);
        assert_eq!(PrefixSi::reduce_i64(0), (0, PrefixSi::One, 0));
    }
    #[test]
    fn reduce_skips_the_small_prefixes() {
        use PrefixSi::{Kilo, Milli, One};
        assert_eq!(PrefixSi::reduce(500.0), (500.0, One));
        assert_eq!(PrefixSi::reduce(0.5), (500.0, Milli));
        assert_eq!(PrefixSi::reduce(1500.0), (1.5, Kilo));
        assert_eq!(PrefixSi::reduce(0.0), (0.0, One));
    }
    #[test]
    fn fractions_and_range() {
        use PrefixSi::{Kilo, Micro, Milli, One, Quecto, Quetta, Yotta, Zetta};
        assert_eq!(PrefixSi::convert_i64(5000, Milli, One), (5, 0));
        assert_eq!(PrefixSi::convert_i64(5_000_000, Milli, Kilo), (5, 0));
        assert_eq!(PrefixSi::convert_i64(5, Milli, Micro), (5000, 0));
        assert_eq!(PrefixSi::convert_i128(7, Quecto, Quetta), (0, 7));
        assert_eq!((Yotta.factor_i64(), Milli.factor_i64()), (Option::None, Option::None));
        assert_eq!((Kilo.factor_i64(), Milli.factor_i128()), (Some(1000), Option::None));
        assert!(i64::try_from(Milli).is_err() && u16::try_from(Kilo) == Ok(1000));
        // beyond i64, below Zetta
        let value = 500 * i128::try_from(Zetta).unwrap() / 1000;
        assert_eq!(PrefixSi::reduce_i128(value), (500, PrefixSi::Exa, 0));
    }
}
