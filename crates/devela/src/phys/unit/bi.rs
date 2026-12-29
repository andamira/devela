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
    location("phys/unit", enum UnitBi),
    test_size_of(UnitBi = 1|8; niche Option),
}]
/// - <https://en.wikipedia.org/wiki/Binary_prefix>
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum UnitBi {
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
    None = 0,
}

/// # Aliases.
#[allow(non_upper_case_globals)]
impl UnitBi {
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

impl UnitBi {
    /// Returns the symbol of the prefix.
    ///
    /// # Examples
    /// ```
    /// use devela::UnitBi;
    ///
    /// assert_eq![UnitBi::Gibi.symbol(), "Gi"];
    /// ```
    #[must_use]
    pub const fn symbol(&self) -> &str {
        match self {
            UnitBi::Yobi => "Yi",
            UnitBi::Zebi => "Zi",
            UnitBi::Exbi => "Ei",
            UnitBi::Pebi => "Pi",
            UnitBi::Tebi => "Ti",
            UnitBi::Gibi => "Gi",
            UnitBi::Mebi => "Mi",
            UnitBi::Kibi => "Ki",
            UnitBi::None => "",
        }
    }
    /// Returns the ASCII symbol of the prefix.
    #[must_use]
    pub const fn symbol_ascii(&self) -> &str {
        self.symbol()
    }

    /// Returns the name of the prefix.
    #[must_use]
    pub const fn name(&self) -> &str {
        match self {
            UnitBi::Yobi => "yobi",
            UnitBi::Zebi => "zebi",
            UnitBi::Exbi => "exbi",
            UnitBi::Pebi => "pebi",
            UnitBi::Tebi => "tebi",
            UnitBi::Gibi => "gibi",
            UnitBi::Mebi => "mebi",
            UnitBi::Kibi => "kibi",
            UnitBi::None => "",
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
            UnitBi::Yobi => 80,
            UnitBi::Zebi => 70,
            UnitBi::Exbi => 60,
            UnitBi::Pebi => 50,
            UnitBi::Tebi => 40,
            UnitBi::Gibi => 30,
            UnitBi::Mebi => 20,
            UnitBi::Kibi => 10,
            UnitBi::None => 0,
        }
    }

    /// Returns the multiplication factor for the binary prefix as an `f64`.
    #[must_use]
    pub const fn factor(&self) -> f64 {
        match self {
            UnitBi::Yobi => 1_208_925_819_614_629_174_706_176.,
            UnitBi::Zebi => 1_180_591_620_717_411_303_424.,
            UnitBi::Exbi => 1_152_921_504_606_846_976.,
            UnitBi::Pebi => 1_125_899_906_842_624.,
            UnitBi::Tebi => 1_099_511_627_776.,
            UnitBi::Gibi => 1_073_741_824.,
            UnitBi::Mebi => 1_048_576.,
            UnitBi::Kibi => 1_024.,
            UnitBi::None => 1.,
        }
    }

    /// Returns the multiplication factor for the binary prefix as an `i64`.
    ///
    /// Only supports the range up to `Exbi`, returning `None` for `Zebi` and `Yobi`.
    #[must_use]
    pub const fn factor_i64_checked(&self) -> Option<i64> {
        match self {
            UnitBi::Exbi => Some(1_152_921_504_606_846_976),
            UnitBi::Pebi => Some(1_125_899_906_842_624),
            UnitBi::Tebi => Some(1_099_511_627_776),
            UnitBi::Gibi => Some(1_073_741_824),
            UnitBi::Mebi => Some(1_048_576),
            UnitBi::Kibi => Some(1_024),
            UnitBi::None => Some(1),
            _ => None,
        }
    }

    /// Returns the multiplication factor for the binary prefix as an `i64`.
    ///
    /// Only supports the range up to `Exbi`, returning 0 for `Zebi` and `Yobi`.
    #[must_use]
    pub const fn factor_i64(&self) -> i64 {
        match self {
            UnitBi::Exbi => 1_152_921_504_606_846_976,
            UnitBi::Pebi => 1_125_899_906_842_624,
            UnitBi::Tebi => 1_099_511_627_776,
            UnitBi::Gibi => 1_073_741_824,
            UnitBi::Mebi => 1_048_576,
            UnitBi::Kibi => 1_024,
            UnitBi::None => 1,
            _ => 0,
        }
    }

    /// Returns the multiplication factor for the binary prefix as an `i128`.
    pub const fn factor_i128(&self) -> i128 {
        match self {
            UnitBi::Yobi => 1_208_925_819_614_629_174_706_176,
            UnitBi::Zebi => 1_180_591_620_717_411_303_424,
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
            abs if abs >= UnitBi::Yobi.factor() => (value / UnitBi::Yobi.factor(), UnitBi::Yobi),
            abs if abs >= UnitBi::Zebi.factor() => (value / UnitBi::Zebi.factor(), UnitBi::Zebi),
            abs if abs >= UnitBi::Exbi.factor() => (value / UnitBi::Exbi.factor(), UnitBi::Exbi),
            abs if abs >= UnitBi::Pebi.factor() => (value / UnitBi::Pebi.factor(), UnitBi::Pebi),
            abs if abs >= UnitBi::Tebi.factor() => (value / UnitBi::Tebi.factor(), UnitBi::Tebi),
            abs if abs >= UnitBi::Gibi.factor() => (value / UnitBi::Gibi.factor(), UnitBi::Gibi),
            abs if abs >= UnitBi::Mebi.factor() => (value / UnitBi::Mebi.factor(), UnitBi::Mebi),
            abs if abs >= UnitBi::Kibi.factor() => (value / UnitBi::Kibi.factor(), UnitBi::Kibi),
            _ => (value, UnitBi::None),
        }
    }

    /// Reduces `value`, in base units, to the largest prefix that fits in it,
    /// returning the whole part, the prefix and the remainder.
    ///
    /// Negative values give the same prefix, with a negative whole part and remainder.
    #[must_use]
    pub const fn reduce_i64(value: i64) -> (i64, Self, i64) {
        let abs = value.unsigned_abs();
        const PREFIXES: [UnitBi; 6] =
            [UnitBi::Exbi, UnitBi::Pebi, UnitBi::Tebi, UnitBi::Gibi, UnitBi::Mebi, UnitBi::Kibi];
        whilst! { i in 0..PREFIXES.len(); {
            let factor = PREFIXES[i].factor_i64();
            if abs >= factor as u64 {
                return (value / factor, PREFIXES[i], value % factor);
            }
        }}
        (value, UnitBi::None, 0)
    }

    /// Reduces `value`, in base units, to the largest prefix that fits in it,
    /// returning the whole part, the prefix and the remainder.
    ///
    /// Negative values give the same prefix, with a negative whole part and remainder.
    #[must_use]
    pub const fn reduce_i128(value: i128) -> (i128, Self, i128) {
        let abs = value.unsigned_abs();
        const PREFIXES: [UnitBi; 8] = [
            UnitBi::Yobi,
            UnitBi::Zebi,
            UnitBi::Exbi,
            UnitBi::Pebi,
            UnitBi::Tebi,
            UnitBi::Gibi,
            UnitBi::Mebi,
            UnitBi::Kibi,
        ];
        whilst! { i in 0..PREFIXES.len(); {
            let factor = PREFIXES[i].factor_i128();
            if abs >= factor as u128 {
                return (value / factor, PREFIXES[i], value % factor);
            }
        }}
        (value, UnitBi::None, 0)
    }

    /// Reduces the given value to a chain of appropriate binary prefixes as an `f64`,
    /// stopping when the remainder is less than the given threshold.
    #[must_use]
    #[cfg(feature = "alloc")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "alloc")))]
    pub fn reduce_chain(value: f64, threshold: f64) -> Vec<(f64, Self)> {
        is! { value == 0.0, return vec![(0.0, UnitBi::None)] }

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
            result.push((remainder, UnitBi::None));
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
            result.push((remainder, UnitBi::None));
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
            result.push((remainder, UnitBi::None));
        }
        result
    }
}

impl UnitBi {
    /// Returns an iterator in ascending order of magnitude.
    pub fn asc_iter() -> impl Iterator<Item = Self> {
        const UNITS: [UnitBi; 9] = [
            UnitBi::None,
            UnitBi::Kibi,
            UnitBi::Mebi,
            UnitBi::Gibi,
            UnitBi::Tebi,
            UnitBi::Pebi,
            UnitBi::Exbi,
            UnitBi::Zebi,
            UnitBi::Yobi,
        ];
        UNITS.iter().copied()
    }

    /// Returns an iterator in descending order of magnitude.
    pub fn desc_iter() -> impl Iterator<Item = Self> {
        const UNITS: [UnitBi; 9] = [
            UnitBi::Yobi,
            UnitBi::Zebi,
            UnitBi::Exbi,
            UnitBi::Pebi,
            UnitBi::Tebi,
            UnitBi::Gibi,
            UnitBi::Mebi,
            UnitBi::Kibi,
            UnitBi::None,
        ];
        UNITS.iter().copied()
    }
}

impl From<UnitBi> for f32 {
    fn from(from: UnitBi) -> f32 {
        from.factor() as f32
    }
}
impl From<UnitBi> for f64 {
    fn from(from: UnitBi) -> f64 {
        from.factor()
    }
}
impl From<UnitBi> for i64 {
    fn from(from: UnitBi) -> i64 {
        from.factor_i64()
    }
}
impl From<UnitBi> for i128 {
    fn from(from: UnitBi) -> i128 {
        from.factor_i128()
    }
}
__phys_unit_impl_try_from![UnitBi, i64 => i32, i16, u64, u32, u16];
__phys_unit_impl_try_from![UnitBi, i128 => u128];

#[cfg(test)]
mod _test {
    use super::UnitBi::{self, Exbi, Gibi, Kibi, Mebi, Yobi, Zebi};
    #[allow(unused_imports)]
    use crate::FloatConst;
    #[cfg(feature = "alloc")]
    use crate::vec_ as vec;

    /* reduce */

    #[test]
    fn unit_bi_reduce_i64() {
        let value = i64::from(Exbi);
        let (reduced_value, unit, remainder) = UnitBi::reduce_i64(value);
        assert_eq!(reduced_value, 1);
        assert_eq!(unit, Exbi);
        assert_eq!(remainder, 0);

        let value = 2_000_000_000; // Between Gibi and Tebi
        let (reduced_value, unit, remainder) = UnitBi::reduce_i64(value);
        assert_eq!(reduced_value, 1);
        assert_eq!(unit, Gibi);
        assert_eq!(remainder, 926_258_176); // 2_000_000_000 - 1_073_741_824

        let value = 2 * i64::from(Kibi) + 512;
        let (reduced_value, unit, remainder) = UnitBi::reduce_i64(value);
        assert_eq!(reduced_value, 2);
        assert_eq!(unit, Kibi);
        assert_eq!(remainder, 512);
    }

    #[test]
    fn unit_bi_reduce_i128() {
        let value = Yobi.factor_i128();
        let (reduced_value, unit, remainder) = UnitBi::reduce_i128(value);
        assert_eq!(reduced_value, 1);
        assert_eq!(unit, Yobi);
        assert_eq!(remainder, 0);

        let value = i128::from(Zebi) + i128::from(Mebi);
        let (reduced_value, unit, remainder) = UnitBi::reduce_i128(value);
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
            UnitBi::reduce_chain(Gibi.factor(), margin),
            vec![(1.0, Gibi)]
        ];
        assert_eq![
            // multiple unit: 1.5Gi
            UnitBi::reduce_chain(1.5 * Gibi.factor(), margin),
            vec![(1.0, Gibi), (512.0, Mebi)]
        ];
        assert_eq![
            // 1Gi + 1Ki
            UnitBi::reduce_chain(Gibi.factor() + Kibi.factor(), margin),
            vec![(1., Gibi), (1., Kibi)]
        ];
        assert_eq![
            // Small value (only 512Ki)
            UnitBi::reduce_chain(Mebi.factor() / 2., margin),
            vec![(512., Kibi)]
        ];
        assert_eq![
            // Very large value (3Yi + 2Zi + 1Gi)
            UnitBi::reduce_chain(3. * Yobi.factor() + 2. * Zebi.factor() + Gibi.factor(), margin),
            vec![(3.0, Yobi), (2.0, Zebi), (1.0, Gibi)]
        ];
        assert_eq![
            // Zero value
            UnitBi::reduce_chain(0.0, margin),
            vec![(0.0, UnitBi::None)]
        ];
        assert_eq![
            // Fractional value (0.5 Gi)
            UnitBi::reduce_chain(Gibi.factor() / 2., margin),
            vec![(512., Mebi)]
        ];
    }

    #[test]
    fn integer_conversions() {
        use UnitBi::{Kibi, Mebi, None};
        assert_eq!(UnitBi::convert_i64(5, Mebi, Kibi), (5 * 1024, 0));
        assert_eq!(UnitBi::convert_i64(5 * 1024 + 7, Kibi, Mebi), (5, 7));
        assert_eq!(UnitBi::convert_i64(i64::MAX, Mebi, None).0, i64::MAX);
        assert_eq!(UnitBi::convert_i128(-3, Kibi, None), (-3 * 1024, 0));
    }
    #[test]
    fn reduce_keeps_the_sign() {
        assert_eq!(UnitBi::reduce(-5.0 * UnitBi::Kibi.factor()), (-5.0, UnitBi::Kibi));
        assert_eq!(UnitBi::reduce_i64(-5 * 1024 - 1), (-5, UnitBi::Kibi, -1));
        assert_eq!(UnitBi::reduce_i64(i64::MIN).1, UnitBi::Exbi);
        assert_eq!(UnitBi::reduce_i64(0), (0, UnitBi::None, 0));
    }
}
