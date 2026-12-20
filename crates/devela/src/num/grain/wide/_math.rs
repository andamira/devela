// devela::num::grain::wide::_math
//
//! Defines [`__LaneMath`].
//
// Branch-free scalar kernels for the plain lane backend.
// Every lane runs the same instructions, so an unrolled loop over them vectorizes.
//
// Coefficients from Cephes (Stephen L. Moshier): sinf, cosf, expf, tanhf, sin, cos, exp.
// The f64 tanh uses its Taylor series near zero.

use crate::{PhantomData, is};

#[doc(hidden)]
/// Branch-free scalar kernels shared by the plain backend of [`lane!`][crate::lane] floats.
///
/// They stay within a couple ulp of `std` (about 10 for `f64` `tanh`),
/// trading huge arguments and NaN handling for code that vectorizes:
/// - `sin`, `cos`: reduced by quadrant, accurate for `|x| < 8192` (`f32`) or `|x| < 1e9` (`f64`).
/// - `exp`: overflows to infinity and underflows through subnormals to zero.
/// - `tanh`: saturates to `±1`.
/// - NaN arguments give unspecified results.
#[derive(Debug)]
pub struct __LaneMath<T>(PhantomData<T>);

#[rustfmt::skip]
impl __LaneMath<f32> {
    /// The absolute value of `x`.
    #[inline(always)]
    pub const fn abs(x: f32) -> f32 { f32::from_bits(x.to_bits() & 0x7FFF_FFFF) }

    /// The largest integer less than or equal to `x`.
    #[inline(always)]
    pub const fn floor(x: f32) -> f32 {
        // rounds to the nearest integer by adding and subtracting ±2^23
        let c = f32::from_bits(0x4B00_0000 | (x.to_bits() & 0x8000_0000));
        let r = (x + c) - c;
        let r = r - Self::select(r > x, 1.0, 0.0);
        Self::select(Self::abs(x) < 8_388_608.0, r, x) // 2^23: already integral
    }

    /// The sine of `x`, in radians.
    #[inline(always)]
    pub const fn sin(x: f32) -> f32 { let (r, q) = Self::reduce(x); Self::quadrant(r, q) }

    /// The cosine of `x`, in radians.
    #[inline(always)]
    pub const fn cos(x: f32) -> f32 { let (r, q) = Self::reduce(x); Self::quadrant(r, q + 1) }

    /// `e^x`.
    #[inline(always)]
    pub const fn exp(x: f32) -> f32 {
        let x = is![x < -104.0, -104.0, is![x > 89.0, 89.0, x]];
        let (k, ki) = Self::round(x * 1.442_695_f32); // log2(e)
        let r = x - k * 0.693_359_4 - k * -2.121_944_4e-4; // ln(2), split
        let p = 1.987_569_2e-4_f32;
        let p = p * r + 1.398_199_9e-3;
        let p = p * r + 8.333_452e-3;
        let p = p * r + 4.166_579_6e-2;
        let p = p * r + 1.666_666_5e-1;
        let p = p * r + 0.5;
        let e = p * r * r + r + 1.0;
        // 2^k in two normal factors, so overflow and underflow round correctly
        let (k1, k2) = (ki >> 1, ki - (ki >> 1));
        e * f32::from_bits(((k1 + 127) as u32) << 23) * f32::from_bits(((k2 + 127) as u32) << 23)
    }

    /// The hyperbolic tangent of `x`.
    #[inline(always)]
    pub const fn tanh(x: f32) -> f32 {
        let a = Self::abs(x);
        let z = x * x;
        let small = -5.704_988_7e-3_f32;
        let small = small * z + 2.063_909e-2;
        let small = small * z - 5.373_971_6e-2;
        let small = small * z + 1.333_144_2e-1;
        let small = small * z - 3.333_328e-1;
        let small = small * z * x + x;
        let large = 1.0 - 2.0 / (Self::exp(a + a) + 1.0);
        let large = f32::from_bits(large.to_bits() | (x.to_bits() & 0x8000_0000));
        Self::select(a < 0.625, small, large)
    }

    /* helpers */

    /// Returns `a` if `cond`, or else `b`, with bit masks that vectorize.
    #[inline(always)]
    const fn select(cond: bool, a: f32, b: f32) -> f32 {
        let m = (cond as u32).wrapping_neg();
        f32::from_bits((a.to_bits() & m) | (b.to_bits() & !m))
    }

    /// Rounds to the nearest integer, ties to even, for `|x| < 2^22`.
    ///
    /// Returns it as a float and as an integer, which is read from the bits
    /// of the shifted sum, since a float to int cast doesn't vectorize.
    #[inline(always)]
    const fn round(x: f32) -> (f32, i32) {
        let m = x + 12_582_912.0; // 1.5 * 2^23
        (m - 12_582_912.0, m.to_bits() as i32 - 0x4B40_0000)
    }

    /// Returns `x - q·π/2` and the quadrant `q`.
    #[inline(always)]
    const fn reduce(x: f32) -> (f32, i32) {
        let (q, qi) = Self::round(x * core::f32::consts::FRAC_2_PI);
        let r = x - q * 1.570_312_5 - q * 4.837_513e-4 - q * 7.549_79e-8; // π/2, split
        (r, qi)
    }

    /// The sine of `r + q·π/2`, for `|r| <= π/4`.
    #[inline(always)]
    const fn quadrant(r: f32, q: i32) -> f32 {
        let z = r * r;
        let s = -1.951_529_6e-4_f32;
        let s = s * z + 8.332_161e-3;
        let s = s * z - 1.666_665_5e-1;
        let s = s * z * r + r;
        let c = 2.443_315_7e-5_f32;
        let c = c * z - 1.388_731_6e-3;
        let c = c * z + 4.166_664_6e-2;
        let c = c * z * z - 0.5 * z + 1.0;
        // odd quadrants take the cosine, and the upper half is negated
        let odd = ((q & 1) as u32).wrapping_neg();
        let v = (c.to_bits() & odd) | (s.to_bits() & !odd);
        f32::from_bits(v ^ (((q & 2) as u32) << 30))
    }
}

#[rustfmt::skip]
impl __LaneMath<f64> {
    /// The absolute value of `x`.
    #[inline(always)]
    pub const fn abs(x: f64) -> f64 { f64::from_bits(x.to_bits() & 0x7FFF_FFFF_FFFF_FFFF) }

    /// The largest integer less than or equal to `x`.
    #[inline(always)]
    pub const fn floor(x: f64) -> f64 {
        // rounds to the nearest integer by adding and subtracting ±2^52
        let c = f64::from_bits(0x4330_0000_0000_0000 | (x.to_bits() & 0x8000_0000_0000_0000));
        let r = (x + c) - c;
        let r = r - Self::select(r > x, 1.0, 0.0);
        Self::select(Self::abs(x) < 4_503_599_627_370_496.0, r, x) // 2^52: already integral
    }

    /// The sine of `x`, in radians.
    #[inline(always)]
    pub const fn sin(x: f64) -> f64 { let (r, q) = Self::reduce(x); Self::quadrant(r, q) }

    /// The cosine of `x`, in radians.
    #[inline(always)]
    pub const fn cos(x: f64) -> f64 { let (r, q) = Self::reduce(x); Self::quadrant(r, q + 1) }

    /// `e^x`.
    #[inline(always)]
    pub const fn exp(x: f64) -> f64 {
        let x = is![x < -746.0, -746.0, is![x > 710.0, 710.0, x]];
        let (k, ki) = Self::round(x * ::core::f64::consts::LOG2_E);
        let r = x - k * 6.931_457_519_531_25e-1 - k * 1.428_606_820_309_417_2e-6; // ln(2), split
        let z = r * r;
        let p = 1.261_771_930_748_105_9e-4;
        let p = p * z + 3.029_944_077_074_419_6e-2;
        let p = (p * z + 1.0) * r;
        let q = 3.001_985_051_386_644_6e-6;
        let q = q * z + 2.524_483_403_496_841e-3;
        let q = q * z + 2.272_655_482_081_550_3e-1;
        let q = q * z + 2.0;
        let e = 1.0 + 2.0 * (p / (q - p));
        // 2^k in two normal factors, so overflow and underflow round correctly
        let (k1, k2) = (ki >> 1, ki - (ki >> 1));
        e * f64::from_bits(((k1 + 1023) as u64) << 52) * f64::from_bits(((k2 + 1023) as u64) << 52)
    }

    /// The hyperbolic tangent of `x`.
    #[inline(always)]
    pub const fn tanh(x: f64) -> f64 {
        let a = Self::abs(x);
        let z = x * x;
        let small = -929_569.0 / 638_512_875.0;
        let small = small * z + 21_844.0 / 6_081_075.0;
        let small = small * z - 1_382.0 / 155_925.0;
        let small = small * z + 62.0 / 2_835.0;
        let small = small * z - 17.0 / 315.0;
        let small = small * z + 2.0 / 15.0;
        let small = small * z - 1.0 / 3.0;
        let small = small * z * x + x;
        let large = 1.0 - 2.0 / (Self::exp(a + a) + 1.0);
        let large = f64::from_bits(large.to_bits() | (x.to_bits() & 0x8000_0000_0000_0000));
        Self::select(a < 0.1, small, large)
    }

    /* helpers */

    /// Returns `a` if `cond`, or else `b`, with bit masks that vectorize.
    #[inline(always)]
    const fn select(cond: bool, a: f64, b: f64) -> f64 {
        let m = (cond as u64).wrapping_neg();
        f64::from_bits((a.to_bits() & m) | (b.to_bits() & !m))
    }

    /// Rounds to the nearest integer, ties to even, for `|x| < 2^51`.
    ///
    /// Returns it as a float and as an integer, which is read from the bits
    /// of the shifted sum, since a float to int cast doesn't vectorize.
    #[inline(always)]
    const fn round(x: f64) -> (f64, i64) {
        let m = x + 6_755_399_441_055_744.0; // 1.5 * 2^52
        (m - 6_755_399_441_055_744.0, m.to_bits() as i64 - 0x4338_0000_0000_0000)
    }

    /// Returns `x - q·π/2` and the quadrant `q`.
    #[inline(always)]
    const fn reduce(x: f64) -> (f64, i64) {
        let (q, qi) = Self::round(x * core::f64::consts::FRAC_2_PI);
        let r = x - q * 1.570_796_251_296_997 // π/2, split
            - q * 7.549_789_415_861_596e-8
            - q * 5.390_302_858_158_119e-15;
        (r, qi)
    }

    /// The sine of `r + q·π/2`, for `|r| <= π/4`.
    #[inline(always)]
    const fn quadrant(r: f64, q: i64) -> f64 {
        let z = r * r;
        let s = 1.589_623_015_765_465_7e-10;
        let s = s * z - 2.505_074_776_285_780_7e-8;
        let s = s * z + 2.755_731_362_138_572_5e-6;
        let s = s * z - 1.984_126_982_958_954e-4;
        let s = s * z + 8.333_333_333_322_118e-3;
        let s = s * z - 1.666_666_666_666_663e-1;
        let s = s * z * r + r;
        let c = -1.135_853_652_138_768_2e-11;
        let c = c * z + 2.087_570_084_197_473e-9;
        let c = c * z - 2.755_731_417_929_674e-7;
        let c = c * z + 2.480_158_728_885_170_5e-5;
        let c = c * z - 1.388_888_888_887_305_6e-3;
        let c = c * z + 4.166_666_666_666_659e-2;
        let c = c * z * z - 0.5 * z + 1.0;
        // odd quadrants take the cosine, and the upper half is negated
        let odd = ((q & 1) as u64).wrapping_neg();
        let v = (c.to_bits() & odd) | (s.to_bits() & !odd);
        f64::from_bits(v ^ (((q & 2) as u64) << 62))
    }
}
