//
//! Defines [`__FixedMath`], [`__fixed!`].
//

use crate::{__LaneMath, PhantomData};

#[doc(hidden)]
/// Const `f64` functions that build the tables of [`fixed!`][crate::fixed] at compile time.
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
