//
//! Defines [`__FixedMath`], [`__fixed!`].
//

use crate::{__LaneMath, PhantomData};

#[doc(hidden)]
/// Const functions for [`fixed!`][crate::fixed]: in `f64`, to build the tables at compile time,
/// and in narrow integers, for CPUs where wide products and quotients are very slow.
#[derive(Debug)]
pub struct __FixedMath(PhantomData<()>);

#[rustfmt::skip]
impl __FixedMath {
    /// `sin(2π·t)`, for a fraction of a turn `t`.
    pub const fn sin_turn(t: f64) -> f64 { __LaneMath::<f64>::sin(t * core::f64::consts::TAU) }
    /// `2^x`.
    pub const fn exp2(x: f64) -> f64 { __LaneMath::<f64>::exp(x * core::f64::consts::LN_2) }
    /// `tanh(x)`.
    pub const fn tanh(x: f64) -> f64 { __LaneMath::<f64>::tanh(x) }
    /// `log2(x)`, for `x` in `[1, 2]`.
    pub const fn log2_1_2(x: f64) -> f64 {
        // ln(x) = 2·atanh(z), z = (x-1)/(x+1) <= 1/3
        let z = (x - 1.0) / (x + 1.0);
        let (z2, mut term, mut sum, mut n) = (z * z, z, 0.0, 1.0);
        while n < 60.0 { sum += term / n; term *= z2; n += 2.0; }
        2.0 * sum * core::f64::consts::LOG2_E
    }
    /// Returns how many bits the integer part of `k > 0` needs (0 below 1).
    pub const fn int_bits(k: f64) -> u32 {
        let (mut bits, mut limit) = (0, 1.0);
        while k >= limit { bits += 1; limit *= 2.0; }
        bits
    }
}

/// # Narrow arithmetic
///
/// On an 8-bit CPU a 32-bit product or quotient is a library call: on a Z80 they take around
/// 16,000 and 39,000 T-states. These use bytes, byte counters and shifts wherever possible.
impl __FixedMath {
    /// Converts radians to 256ths of a turn, keeping the fraction bits, and wrapping whole turns.
    ///
    /// Multiplies by 256/2π = 40.7437 as 32 + 8 + 1/2 + 1/4 - 1/128 + 1/512.
    #[inline]
    pub const fn turns_16(radians: i16) -> u16 {
        let (high, eight, half) = (radians >> 8, radians << 3, radians >> 1);
        (eight << 2)
            .wrapping_add(eight)
            .wrapping_add(half)
            .wrapping_add(half >> 1)
            .wrapping_sub(high << 1)
            .wrapping_add(high >> 1) as u16
    }
    /// The product of two 16-bit numbers.
    ///
    /// On small CPUs it's kept as a function, so the compiler can't fold constant factors:
    /// it would turn them into a 32-bit product, around 10 times slower on a Z80.
    #[cfg_attr(target_pointer_width = "16", inline(never))]
    #[cfg_attr(not(target_pointer_width = "16"), inline(always))]
    pub const fn mul_16(a: i16, b: i16) -> i32 {
        a as i32 * b as i32
    }
    /// Shifts a wide product to the right by 8 to 15 places, moving its halves
    /// to do only a few of them.
    #[inline]
    pub const fn shr_product(product: i32, places: u32) -> i32 {
        ((product >> 16) << (16 - places)) | (product as u16 >> places) as i32
    }
    /// Returns the quotient of two Q8.8 magnitudes, wrapping. The divisor can't be zero.
    ///
    /// The dividend is `a << 8`, divided byte by byte.
    pub const fn div_q8_8(a: u16, divisor: u16) -> u16 {
        let [low, high] = a.to_le_bytes();
        // The quotient of the first byte would overflow: only its rest matters.
        let mut rest = high as u16;
        if rest >= divisor {
            rest = 0;
            let _ = Self::div_byte_by_15(&mut rest, high, divisor);
        }
        let high = if rest == 0 && (low as u16) < divisor {
            rest = low as u16;
            0
        } else {
            Self::div_byte_by_15(&mut rest, low, divisor)
        };
        u16::from_le_bytes([Self::div_byte_by_15(&mut rest, 0, divisor), high])
    }
    /// Divides one more byte by a divisor up to 2^15, updating the rest.
    const fn div_byte_by_15(rest: &mut u16, mut byte: u8, divisor: u16) -> u8 {
        let (mut r, mut i) = (*rest, 0_u8);
        while i < 8 {
            r <<= 1;
            if byte & 0x80 != 0 {
                r |= 1;
            }
            byte <<= 1;
            if r >= divisor {
                r -= divisor;
                byte |= 1;
            }
            i += 1;
        }
        *rest = r;
        byte
    }
    /// Returns the position of the highest bit of a non-zero number,
    /// and the bits after it, moved to the top.
    pub const fn normalize_16(mut n: u16) -> (u8, u16) {
        let mut msb = 15_u8;
        if n < 256 {
            n <<= 8;
            msb = 7;
        }
        while n & 0x8000 == 0 {
            n <<= 1;
            msb -= 1;
        }
        (msb, n << 1)
    }
    /// Interpolates between two values that differ by 7 at most, by a `fraction` of 256.
    #[inline]
    pub const fn lerp_3_bits(start: i16, end: i16, fraction: u8) -> i16 {
        let step = (end - start) as i8;
        let (mut bits, mut sum, mut i) = (step.unsigned_abs(), 0_u8, 0_u8);
        while i < 3 {
            // From the lowest bit, halving the sum.
            sum >>= 1;
            if bits & 1 != 0 {
                sum += fraction >> 1;
            }
            bits >>= 1;
            i += 1;
        }
        let sum = (sum >> 5) as i16;
        crate::is![step < 0, start - sum, start + sum]
    }
}

/// Long division by bytes, of a dividend twice as wide as the divisor.
macro_rules! impl_div {
    ($($div:ident, $div_byte:ident: $U:ty, $D:ty, [$($byte:ident)+]);+ $(;)?) => { $(
        impl __FixedMath {
            /// Returns the quotient. The divisor can't be zero.
            pub const fn $div(dividend: $U, divisor: $D) -> $U {
                let [$($byte),+] = dividend.to_be_bytes();
                let mut rest = 0;
                $( let $byte = Self::$div_byte(&mut rest, $byte, divisor); )+
                <$U>::from_be_bytes([$($byte),+])
            }
            /// Divides one more byte, updating the rest.
            const fn $div_byte(rest: &mut $D, mut byte: u8, divisor: $D) -> u8 {
                // The first bytes are often smaller than the divisor.
                if *rest == 0 && (byte as $D) < divisor {
                    *rest = byte as $D;
                    return 0;
                }
                let (mut r, mut i) = (*rest, 0_u8);
                while i < 8 {
                    let carry = r & (1 << (<$D>::BITS - 1)) != 0;
                    r <<= 1;
                    if byte & 0x80 != 0 {
                        r |= 1;
                    }
                    // The quotient enters by the bottom, as the dividend leaves by the top.
                    byte <<= 1;
                    if carry || r >= divisor {
                        r = r.wrapping_sub(divisor);
                        byte |= 1;
                    }
                    i += 1;
                }
                *rest = r;
                byte
            }
        }
    )+ };
}
impl_div! {
    div_32_by_16, div_byte_by_16: u32, u16, [a b c d];
    div_64_by_32, div_byte_by_32: u64, u32, [a b c d e f g h];
    div_128_by_64, div_byte_by_64: u128, u64, [a b c d e f g h i_ j k l m n o p];
}

/// Square roots digit by digit, in base 2, only with shifts, additions and comparisons.
macro_rules! impl_sqrt {
    ($($sqrt:ident, $step:ident: $U:ty, $D:ty, [$($byte:ident)+]);+ $(;)?) => { $(
        impl __FixedMath {
            /// Returns the root, rounded down. It must have 2 bits less than its type.
            pub const fn $sqrt(n: $U) -> $D {
                let [$($byte),+] = n.to_be_bytes();
                let (mut root, mut rest) = (0, 0);
                $( Self::$step(&mut root, &mut rest, $byte); )+
                root
            }
            /// Adds the 4 bits of the root that depend on one more byte.
            const fn $step(root: &mut $D, rest: &mut $D, mut byte: u8) {
                if *root == 0 && byte == 0 {
                    return; // still in the leading zeros
                }
                let (mut q, mut r, mut i) = (*root, *rest, 0_u8);
                while i < 4 {
                    // Appends 2 bits of the number to the rest…
                    r <<= 1;
                    if byte & 0x80 != 0 { r |= 1; }
                    r <<= 1;
                    if byte & 0x40 != 0 { r |= 1; }
                    byte <<= 2;
                    // …and a 1 to the root if (2·root + 1)² still fits: 4·root + 1 <= rest.
                    q <<= 1;
                    let next = q << 1 | 1;
                    if r >= next {
                        r -= next;
                        q |= 1;
                    }
                    i += 1;
                }
                *root = q;
                *rest = r;
            }
        }
    )+ };
}
impl_sqrt! {
    sqrt_32, sqrt_step_32: u32, u16, [a b c d];
    sqrt_64, sqrt_step_64: u64, u32, [a b c d e f g h];
    sqrt_128, sqrt_step_128: u128, u64, [a b c d e f g h i_ j k l m n o p];
}

/// Private API of [`fixed!`][crate::fixed].
#[doc(hidden)]
#[macro_export]
macro_rules! __fixed· {
    /* grammar, after the optional header ($pol is `[]` or `[policy]`) */

    (%grammar $pol:tt
        // concrete definition + impl
        $(#[$attr:meta])*
        $vis:vis struct $Name:ident : ($Carrier:ident, $F:literal) impl;
        ops($($op:ident),* $(,)?);
    ) => {
        $(#[$attr])*
        #[must_use]
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
        $vis struct $Name($Carrier);

        impl $crate::ConstInit for $Name { const INIT: Self = Self($Carrier::INIT); }

        $crate::__fixed!(%policy $pol
            vis[$vis] name[$Name] target[$Name] carrier[$Carrier] frac[$F] ops[$($op),*]);
    };
    (%grammar $pol:tt
        // generic definition + impls
        $(#[$attr:meta])*
        $vis:vis struct $Name:ident : <> impl ($($Carrier:ident : $F:literal),+ $(,)?);
        ops($($op:ident),* $(,)?);
    ) => {
        $crate::__fixed!(%grammar [] $(#[$attr])* $vis struct $Name : <>;);
        $crate::__fixed!(%grammar $pol impl $Name : <> ($($Carrier : $F),+); ops($($op),*););
    };
    (%grammar $pol:tt
        // generic definition
        $(#[$attr:meta])*
        $vis:vis struct $Name:ident : <>;
    ) => {
        $(#[$attr])*
        #[must_use]
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
        $vis struct $Name<T>(T);

        impl<T: $crate::ConstInit> $crate::ConstInit for $Name<T> {
            const INIT: Self = Self(T::INIT);
        }
    };
    (%grammar $pol:tt
        // generic impls
        impl $Name:ident : <> ($($Carrier:ident : $F:literal),+ $(,)?);
        ops $ops:tt;
    ) => {
        $( $crate::__fixed!(%generic_impl $pol $Name $Carrier $F $ops); )+
    };
    (%generic_impl $pol:tt $Name:ident $Carrier:ident $F:literal ($($op:ident),* $(,)?)) => {
        $crate::__fixed!(%policy $pol
            vis[pub] name[$Name] target[$Name<$Carrier>] carrier[$Carrier] frac[$F] ops[$($op),*]);
    };
    (%grammar $pol:tt $($rest:tt)*) => {
        compile_error!(concat!("fixed!: unrecognized syntax: `", stringify!($($rest)*), "`"));
    };

    /* overflow policy normalization */

    (%policy [] $($rest:tt)*) => { $crate::__fixed!(%carrier policy[native] $($rest)*); };
    (%policy [native] $($rest:tt)*) => { $crate::__fixed!(%carrier policy[native] $($rest)*); };
    (%policy [wrapping] $($rest:tt)*) => { $crate::__fixed!(%carrier policy[wrapping] $($rest)*); };
    (%policy [saturating] $($rest:tt)*) => {
        $crate::__fixed!(%carrier policy[saturating] $($rest)*); };
    (%policy [strict] $($rest:tt)*) => { $crate::__fixed!(%carrier policy[strict] $($rest)*); };
    (%policy [$bad:ident] $($rest:tt)*) => {
        compile_error!(concat!("fixed!: unknown overflow policy `", stringify!($bad),
            "`, expected native, wrapping, saturating or strict"));
    };

    /* carrier normalization: its sign, and the next wider primitive */

    (%carrier policy$P:tt vis$vis:tt name$Name:tt target$Target:tt
        carrier[i8] $($rest:tt)*) => {
        $crate::__fixed!(%ops policy$P vis$vis name$Name target$Target
            sign[signed] carrier[i8] up[i16] $($rest)*);
    };
    (%carrier policy$P:tt vis$vis:tt name$Name:tt target$Target:tt
        carrier[i16] $($rest:tt)*) => {
        $crate::__fixed!(%ops policy$P vis$vis name$Name target$Target
            sign[signed] carrier[i16] up[i32] $($rest)*);
    };
    (%carrier policy$P:tt vis$vis:tt name$Name:tt target$Target:tt
        carrier[i32] $($rest:tt)*) => {
        $crate::__fixed!(%ops policy$P vis$vis name$Name target$Target
            sign[signed] carrier[i32] up[i64] $($rest)*);
    };
    (%carrier policy$P:tt vis$vis:tt name$Name:tt target$Target:tt
        carrier[i64] $($rest:tt)*) => {
        $crate::__fixed!(%ops policy$P vis$vis name$Name target$Target
            sign[signed] carrier[i64] up[i128] $($rest)*);
    };
    (%carrier policy$P:tt vis$vis:tt name$Name:tt target$Target:tt
        carrier[u8] $($rest:tt)*) => {
        $crate::__fixed!(%ops policy$P vis$vis name$Name target$Target
            sign[unsigned] carrier[u8] up[u16] $($rest)*);
    };
    (%carrier policy$P:tt vis$vis:tt name$Name:tt target$Target:tt
        carrier[u16] $($rest:tt)*) => {
        $crate::__fixed!(%ops policy$P vis$vis name$Name target$Target
            sign[unsigned] carrier[u16] up[u32] $($rest)*);
    };
    (%carrier policy$P:tt vis$vis:tt name$Name:tt target$Target:tt
        carrier[u32] $($rest:tt)*) => {
        $crate::__fixed!(%ops policy$P vis$vis name$Name target$Target
            sign[unsigned] carrier[u32] up[u64] $($rest)*);
    };
    (%carrier policy$P:tt vis$vis:tt name$Name:tt target$Target:tt
        carrier[u64] $($rest:tt)*) => {
        $crate::__fixed!(%ops policy$P vis$vis name$Name target$Target
            sign[unsigned] carrier[u64] up[u128] $($rest)*);
    };
    (%carrier policy$P:tt vis$vis:tt name$Name:tt target$Target:tt
        carrier[$bad:tt] $($rest:tt)*) => {
        compile_error!(concat!("fixed!: unsupported carrier `", stringify!($bad),
            "`, expected i8, i16, i32, i64, u8, u16, u32 or u64"));
    };

    /* operation-family dispatch */

    (%ops policy[$P:ident] vis[$vis:vis] name[$Name:ident] target[$Target:ty]
        sign[$S:ident] carrier[$C:ty] up[$U:ty] frac[$F:literal] ops[]) => {};
    (%ops policy[$P:ident] vis[$vis:vis] name[$Name:ident] target[$Target:ty]
        sign[$S:ident] carrier[$C:ty] up[$U:ty] frac[$F:literal]
        ops[$op:ident $(, $rest:ident)*]) => {
        $crate::__fixed!(%family $op $S policy[$P] vis[$vis] target[$Target]
            carrier[$C] up[$U] frac[$F]);
        $crate::__fixed!(%ops policy[$P] vis[$vis] name[$Name] target[$Target]
            sign[$S] carrier[$C] up[$U] frac[$F] ops[$($rest),*]);
    };
    (%family base $S:ident $($args:tt)*) => { $crate::__fixed_impl_base!(sign[$S] $($args)*); };
    (%family fmt $S:ident $($args:tt)*) => { $crate::__fixed_impl_fmt!(sign[$S] $($args)*); };
    (%family trig signed $($args:tt)*) => { $crate::__fixed_impl_trig!($($args)*); };
    (%family glsl signed $($args:tt)*) => { $crate::__fixed_impl_glsl!($($args)*); };
    (%family trig unsigned $($args:tt)*) => {
        compile_error!("fixed!: the `trig` family needs a signed carrier");
    };
    (%family glsl unsigned $($args:tt)*) => {
        compile_error!("fixed!: the `glsl` family needs a signed carrier");
    };
    (%family $bad:ident $S:ident $($args:tt)*) => {
        compile_error!(concat!("fixed!: unknown operation family `", stringify!($bad),
            "`, expected base, fmt, trig or glsl"));
    };

    /* expressions that depend on the sign of the carrier */

    (%is_negative signed $bits:expr) => { $bits < 0 };
    (%is_negative unsigned $bits:expr) => { false };
    (%abs signed $bits:expr) => { $bits.unsigned_abs() };
    (%abs unsigned $bits:expr) => { $bits };
    (%max_abs signed $C:ty) => { <$C>::MIN.unsigned_abs() };
    (%max_abs unsigned $C:ty) => { <$C>::MAX };

    /* default policy selection */

    // Calls the method of the chosen policy.
    (%default native $Self:ident :: $op:ident ($($arg:expr),*)) => { $crate::paste! {
        if cfg!(debug_assertions) { $Self::[<$op _strict>]($($arg),*) }
        else { $Self::[<$op _wrapping>]($($arg),*) }
    }};
    (%default $P:ident $Self:ident :: $op:ident ($($arg:expr),*)) => { $crate::paste! {
        $Self::[<$op _ $P>]($($arg),*)
    }};
}
#[doc(hidden)]
pub use __fixed· as __fixed;
