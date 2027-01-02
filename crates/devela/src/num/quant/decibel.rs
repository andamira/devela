//
//! Defines [`Decibel`].
//
// TOC
// - struct Decibel
// - impls
// - private helpers

use crate::{Add, AddAssign, ConstInit, Neg, Sub, SubAssign, impl_trait, is};

#[doc = crate::_tags!(num quant)]
/// A ratio in decibels, between two amplitudes or between two powers.
#[doc = crate::_doc_meta! {
    location("num/quant", struct Decibel),
    test_size_of2(Decibel = { 64: 2 align 2, 32: 2 align 2, 16a1: 2 align 1, 16a2: 2 align 2 }),
}]
/// Multiplying ratios is adding decibels, so equal steps are equal proportions.
/// That's close to how loudness is perceived, and the reason to use them for volumes.
///
/// | decibels | amplitude | power |
/// |---------:|----------:|------:|
/// |       20 |       10  |  100  |
/// |        6 |       ≈2  |   ≈4  |
/// |        3 |     ≈1.4  |   ≈2  |
/// |        0 |        1  |    1  |
/// |       -6 |     ≈0.5  | ≈0.25 |
/// |      -20 |      0.1  | 0.01  |
/// |     -inf |        0  |    0  |
///
/// It counts hundredths of a decibel, up to 327.67 in both directions.
/// The operations saturate, and [`NEG_INFINITY`][Self::NEG_INFINITY] is the ratio of zero.
///
/// # Example
/// ```
/// # use devela::Decibel;
/// let volume = Decibel::new(-20);
/// assert_eq!(volume.to_amplitude(), 0.1);
/// assert_eq!((volume - Decibel::new(6)).to_string(), "-26 dB");
/// assert_eq!(Decibel::from_amplitude(0.5).to_string(), "-6.02 dB");
/// assert_eq!(Decibel::from_power(0.5).to_string(), "-3.01 dB");
/// ```
#[must_use]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Decibel(i16);

/// # Constants
impl Decibel {
    /// Equal quantities: a ratio of 1.
    pub const ZERO: Self = Self(0);
    /// The ratio of zero to anything, like silence. It's less than [`MIN`][Self::MIN].
    pub const NEG_INFINITY: Self = Self(i16::MIN);
    /// The least finite ratio, of -327.67 dB.
    pub const MIN: Self = Self(-i16::MAX);
    /// The greatest ratio, of 327.67 dB.
    pub const MAX: Self = Self(i16::MAX);
}

/// # Construction and conversion
impl Decibel {
    /// Constructs it from whole decibels, saturating.
    pub const fn new(decibels: i16) -> Self {
        Self::saturate(decibels as i32 * 100)
    }
    /// Constructs it from hundredths of a decibel.
    ///
    /// The least value, `i16::MIN`, is [`NEG_INFINITY`][Self::NEG_INFINITY].
    pub const fn from_hundredths(hundredths: i16) -> Self {
        Self(hundredths)
    }
    /// Returns the hundredths of a decibel.
    ///
    /// The least value, `i16::MIN`, is [`NEG_INFINITY`][Self::NEG_INFINITY].
    #[must_use]
    pub const fn hundredths(self) -> i16 {
        self.0
    }

    /// Returns how many decibels there are between an amplitude and another one of 1.
    ///
    /// Amplitudes are quantities like a sample, a voltage or a pressure.
    /// The sign is ignored, and NaN is like zero.
    pub const fn from_amplitude(amplitude: f32) -> Self {
        Self::from_ratio(amplitude.abs(), 2000.0)
    }
    /// Returns the amplitude, relative to another one of 1.
    ///
    /// It's by how much to multiply the samples of a sound to change its level.
    #[must_use]
    pub const fn to_amplitude(self) -> f32 {
        self.to_ratio(2000.0)
    }

    /// Returns how many decibels there are between a power and another one of 1.
    ///
    /// Powers, energies and intensities grow with the square of an amplitude.
    /// Negative ones and NaN are like zero.
    pub const fn from_power(power: f32) -> Self {
        Self::from_ratio(power, 1000.0)
    }
    /// Returns the power, relative to another one of 1.
    #[must_use]
    pub const fn to_power(self) -> f32 {
        self.to_ratio(1000.0)
    }
}

/// # Operations
impl Decibel {
    /// Returns whether it's not the ratio of zero.
    #[must_use]
    pub const fn is_finite(self) -> bool {
        self.0 != Self::NEG_INFINITY.0
    }
    /// Adds decibels, which multiplies the ratios. With a ratio of zero, it's zero.
    pub const fn saturating_add(self, other: Self) -> Self {
        is! { !self.is_finite() || !other.is_finite(), return Self::NEG_INFINITY }
        Self::saturate(self.0 as i32 + other.0 as i32)
    }
    /// Subtracts decibels, which divides the ratios. A ratio of zero remains zero,
    /// and otherwise dividing by it gives [`MAX`][Self::MAX].
    pub const fn saturating_sub(self, other: Self) -> Self {
        is! { !self.is_finite(), return self }
        is! { !other.is_finite(), return Self::MAX }
        Self::saturate(self.0 as i32 - other.0 as i32)
    }

    /* private helpers */

    /// Limits the hundredths to the finite ones.
    const fn saturate(hundredths: i32) -> Self {
        let max = i16::MAX as i32;
        Self(is![hundredths > max, max, is![hundredths < -max, -max, hundredths]] as i16)
    }
    /// 10 ^ (hundredths / `decade`), with as many hundredths in each `decade`.
    const fn to_ratio(self, decade: f64) -> f32 {
        is! { !self.is_finite(), return 0.0 }
        // As a power of 2, only its fraction needs a series.
        let log2 = self.0 as f64 / decade * core::f64::consts::LOG2_10;
        let whole = log2 as i64 - (log2 < 0.0) as i64;
        let x = (log2 - whole as f64) * core::f64::consts::LN_2;
        let (mut term, mut sum, mut n) = (1.0, 1.0, 1.0);
        while n < 18.0 {
            term *= x / n;
            sum += term;
            n += 1.0;
        }
        (sum * f64::from_bits(((1023 + whole) as u64) << 52)) as f32
    }
    /// log10(`ratio`) * `decade`, rounded to the nearest.
    const fn from_ratio(ratio: f32, decade: f64) -> Self {
        is! { ratio.is_nan() || ratio <= 0.0, return Self::NEG_INFINITY }
        is! { ratio.is_infinite(), return Self::MAX }
        // Every f32 is normal as an f64.
        let bits = (ratio as f64).to_bits();
        let whole = (bits >> 52) as i64 - 1023;
        let m = f64::from_bits(bits & ((1 << 52) - 1) | 1023 << 52);
        // log2 of the mantissa, in [1, 2): ln(m) = 2·atanh(z)
        let z = (m - 1.0) / (m + 1.0);
        let (mut term, mut sum, mut n) = (z, 0.0, 1.0);
        while n < 30.0 {
            sum += term / n;
            term *= z * z;
            n += 2.0;
        }
        let log2 = whole as f64 + 2.0 * sum * core::f64::consts::LOG2_E;
        let hundredths = log2 * core::f64::consts::LOG10_2 * decade;
        Self::saturate((hundredths + is![hundredths < 0.0, -0.5, 0.5]) as i32)
    }
}

impl ConstInit for Decibel {
    /// A ratio of 1.
    const INIT: Self = Self::ZERO;
}
impl Add for Decibel {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        self.saturating_add(other)
    }
}
impl Sub for Decibel {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        self.saturating_sub(other)
    }
}
impl AddAssign for Decibel {
    fn add_assign(&mut self, other: Self) {
        *self = self.saturating_add(other);
    }
}
impl SubAssign for Decibel {
    fn sub_assign(&mut self, other: Self) {
        *self = self.saturating_sub(other);
    }
}
impl Neg for Decibel {
    type Output = Self;
    /// The inverse ratio.
    fn neg(self) -> Self {
        Self::ZERO.saturating_sub(self)
    }
}
// Without the decimals that aren't needed.
impl_trait![fmt::Display for Decibel |self, f| {
    is! { !self.is_finite(), return f.write_str("-inf dB") }
    let sign = is![self.0 < 0, "-", is![f.sign_plus(), "+", ""]];
    let (whole, cents) = (self.0.unsigned_abs() / 100, self.0.unsigned_abs() % 100);
    match (cents, cents % 10) {
        (0, _) => write!(f, "{sign}{whole} dB"),
        (_, 0) => write!(f, "{sign}{whole}.{} dB", cents / 10),
        _ => write!(f, "{sign}{whole}.{cents:02} dB"),
    }
}];

#[cfg(test)]
mod _test {
    use super::*;

    const fn db(hundredths: i16) -> Decibel {
        Decibel::from_hundredths(hundredths)
    }

    #[test]
    fn known_ratios() {
        for (decibels, ratio) in
            [(0, 1.0), (20, 10.0), (-20, 0.1), (-40, 0.01), (100, 1e5), (-120, 1e-6), (320, 1e16)]
        {
            assert_eq!(Decibel::new(decibels).to_amplitude(), ratio);
            assert_eq!(Decibel::from_amplitude(ratio), Decibel::new(decibels));
            assert_eq!(Decibel::from_amplitude(-ratio), Decibel::new(decibels));
            assert_eq!(Decibel::new(decibels / 2).to_power(), ratio);
            assert_eq!(Decibel::from_power(ratio), Decibel::new(decibels / 2));
        }
        const HALF: Decibel = Decibel::from_amplitude(0.5);
        assert_eq!((HALF, Decibel::from_power(0.5)), (db(-602), db(-301)));
        const RATIO: f32 = HALF.to_amplitude();
        assert!((RATIO - 0.500_03).abs() < 1e-5);
    }
    #[test]
    fn limits() {
        let zero = Decibel::NEG_INFINITY;
        for from in [Decibel::from_amplitude, Decibel::from_power] {
            assert_eq!([from(0.0), from(-0.0), from(f32::NAN)], [zero; 3]);
            assert_eq!(from(f32::INFINITY), Decibel::MAX);
        }
        assert_eq!(Decibel::from_power(-1.0), zero);
        assert_eq!((zero.to_amplitude(), zero.to_power()), (0.0, 0.0));
        assert!(zero < Decibel::MIN && !zero.is_finite() && Decibel::MIN.is_finite());
        // the least number is beyond, but it isn't zero
        assert_eq!(Decibel::from_amplitude(f32::from_bits(1)), Decibel::MIN);
        assert_eq!(Decibel::from_amplitude(f32::MAX), Decibel::MAX);
        assert_eq!((Decibel::new(328), Decibel::new(-328)), (Decibel::MAX, Decibel::MIN));
    }
    #[test]
    #[cfg_attr(miri, ignore)]
    fn round_trips() {
        let mut last = (0.0, 0.0);
        for i in -i16::MAX..=i16::MAX {
            let ratios = (db(i).to_amplitude(), db(i).to_power());
            assert_eq!(Decibel::from_amplitude(ratios.0), db(i));
            assert_eq!(Decibel::from_power(ratios.1), db(i));
            assert!(ratios.0 > last.0 && ratios.1 > last.1, "{i}");
            last = ratios;
            #[cfg(feature = "std")]
            {
                let exact = 10f64.powf(f64::from(i) / 2000.0);
                assert!((f64::from(ratios.0) / exact - 1.0).abs() < 1e-7, "{i}");
            }
        }
    }
    #[test]
    fn operations() {
        let (a, zero) = (db(-650), Decibel::NEG_INFINITY);
        assert_eq!((a + db(50), a - db(50), -a), (db(-600), db(-700), db(650)));
        assert_eq!((Decibel::MIN + a, Decibel::MAX - a), (Decibel::MIN, Decibel::MAX));
        assert_eq!(
            (zero + Decibel::MAX, a + zero, zero - a, zero - zero),
            (zero, zero, zero, zero)
        );
        assert_eq!((a - zero, -zero), (Decibel::MAX, Decibel::MAX));
        let mut b = a;
        b += db(3);
        b -= db(5);
        assert_eq!(b, db(-652));
    }
    #[test]
    #[cfg(feature = "alloc")]
    fn display() {
        use crate::ToString;
        for (hundredths, text) in [
            (0, "0 dB"),
            (-3000, "-30 dB"),
            (-50, "-0.5 dB"),
            (-602, "-6.02 dB"),
            (1210, "12.1 dB"),
        ] {
            assert_eq!(db(hundredths).to_string(), text);
        }
        assert_eq!(Decibel::NEG_INFINITY.to_string(), "-inf dB");
        assert_eq!(crate::format!("{:+}", Decibel::new(3)), "+3 dB");
    }
}
