//
//! fns to cast between primitives in a checked manner.
//
// TOC
// - impl_cast!

use crate::{
    Cast, Overflow,
    Sign::{Negative, Positive},
    is, isize_down, isize_up, usize_down, usize_up,
};

/// Implements the public casting methods for the [`Cast`] namespace.
///
/// `$f`: the type to cast from
/// `$t`: the type to cast to
/// `$checked`, `$saturating`, `$wrapping`: the names of the methods
//
// The same bodies work for every pair of types, and any pointer width,
// since the bounds that `$f` can't reach become its own `MIN` or `MAX`.
// They are known at compile time, so the unneeded comparisons get optimized out.
macro_rules! impl_cast {
    ([$($f:ident),+ $(,)?] $to:tt) => { $( impl_cast![@$f $to]; )+ };
    (@$f:ident { $($t:ident: $checked:ident, $saturating:ident, $wrapping:ident;)+ }) => {
        /// Checked casts and saturating casts.
        ///
        /// # Errors
        /// Checked methods will return [`Overflow`] if `self` can't fit in the returned type.
        impl Cast<$f> {
            // Returns the bounds of the type to cast to, limited to the range of `$f`.
            #[inline(always)]
            const fn bounds_within(min: i128, max: u128) -> ($f, $f) {
                (
                    is![min > <$f>::MIN as i128, min as $f, <$f>::MIN],
                    is![max < <$f>::MAX as u128, max as $f, <$f>::MAX],
                )
            }
            $(
            #[doc = concat!("Casts from `", stringify!($f), "` to `", stringify!($t),
                "` with range check.")]
            #[inline]
            pub const fn $checked(self) -> Result<$t, Overflow> {
                let (min, max) = Self::bounds_within(<$t>::MIN as i128, <$t>::MAX as u128);
                if self.0 < min {
                    Err(Overflow(Some(Negative)))
                } else if self.0 > max {
                    Err(Overflow(Some(Positive)))
                } else {
                    Ok(self.0 as $t)
                }
            }
            )+
            $(
            #[must_use]
            #[doc = concat!("Casts from `", stringify!($f), "` to `", stringify!($t),
                "` clamping at the numeric bounds.")]
            #[inline]
            pub const fn $saturating(self) -> $t {
                let (min, max) = Self::bounds_within(<$t>::MIN as i128, <$t>::MAX as u128);
                if self.0 < min {
                    <$t>::MIN
                } else if self.0 > max {
                    <$t>::MAX
                } else {
                    self.0 as $t
                }
            }
            )+
            $(
            #[must_use]
            #[doc = concat!("Casts from `", stringify!($f), "` to `", stringify!($t),
                "` wrapping at the numeric bounds.")]
            pub const fn $wrapping(self) -> $t {
                self.0 as $t
            }
            )+
        }
    };
}
#[rustfmt::skip]
impl_cast![[u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize] {
    u8: checked_cast_to_u8, saturating_cast_to_u8, wrapping_cast_to_u8;
    u16: checked_cast_to_u16, saturating_cast_to_u16, wrapping_cast_to_u16;
    u32: checked_cast_to_u32, saturating_cast_to_u32, wrapping_cast_to_u32;
    u64: checked_cast_to_u64, saturating_cast_to_u64, wrapping_cast_to_u64;
    u128: checked_cast_to_u128, saturating_cast_to_u128, wrapping_cast_to_u128;
    usize: checked_cast_to_usize, saturating_cast_to_usize, wrapping_cast_to_usize;
    usize_up: checked_cast_to_usize_up, saturating_cast_to_usize_up, wrapping_cast_to_usize_up;
    usize_down:
        checked_cast_to_usize_down, saturating_cast_to_usize_down, wrapping_cast_to_usize_down;
    //
    i8: checked_cast_to_i8, saturating_cast_to_i8, wrapping_cast_to_i8;
    i16: checked_cast_to_i16, saturating_cast_to_i16, wrapping_cast_to_i16;
    i32: checked_cast_to_i32, saturating_cast_to_i32, wrapping_cast_to_i32;
    i64: checked_cast_to_i64, saturating_cast_to_i64, wrapping_cast_to_i64;
    i128: checked_cast_to_i128, saturating_cast_to_i128, wrapping_cast_to_i128;
    isize: checked_cast_to_isize, saturating_cast_to_isize, wrapping_cast_to_isize;
    isize_up: checked_cast_to_isize_up, saturating_cast_to_isize_up, wrapping_cast_to_isize_up;
    isize_down:
        checked_cast_to_isize_down, saturating_cast_to_isize_down, wrapping_cast_to_isize_down;
}];
