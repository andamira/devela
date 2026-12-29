//
//! SI unit prefixes.
//

use super::_helper::__phys_unit_impl_try_from;
#[allow(unused_imports)]
use crate::{FloatConst, FloatExt, is, whilst};
#[allow(unused_imports)]
#[cfg(feature = "alloc")]
use crate::{Vec, vec_ as vec};

#[doc = crate::_tags!(num)]
/// SI (metric) unit prefixes.
#[doc = crate::_doc_meta!{
    location("phys/unit", enum PrefixSi),
    test_size_of(PrefixSi = 1|8; niche Option),
}]
/// - <https://en.wikipedia.org/wiki/Metric_prefix>
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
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

    /// Returns the factor as an `i64`, negated for fractions (`-1_000` for `Milli`).
    ///
    /// Returns `None` beyond `Exa` and `Atto`.
    #[must_use]
    pub const fn factor_i64_checked(&self) -> Option<i64> {
        match self.factor_i64() {
            0 => None,
            factor => Some(factor),
        }
    }

    /// Returns the multiplication factor for the SI prefix as an `i64`.
    ///
    /// Negative values represent reciprocal factors, indicating
    /// that the unit corresponds to a fractional multiplier
    /// (e.g., -1000 represents a factor of 1/1000).
    ///
    /// This method only supports the range from `Exa` to `Atto`,
    /// returning 0 for `>= Zetta` and for `<= Zepto`.
    pub const fn factor_i64(&self) -> i64 {
        match self {
            PrefixSi::Exa => 1_000_000_000_000_000_000,
            PrefixSi::Peta => 1_000_000_000_000_000,
            PrefixSi::Tera => 1_000_000_000_000,
            PrefixSi::Giga => 1_000_000_000,
            PrefixSi::Mega => 1_000_000,
            PrefixSi::Kilo => 1_000,
            PrefixSi::Hecto => 100,
            PrefixSi::Deca => 10,
            PrefixSi::One => 1,
            PrefixSi::Deci => -10,
            PrefixSi::Centi => -100,
            PrefixSi::Milli => -1_000,
            PrefixSi::Micro => -1_000_000,
            PrefixSi::Nano => -1_000_000_000,
            PrefixSi::Pico => -1_000_000_000_000,
            PrefixSi::Femto => -1_000_000_000_000_000,
            PrefixSi::Atto => -1_000_000_000_000_000_000,
            _ => 0,
        }
    }

    /// Returns the multiplication factor for the SI prefix as an `i128`.
    pub const fn factor_i128(&self) -> i128 {
        match self {
            PrefixSi::Quetta => 1_000_000_000_000_000_000_000_000_000_000,
            PrefixSi::Ronna => 1_000_000_000_000_000_000_000_000_000,
            PrefixSi::Yotta => 1_000_000_000_000_000_000_000_000,
            PrefixSi::Zetta => 1_000_000_000_000_000_000_000,
            PrefixSi::Zepto => -1_000_000_000_000_000_000_000,
            PrefixSi::Yocto => -1_000_000_000_000_000_000_000_000,
            PrefixSi::Ronto => -1_000_000_000_000_000_000_000_000_000,
            PrefixSi::Quecto => -1_000_000_000_000_000_000_000_000_000_000,
            _ => self.factor_i64() as i128,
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

    /// Reduces the given value to the most appropriate SI prefix as an `f64`,
    /// returning a tuple of the reduced size and the prefix.
    pub fn reduce(value: f64) -> (f64, Self) {
        match value.abs() {
            abs if abs >= PrefixSi::Quetta.factor() => {
                (value / PrefixSi::Quetta.factor(), PrefixSi::Quetta)
            }
            abs if abs >= PrefixSi::Ronna.factor() => {
                (value / PrefixSi::Ronna.factor(), PrefixSi::Ronna)
            }
            abs if abs >= PrefixSi::Yotta.factor() => {
                (value / PrefixSi::Yotta.factor(), PrefixSi::Yotta)
            }
            abs if abs >= PrefixSi::Zetta.factor() => {
                (value / PrefixSi::Zetta.factor(), PrefixSi::Zetta)
            }
            abs if abs >= PrefixSi::Exa.factor() => (value / PrefixSi::Exa.factor(), PrefixSi::Exa),
            abs if abs >= PrefixSi::Peta.factor() => {
                (value / PrefixSi::Peta.factor(), PrefixSi::Peta)
            }
            abs if abs >= PrefixSi::Tera.factor() => {
                (value / PrefixSi::Tera.factor(), PrefixSi::Tera)
            }
            abs if abs >= PrefixSi::Giga.factor() => {
                (value / PrefixSi::Giga.factor(), PrefixSi::Giga)
            }
            abs if abs >= PrefixSi::Mega.factor() => {
                (value / PrefixSi::Mega.factor(), PrefixSi::Mega)
            }
            abs if abs >= PrefixSi::Kilo.factor() => {
                (value / PrefixSi::Kilo.factor(), PrefixSi::Kilo)
            }
            abs if abs >= PrefixSi::Hecto.factor() => {
                (value / PrefixSi::Hecto.factor(), PrefixSi::Hecto)
            }
            abs if abs >= PrefixSi::Deca.factor() => {
                (value / PrefixSi::Deca.factor(), PrefixSi::Deca)
            }
            //
            abs if abs >= PrefixSi::Deci.factor() => {
                (value / PrefixSi::Deci.factor(), PrefixSi::Deci)
            }
            abs if abs >= PrefixSi::Centi.factor() => {
                (value / PrefixSi::Centi.factor(), PrefixSi::Centi)
            }
            abs if abs >= PrefixSi::Milli.factor() => {
                (value / PrefixSi::Milli.factor(), PrefixSi::Milli)
            }
            abs if abs >= PrefixSi::Micro.factor() => {
                (value / PrefixSi::Micro.factor(), PrefixSi::Micro)
            }
            abs if abs >= PrefixSi::Nano.factor() => {
                (value / PrefixSi::Nano.factor(), PrefixSi::Nano)
            }
            abs if abs >= PrefixSi::Pico.factor() => {
                (value / PrefixSi::Pico.factor(), PrefixSi::Pico)
            }
            abs if abs >= PrefixSi::Femto.factor() => {
                (value / PrefixSi::Femto.factor(), PrefixSi::Femto)
            }
            abs if abs >= PrefixSi::Atto.factor() => {
                (value / PrefixSi::Atto.factor(), PrefixSi::Atto)
            }
            abs if abs >= PrefixSi::Zepto.factor() => {
                (value / PrefixSi::Zepto.factor(), PrefixSi::Zepto)
            }
            abs if abs >= PrefixSi::Yocto.factor() => {
                (value / PrefixSi::Yocto.factor(), PrefixSi::Yocto)
            }
            abs if abs >= PrefixSi::Ronto.factor() => {
                (value / PrefixSi::Ronto.factor(), PrefixSi::Ronto)
            }
            abs if abs >= PrefixSi::Quecto.factor() => {
                (value / PrefixSi::Quecto.factor(), PrefixSi::Quecto)
            }
            _ => (value, PrefixSi::One),
        }
    }

    /// Reduces `value`, in base units, to the largest prefix that fits in it,
    /// returning the whole part, the prefix and the remainder.
    ///
    /// Negative values give the same prefix, with a negative whole part and remainder.
    #[must_use]
    pub const fn reduce_i64(value: i64) -> (i64, Self, i64) {
        let abs = value.unsigned_abs();
        const PREFIXES: [PrefixSi; 8] = [
            PrefixSi::Exa,
            PrefixSi::Peta,
            PrefixSi::Tera,
            PrefixSi::Giga,
            PrefixSi::Mega,
            PrefixSi::Kilo,
            PrefixSi::Hecto,
            PrefixSi::Deca,
        ];
        whilst! { i in 0..PREFIXES.len(); {
            let factor = PREFIXES[i].factor_i64();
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
        const PREFIXES: [PrefixSi; 12] = [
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
        ];
        whilst! { i in 0..PREFIXES.len(); {
            let factor = PREFIXES[i].factor_i128();
            if abs >= factor as u128 {
                return (value / factor, PREFIXES[i], value % factor);
            }
        }}
        (value, PrefixSi::One, 0)
    }

    /// Reduces the given value to a chain of appropriate SI prefixes as an `f64`,
    /// stopping when the remainder is less than the given threshold.
    #[must_use]
    #[cfg(feature = "alloc")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "alloc")))]
    pub fn reduce_chain(value: f64, threshold: f64) -> Vec<(f64, Self)> {
        is! { value == 0.0, return vec![(0.0, PrefixSi::One)] }

        let mut result = Vec::new();
        let mut remainder = value;

        // Ensure the threshold is positive and above a small epsilon value
        // in order to prevent infinite loops
        let effective_threshold = is! { threshold <= 0.0, FloatConst::MEDIUM_MARGIN, threshold };

        while remainder.abs() > effective_threshold {
            let (size, unit) = Self::reduce(remainder);
            let integer_part = size.trunc();
            let fractional_part = size - integer_part;
            result.push((integer_part, unit));
            remainder = fractional_part * unit.factor();
            is! { remainder.abs() < effective_threshold, break }
        }
        if remainder.abs() >= effective_threshold {
            result.push((remainder, PrefixSi::One));
        }
        result
    }

    /// Reduces the given value to a chain of appropriate SI prefixes as an `i64`,
    /// stopping when the remainder is less than the given threshold.
    #[must_use]
    #[cfg(feature = "alloc")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "alloc")))]
    pub fn reduce_chain_i64(value: i64, threshold: i64) -> Vec<(i64, Self)> {
        let mut result = Vec::new();
        let mut remainder = value;

        while remainder.abs() > threshold.abs() {
            let (size, unit, new_remainder) = Self::reduce_i64(remainder);
            result.push((size, unit));
            remainder = new_remainder;
            is! { remainder.abs() < threshold.abs(), break }
        }
        if remainder.abs() >= threshold.abs() {
            result.push((remainder, PrefixSi::One));
        }
        result
    }

    /// Reduces the given value to a chain of appropriate SI prefixes as an `i128`,
    /// stopping when the remainder is less than the given threshold.
    #[must_use]
    #[cfg(feature = "alloc")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "alloc")))]
    pub fn reduce_chain_i128(value: i128, threshold: i128) -> Vec<(i128, Self)> {
        let mut result = Vec::new();
        let mut remainder = value;

        while remainder.abs() > threshold.abs() {
            let (size, unit, new_remainder) = Self::reduce_i128(remainder);
            result.push((size, unit));
            remainder = new_remainder;
            is! { remainder.abs() < threshold.abs(), break }
        }
        if remainder.abs() >= threshold.abs() {
            result.push((remainder, PrefixSi::One));
        }
        result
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
impl From<PrefixSi> for i64 {
    fn from(from: PrefixSi) -> i64 {
        from.factor_i64()
    }
}
impl From<PrefixSi> for i128 {
    fn from(from: PrefixSi) -> i128 {
        from.factor_i128()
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
    #[cfg(feature = "alloc")]
    use crate::vec_ as vec;
    use crate::{code::sf, num::FloatConst};

    /* reduce */

    #[test]
    fn unit_si_reduce_i64() {
        let value = 4 * i64::from(Tera);
        let (reduced_value, unit, remainder) = PrefixSi::reduce_i64(value);
        assert_eq!(reduced_value, 4);
        assert_eq!(unit, Tera);
        assert_eq!(remainder, 0);

        let value = 15 * i64::from(Kilo) + 500; // 15.5 k
        let (reduced_value, unit, remainder) = PrefixSi::reduce_i64(value);
        assert_eq!(reduced_value, 15);
        assert_eq!(unit, Kilo);
        assert_eq!(remainder, 500);

        let value = 1; // Base unit
        let (reduced_value, unit, remainder) = PrefixSi::reduce_i64(value);
        assert_eq!(reduced_value, 1);
        assert_eq!(unit, PrefixSi::One);
        assert_eq!(remainder, 0);

        let value = 999;
        let (reduced_value, unit, remainder) = PrefixSi::reduce_i64(value);
        assert_eq!(reduced_value, 9);
        assert_eq!(unit, Hecto);
        assert_eq!(remainder, 99);
    }

    #[test]
    fn unit_si_reduce_i128() {
        let value = 3000 * i128::from(Ronna) + 5 * i128::from(Mega);
        let (reduced_value, unit, remainder) = PrefixSi::reduce_i128(value);
        assert_eq!(reduced_value, 3);
        assert_eq!(unit, Quetta);
        assert_eq!(remainder, 5 * i128::from(Mega));

        let value = 900_033; // Between Kilo and Mega
        let (reduced_value, unit, remainder) = PrefixSi::reduce_i128(value);
        assert_eq!(reduced_value, 900);
        assert_eq!(unit, Kilo);
        assert_eq!(remainder, 33);
    }

    /* reduce_chain */

    #[test]
    #[cfg(feature = "alloc")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "alloc")))]
    fn unit_si_reduce_chain() {
        let margin = f64::MEDIUM_MARGIN;

        assert_eq![
            // single unit: 1G
            PrefixSi::reduce_chain(Giga.factor(), margin),
            vec![(1.0, Giga)]
        ];
        assert_eq![
            // multiple units: 1.5G
            PrefixSi::reduce_chain(1.5 * Giga.factor(), margin),
            vec![(1.0, Giga), (500.0, Mega)]
        ];
        assert_eq![
            // 1G + 1K
            PrefixSi::reduce_chain(Giga.factor() + Kilo.factor(), margin),
            // vec![(1.0, Giga), (1.0, Kilo)] NOTE: rounding error:
            sf! { vec![
                (1.0, Giga), (9.0, Hecto), (9.0, Deca), (99.0, Deci),
                (9.0, Centi), (9.0, Milli), (999.0, Micro), (917.0, Nano)
            ]}
        ];
        assert_eq![
            // Small value (only 512K)
            PrefixSi::reduce_chain(Mega.factor() / 2.0, margin),
            vec![(500.0, Kilo)]
        ];
        assert_eq![
            // Very large value (1Y + 1Z + 1G)
            PrefixSi::reduce_chain(Yotta.factor() + Zetta.factor() + Giga.factor(), margin),
            // vec![(1.0, Yotta), (1.0, Zetta), (1.0, Giga)] // NOTE: rounding error:
            sf! { vec![
                (1.0, Yotta), (1.0, Zetta), (1.0, Giga), (88.0, Kilo), (9.0, Hecto),
                (5.0, Deci), (8.0, Centi), (2.0, Milli), (341.0, Micro), (11.0, Nano)
            ]}
        ];
        assert_eq![
            // Zero value
            PrefixSi::reduce_chain(0.0, margin),
            vec![(0.0, PrefixSi::One)]
        ];
        assert_eq![
            // Fractional value (0.5G)
            PrefixSi::reduce_chain(Giga.factor() / 2., margin),
            vec![(500., Mega)]
        ];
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
    fn fractions_and_range() {
        use PrefixSi::{Kilo, Micro, Milli, One, Quecto, Quetta, Yotta, Zetta};
        assert_eq!(PrefixSi::convert_i64(5000, Milli, One), (5, 0));
        assert_eq!(PrefixSi::convert_i64(5_000_000, Milli, Kilo), (5, 0));
        assert_eq!(PrefixSi::convert_i64(5, Milli, Micro), (5000, 0));
        assert_eq!(PrefixSi::convert_i128(7, Quecto, Quetta), (0, 7));
        assert_eq!((Yotta.factor_i64(), Yotta.factor_i64_checked()), (0, Option::None));
        // beyond i64, below Zetta
        let value = 500 * Zetta.factor_i128() / 1000;
        assert_eq!(PrefixSi::reduce_i128(value), (500, PrefixSi::Exa, 0));
    }
}
