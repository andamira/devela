//
//! Binary unit prefixes.
//

use super::_helper::__phys_unit_impl_try_from;
#[allow(unused_imports)]
use crate::{FloatConst, FloatExt, is, whilst};
#[cfg(feature = "alloc")]
#[allow(unused_imports)]
use crate::{Vec, vec_ as vec};

#[doc = crate::_tags!(num)]
/// Binary unit prefixes.
#[doc = crate::_doc_meta!{
    location("phys/unit", enum PrefixBi),
    test_size_of(PrefixBi = 1|8; niche Option),
}]
/// - <https://en.wikipedia.org/wiki/Binary_prefix>
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PrefixBi {
    /// 2^80.
    Yobi = 80,
    /// 2^70.
    Zebi = 70,
    /// 2^60.
    Exbi = 60,
    /// 2^50.
    Pebi = 50,
    /// 2^40.
    Tebi = 40,
    /// 2^30.
    Gibi = 30,
    /// 2^20.
    Mebi = 20,
    /// 2^10.
    Kibi = 10,
    #[doc = crate::_tags!(init)]
    /// 2^0 (no prefix).
    #[default]
    One = 0,
}

/// # Aliases.
#[allow(non_upper_case_globals)]
impl PrefixBi {
    /// Alias of `Yobi`.
    pub const Yi: Self = Self::Yobi;
    /// Alias of `Yobi`.
    pub const Y: Self = Self::Yobi;
    /// Alias of `Zebi`.
    pub const Zi: Self = Self::Zebi;
    /// Alias of `Zebi`.
    pub const Z: Self = Self::Zebi;
    /// Alias of `Exbi`.
    pub const Ei: Self = Self::Exbi;
    /// Alias of `Exbi`.
    pub const E: Self = Self::Exbi;
    /// Alias of `Pebi`.
    pub const Pi: Self = Self::Pebi;
    /// Alias of `Pebi`.
    pub const P: Self = Self::Pebi;
    /// Alias of `Tebi`.
    pub const Ti: Self = Self::Tebi;
    /// Alias of `Tebi`.
    pub const T: Self = Self::Tebi;
    /// Alias of `Gibi`.
    pub const Gi: Self = Self::Gibi;
    /// Alias of `Gibi`.
    pub const G: Self = Self::Gibi;
    /// Alias of `Mebi`.
    pub const Mi: Self = Self::Mebi;
    /// Alias of `Mebi`.
    pub const M: Self = Self::Mebi;
    /// Alias of `Kibi`.
    pub const Ki: Self = Self::Kibi;
    /// Alias of `Kibi`.
    pub const k: Self = Self::Kibi;
    /// Alias of `Kibi`.
    pub const K: Self = Self::Kibi;
}

impl PrefixBi {
    /// Returns the symbol of the prefix.
    ///
    /// # Examples
    /// ```
    /// use devela::PrefixBi;
    ///
    /// assert_eq![PrefixBi::Gibi.symbol(), "Gi"];
    /// ```
    #[must_use]
    pub const fn symbol(&self) -> &'static str {
        match self {
            PrefixBi::Yobi => "Yi",
            PrefixBi::Zebi => "Zi",
            PrefixBi::Exbi => "Ei",
            PrefixBi::Pebi => "Pi",
            PrefixBi::Tebi => "Ti",
            PrefixBi::Gibi => "Gi",
            PrefixBi::Mebi => "Mi",
            PrefixBi::Kibi => "Ki",
            PrefixBi::One => "",
        }
    }
    /// Returns the ASCII symbol of the prefix.
    #[must_use]
    pub const fn symbol_ascii(&self) -> &'static str {
        self.symbol()
    }

    /// Returns the name of the prefix.
    #[must_use]
    pub const fn name(&self) -> &str {
        match self {
            PrefixBi::Yobi => "yobi",
            PrefixBi::Zebi => "zebi",
            PrefixBi::Exbi => "exbi",
            PrefixBi::Pebi => "pebi",
            PrefixBi::Tebi => "tebi",
            PrefixBi::Gibi => "gibi",
            PrefixBi::Mebi => "mebi",
            PrefixBi::Kibi => "kibi",
            PrefixBi::One => "",
        }
    }

    /// The base value for binary unit prefixes.
    pub const BASE: i32 = 2;

    /// Returns the exponent corresponding to the binary unit prefix.
    ///
    /// For example, `Mebi` corresponds to an exponent of 20, meaning
    /// `Self::BASE^self.exp() = 1_048_576`.
    #[must_use]
    pub const fn exp(&self) -> i32 {
        match self {
            PrefixBi::Yobi => 80,
            PrefixBi::Zebi => 70,
            PrefixBi::Exbi => 60,
            PrefixBi::Pebi => 50,
            PrefixBi::Tebi => 40,
            PrefixBi::Gibi => 30,
            PrefixBi::Mebi => 20,
            PrefixBi::Kibi => 10,
            PrefixBi::One => 0,
        }
    }

    /// Returns the multiplication factor for the binary prefix as an `f64`.
    #[must_use]
    pub const fn factor(&self) -> f64 {
        match self {
            PrefixBi::Yobi => 1_208_925_819_614_629_174_706_176.,
            PrefixBi::Zebi => 1_180_591_620_717_411_303_424.,
            PrefixBi::Exbi => 1_152_921_504_606_846_976.,
            PrefixBi::Pebi => 1_125_899_906_842_624.,
            PrefixBi::Tebi => 1_099_511_627_776.,
            PrefixBi::Gibi => 1_073_741_824.,
            PrefixBi::Mebi => 1_048_576.,
            PrefixBi::Kibi => 1_024.,
            PrefixBi::One => 1.,
        }
    }

    /// Returns the multiplication factor for the binary prefix as an `i64`.
    ///
    /// Only supports the range up to `Exbi`, returning `None` for `Zebi` and `Yobi`.
    #[must_use]
    pub const fn factor_i64_checked(&self) -> Option<i64> {
        match self {
            PrefixBi::Exbi => Some(1_152_921_504_606_846_976),
            PrefixBi::Pebi => Some(1_125_899_906_842_624),
            PrefixBi::Tebi => Some(1_099_511_627_776),
            PrefixBi::Gibi => Some(1_073_741_824),
            PrefixBi::Mebi => Some(1_048_576),
            PrefixBi::Kibi => Some(1_024),
            PrefixBi::One => Some(1),
            _ => None,
        }
    }

    /// Returns the multiplication factor for the binary prefix as an `i64`.
    ///
    /// Only supports the range up to `Exbi`, returning 0 for `Zebi` and `Yobi`.
    #[must_use]
    pub const fn factor_i64(&self) -> i64 {
        match self {
            PrefixBi::Exbi => 1_152_921_504_606_846_976,
            PrefixBi::Pebi => 1_125_899_906_842_624,
            PrefixBi::Tebi => 1_099_511_627_776,
            PrefixBi::Gibi => 1_073_741_824,
            PrefixBi::Mebi => 1_048_576,
            PrefixBi::Kibi => 1_024,
            PrefixBi::One => 1,
            _ => 0,
        }
    }

    /// Returns the multiplication factor for the binary prefix as an `i128`.
    pub const fn factor_i128(&self) -> i128 {
        match self {
            PrefixBi::Yobi => 1_208_925_819_614_629_174_706_176,
            PrefixBi::Zebi => 1_180_591_620_717_411_303_424,
            _ => self.factor_i64() as i128,
        }
    }

    /// Converts a value from one binary prefix to another,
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
            (value.saturating_mul(1 << exp), 0)
        } else {
            let div = 1_i128 << -exp;
            (value / div, value % div)
        }
    }

    /// Reduces the given `value` to the most appropriate binary prefix as an `f64`,
    /// returning a tuple of the reduced size and the prefix.
    ///
    /// The input `value` is in base units, meaning it has no prefix applied.
    ///
    /// This method simplifies large numerical values by scaling them down
    /// to the largest appropriate binary prefix (e.g., Kibi, Mebi, Gibi, etc.).
    #[must_use]
    pub fn reduce(value: f64) -> (f64, Self) {
        match value.abs() {
            abs if abs >= PrefixBi::Yobi.factor() => {
                (value / PrefixBi::Yobi.factor(), PrefixBi::Yobi)
            }
            abs if abs >= PrefixBi::Zebi.factor() => {
                (value / PrefixBi::Zebi.factor(), PrefixBi::Zebi)
            }
            abs if abs >= PrefixBi::Exbi.factor() => {
                (value / PrefixBi::Exbi.factor(), PrefixBi::Exbi)
            }
            abs if abs >= PrefixBi::Pebi.factor() => {
                (value / PrefixBi::Pebi.factor(), PrefixBi::Pebi)
            }
            abs if abs >= PrefixBi::Tebi.factor() => {
                (value / PrefixBi::Tebi.factor(), PrefixBi::Tebi)
            }
            abs if abs >= PrefixBi::Gibi.factor() => {
                (value / PrefixBi::Gibi.factor(), PrefixBi::Gibi)
            }
            abs if abs >= PrefixBi::Mebi.factor() => {
                (value / PrefixBi::Mebi.factor(), PrefixBi::Mebi)
            }
            abs if abs >= PrefixBi::Kibi.factor() => {
                (value / PrefixBi::Kibi.factor(), PrefixBi::Kibi)
            }
            _ => (value, PrefixBi::One),
        }
    }

    /// Reduces `value`, in base units, to the largest prefix that fits in it,
    /// returning the whole part, the prefix and the remainder.
    ///
    /// Negative values give the same prefix, with a negative whole part and remainder.
    #[must_use]
    pub const fn reduce_i64(value: i64) -> (i64, Self, i64) {
        let abs = value.unsigned_abs();
        const PREFIXES: [PrefixBi; 6] = [
            PrefixBi::Exbi,
            PrefixBi::Pebi,
            PrefixBi::Tebi,
            PrefixBi::Gibi,
            PrefixBi::Mebi,
            PrefixBi::Kibi,
        ];
        whilst! { i in 0..PREFIXES.len(); {
            let factor = PREFIXES[i].factor_i64();
            if abs >= factor as u64 {
                return (value / factor, PREFIXES[i], value % factor);
            }
        }}
        (value, PrefixBi::One, 0)
    }

    /// Reduces `value`, in base units, to the largest prefix that fits in it,
    /// returning the whole part, the prefix and the remainder.
    ///
    /// Negative values give the same prefix, with a negative whole part and remainder.
    #[must_use]
    pub const fn reduce_i128(value: i128) -> (i128, Self, i128) {
        let abs = value.unsigned_abs();
        const PREFIXES: [PrefixBi; 8] = [
            PrefixBi::Yobi,
            PrefixBi::Zebi,
            PrefixBi::Exbi,
            PrefixBi::Pebi,
            PrefixBi::Tebi,
            PrefixBi::Gibi,
            PrefixBi::Mebi,
            PrefixBi::Kibi,
        ];
        whilst! { i in 0..PREFIXES.len(); {
            let factor = PREFIXES[i].factor_i128();
            if abs >= factor as u128 {
                return (value / factor, PREFIXES[i], value % factor);
            }
        }}
        (value, PrefixBi::One, 0)
    }

    /// Reduces the given value to a chain of appropriate binary prefixes as an `f64`,
    /// stopping when the remainder is less than the given threshold.
    #[must_use]
    #[cfg(feature = "alloc")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "alloc")))]
    pub fn reduce_chain(value: f64, threshold: f64) -> Vec<(f64, Self)> {
        is! { value == 0.0, return vec![(0.0, PrefixBi::One)] }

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
            result.push((remainder, PrefixBi::One));
        }
        result
    }

    /// Reduces the given value to a chain of appropriate binary prefixes as an `i64`,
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

            if remainder.abs() < threshold.abs() {
                break;
            }
        }
        if remainder.abs() >= threshold.abs() {
            result.push((remainder, PrefixBi::One));
        }
        result
    }

    /// Reduces the given value to a chain of appropriate binary prefixes as an `i128`,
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
        if remainder.abs() > threshold.abs() {
            result.push((remainder, PrefixBi::One));
        }
        result
    }
}

impl PrefixBi {
    /// Returns an iterator in ascending order of magnitude.
    pub fn asc_iter() -> impl Iterator<Item = Self> {
        const UNITS: [PrefixBi; 9] = [
            PrefixBi::One,
            PrefixBi::Kibi,
            PrefixBi::Mebi,
            PrefixBi::Gibi,
            PrefixBi::Tebi,
            PrefixBi::Pebi,
            PrefixBi::Exbi,
            PrefixBi::Zebi,
            PrefixBi::Yobi,
        ];
        UNITS.iter().copied()
    }

    /// Returns an iterator in descending order of magnitude.
    pub fn desc_iter() -> impl Iterator<Item = Self> {
        const UNITS: [PrefixBi; 9] = [
            PrefixBi::Yobi,
            PrefixBi::Zebi,
            PrefixBi::Exbi,
            PrefixBi::Pebi,
            PrefixBi::Tebi,
            PrefixBi::Gibi,
            PrefixBi::Mebi,
            PrefixBi::Kibi,
            PrefixBi::One,
        ];
        UNITS.iter().copied()
    }
}

impl From<PrefixBi> for f32 {
    fn from(from: PrefixBi) -> f32 {
        from.factor() as f32
    }
}
impl From<PrefixBi> for f64 {
    fn from(from: PrefixBi) -> f64 {
        from.factor()
    }
}
impl From<PrefixBi> for i64 {
    fn from(from: PrefixBi) -> i64 {
        from.factor_i64()
    }
}
impl From<PrefixBi> for i128 {
    fn from(from: PrefixBi) -> i128 {
        from.factor_i128()
    }
}
__phys_unit_impl_try_from![PrefixBi, i64 => i32, i16, u64, u32, u16];
__phys_unit_impl_try_from![PrefixBi, i128 => u128];

#[cfg(test)]
mod _test {
    use super::PrefixBi::{self, Exbi, Gibi, Kibi, Mebi, Yobi, Zebi};
    #[allow(unused_imports)]
    use crate::FloatConst;
    #[cfg(feature = "alloc")]
    use crate::vec_ as vec;

    /* reduce */

    #[test]
    fn unit_bi_reduce_i64() {
        let value = i64::from(Exbi);
        let (reduced_value, unit, remainder) = PrefixBi::reduce_i64(value);
        assert_eq!(reduced_value, 1);
        assert_eq!(unit, Exbi);
        assert_eq!(remainder, 0);

        let value = 2_000_000_000; // Between Gibi and Tebi
        let (reduced_value, unit, remainder) = PrefixBi::reduce_i64(value);
        assert_eq!(reduced_value, 1);
        assert_eq!(unit, Gibi);
        assert_eq!(remainder, 926_258_176); // 2_000_000_000 - 1_073_741_824

        let value = 2 * i64::from(Kibi) + 512;
        let (reduced_value, unit, remainder) = PrefixBi::reduce_i64(value);
        assert_eq!(reduced_value, 2);
        assert_eq!(unit, Kibi);
        assert_eq!(remainder, 512);
    }

    #[test]
    fn unit_bi_reduce_i128() {
        let value = Yobi.factor_i128();
        let (reduced_value, unit, remainder) = PrefixBi::reduce_i128(value);
        assert_eq!(reduced_value, 1);
        assert_eq!(unit, Yobi);
        assert_eq!(remainder, 0);

        let value = i128::from(Zebi) + i128::from(Mebi);
        let (reduced_value, unit, remainder) = PrefixBi::reduce_i128(value);
        assert_eq!(reduced_value, 1);
        assert_eq!(unit, Zebi);
        assert_eq!(remainder, Mebi.factor_i128());
    }

    /* reduce_chain */

    #[test]
    #[cfg(feature = "alloc")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "alloc")))]
    fn unit_bi_reduce_chain() {
        let margin = f64::MEDIUM_MARGIN;

        assert_eq![
            // single unit: 1Gi
            PrefixBi::reduce_chain(Gibi.factor(), margin),
            vec![(1.0, Gibi)]
        ];
        assert_eq![
            // multiple unit: 1.5Gi
            PrefixBi::reduce_chain(1.5 * Gibi.factor(), margin),
            vec![(1.0, Gibi), (512.0, Mebi)]
        ];
        assert_eq![
            // 1Gi + 1Ki
            PrefixBi::reduce_chain(Gibi.factor() + Kibi.factor(), margin),
            vec![(1., Gibi), (1., Kibi)]
        ];
        assert_eq![
            // Small value (only 512Ki)
            PrefixBi::reduce_chain(Mebi.factor() / 2., margin),
            vec![(512., Kibi)]
        ];
        assert_eq![
            // Very large value (3Yi + 2Zi + 1Gi)
            PrefixBi::reduce_chain(3. * Yobi.factor() + 2. * Zebi.factor() + Gibi.factor(), margin),
            vec![(3.0, Yobi), (2.0, Zebi), (1.0, Gibi)]
        ];
        assert_eq![
            // Zero value
            PrefixBi::reduce_chain(0.0, margin),
            vec![(0.0, PrefixBi::One)]
        ];
        assert_eq![
            // Fractional value (0.5 Gi)
            PrefixBi::reduce_chain(Gibi.factor() / 2., margin),
            vec![(512., Mebi)]
        ];
    }

    #[test]
    fn integer_conversions() {
        use PrefixBi::{Kibi, Mebi, One};
        assert_eq!(PrefixBi::convert_i64(5, Mebi, Kibi), (5 * 1024, 0));
        assert_eq!(PrefixBi::convert_i64(5 * 1024 + 7, Kibi, Mebi), (5, 7));
        assert_eq!(PrefixBi::convert_i64(i64::MAX, Mebi, One).0, i64::MAX);
        assert_eq!(PrefixBi::convert_i128(-3, Kibi, One), (-3 * 1024, 0));
    }
    #[test]
    fn reduce_keeps_the_sign() {
        assert_eq!(PrefixBi::reduce(-5.0 * PrefixBi::Kibi.factor()), (-5.0, PrefixBi::Kibi));
        assert_eq!(PrefixBi::reduce_i64(-5 * 1024 - 1), (-5, PrefixBi::Kibi, -1));
        assert_eq!(PrefixBi::reduce_i64(i64::MIN).1, PrefixBi::Exbi);
        assert_eq!(PrefixBi::reduce_i64(0), (0, PrefixBi::One, 0));
    }
}
