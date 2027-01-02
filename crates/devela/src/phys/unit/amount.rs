//
//! Defines [`PrefixAmount`].
//

use crate::{PrefixBi, PrefixSi, impl_trait, is};

#[doc = crate::_tags!(num)]
/// A quantity split for reading, as a number and a prefix.
#[doc = crate::_doc_meta!{
    location("phys/unit", struct PrefixAmount),
    test_size_of2(PrefixAmount = {
        64: 8 align 2, 32: 8 align 2, 16a1: 7 align 1, 16a2: 8 align 2,
    }; niche Option),
}]
/// It's made with [`PrefixBi::amount`] or [`PrefixSi::amount`],
/// in integers and without allocating.
///
/// It's displayed as the number, a space and the symbol of the prefix,
/// so the symbol of the unit can follow.
///
/// # Example
/// ```
/// # use devela::{PrefixBi, PrefixSi};
/// assert_eq!(format!("{}B", PrefixBi::amount(512, 1)), "512 B");
/// assert_eq!(format!("{}B", PrefixBi::amount(1536, 1)), "1.5 KiB");
/// assert_eq!(format!("{}Hz", PrefixSi::amount(44_100, 1)), "44.1 kHz");
/// ```
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PrefixAmount {
    whole: u16,
    fraction: u16,
    decimals: u8,
    prefix: AmountPrefix,
}

/// The prefix of an amount, from either family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum AmountPrefix {
    Bi(PrefixBi),
    Si(PrefixSi),
}

impl PrefixAmount {
    /// Returns the integral part.
    #[must_use]
    pub const fn whole(&self) -> u16 {
        self.whole
    }
    /// Returns the fractional part, as an integer of [`decimals`][Self::decimals] digits.
    #[must_use]
    pub const fn fraction(&self) -> u16 {
        self.fraction
    }
    /// Returns the number of decimals. There are none without a prefix.
    #[must_use]
    pub const fn decimals(&self) -> u8 {
        self.decimals
    }
    /// Returns the symbol of the prefix.
    #[must_use]
    pub const fn symbol(&self) -> &'static str {
        match self.prefix {
            AmountPrefix::Bi(prefix) => prefix.symbol(),
            AmountPrefix::Si(prefix) => prefix.symbol(),
        }
    }

    /// Splits `value`, where `prefixes` are those of the successive powers of `base`.
    const fn split(value: u64, base: u64, prefixes: &[AmountPrefix], decimals: u8) -> Self {
        let (mut i, mut factor) = (0, 1_u64);
        while i + 1 < prefixes.len() && value / factor >= base {
            factor *= base;
            i += 1;
        }
        is! { i == 0, return Self { whole: value as u16, fraction: 0, decimals: 0, prefix: prefixes[0] } }
        let decimals = is![decimals > 3, 3, decimals];
        let scale = 10_u128.pow(decimals as u32);
        let mut scaled = (value as u128 * scale + factor as u128 / 2) / factor as u128;
        // rounding can reach the next prefix
        if scaled >= base as u128 * scale && i + 1 < prefixes.len() {
            factor *= base;
            i += 1;
            scaled = (value as u128 * scale + factor as u128 / 2) / factor as u128;
        }
        Self {
            whole: (scaled / scale) as u16,
            fraction: (scaled % scale) as u16,
            decimals,
            prefix: prefixes[i],
        }
    }
}

impl PrefixBi {
    /// Splits a `value` in base units, with up to 3 `decimals`, rounding half up.
    pub const fn amount(value: u64, decimals: u8) -> PrefixAmount {
        const PREFIXES: [AmountPrefix; 7] = [
            AmountPrefix::Bi(PrefixBi::One),
            AmountPrefix::Bi(PrefixBi::Kibi),
            AmountPrefix::Bi(PrefixBi::Mebi),
            AmountPrefix::Bi(PrefixBi::Gibi),
            AmountPrefix::Bi(PrefixBi::Tebi),
            AmountPrefix::Bi(PrefixBi::Pebi),
            AmountPrefix::Bi(PrefixBi::Exbi),
        ];
        PrefixAmount::split(value, 1024, &PREFIXES, decimals)
    }
}
impl PrefixSi {
    /// Splits a `value` in base units, with up to 3 `decimals`, rounding half up.
    ///
    /// It only uses the prefixes of the powers of 1000.
    pub const fn amount(value: u64, decimals: u8) -> PrefixAmount {
        const PREFIXES: [AmountPrefix; 7] = [
            AmountPrefix::Si(PrefixSi::One),
            AmountPrefix::Si(PrefixSi::Kilo),
            AmountPrefix::Si(PrefixSi::Mega),
            AmountPrefix::Si(PrefixSi::Giga),
            AmountPrefix::Si(PrefixSi::Tera),
            AmountPrefix::Si(PrefixSi::Peta),
            AmountPrefix::Si(PrefixSi::Exa),
        ];
        PrefixAmount::split(value, 1000, &PREFIXES, decimals)
    }
}

impl_trait![fmt::Display for PrefixAmount |self, f| {
    write!(f, "{}", self.whole)?;
    if self.decimals > 0 {
        write!(f, ".{:0width$}", self.fraction, width = self.decimals as usize)?;
    }
    write!(f, " {}", self.symbol())
}];

#[cfg(test)]
mod _test {
    use super::*;

    fn parts(a: PrefixAmount) -> (u16, u16, &'static str) {
        (a.whole(), a.fraction(), a.symbol())
    }

    #[test]
    fn splits() {
        assert_eq!(parts(PrefixBi::amount(0, 1)), (0, 0, ""));
        assert_eq!(parts(PrefixBi::amount(1023, 1)), (1023, 0, ""));
        assert_eq!(parts(PrefixBi::amount(1024, 1)), (1, 0, "Ki"));
        assert_eq!(parts(PrefixSi::amount(1050, 2)), (1, 5, "k"));
        assert_eq!(parts(PrefixSi::amount(1999, 0)), (2, 0, "k"));
    }
    #[test]
    fn rounding_reaches_the_next_prefix() {
        assert_eq!(parts(PrefixBi::amount(1024 * 1024 - 1, 1)), (1, 0, "Mi"));
        assert_eq!(parts(PrefixSi::amount(999_950, 1)), (1, 0, "M"));
        assert_eq!(parts(PrefixSi::amount(999_949, 1)), (999, 9, "k"));
    }
    #[test]
    fn limits() {
        assert_eq!(parts(PrefixBi::amount(u64::MAX, 3)), (16, 0, "Ei"));
        assert_eq!(parts(PrefixSi::amount(u64::MAX, 9)), (18, 447, "E"));
    }
}
