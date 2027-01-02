//
//! Defines [`TimeUnixI64`], [`TimeUnixU32`].
//
// Unix epoch = days since 1970/01/01 * 86400 + seconds since midnight.
//
// # LINKS
// - https://en.wikipedia.org/wiki/Unix_time
// - https://doc.rust-lang.org/std/time/struct.SystemTime.html
// - https://www.gnu.org/software/libc/manual/html_node/Getting-the-Time.html
// - https://www.gnu.org/software/libc/manual/html_node/Time-Functions-Example.html
//

use crate::{Debug, Display, FmtResult, Formatter};
use crate::{Gregorian, TimeSplit, TimeSplitYearSec, TryFromIntError};

#[doc = crate::_tags!(time)]
/// 64-bit Unix time, supporting negative values.
#[doc = crate::_doc_meta!{
    location("phys/time", struct TimeUnixI64),
    test_size_of2(TimeUnixI64 = {
        64: 8 align 8, 32: 8 align 8, 32a4: 8 align 4, 16a1: 8 align 1, 16a2: 8 align 2,
    }; niche !Option),
}]
/// Stores the number of seconds relative to the Unix Epoch (`1970-01-01 00:00:00 UTC`).
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimeUnixI64 {
    /// The number of seconds relative the Unix Epoch.
    pub seconds: i64,
}

#[doc = crate::_tags!(time)]
/// 32-bit Unix time, supporting only non-negative values.
#[doc = crate::_doc_meta!{
    location("phys/time", struct TimeUnixU32),
    test_size_of2(TimeUnixU32 = {
        64: 4 align 4, 32: 4 align 4, 16a1: 4 align 1, 16a2: 4 align 2,
    }; niche !Option),
}]
/// Stores the number of seconds since the Unix Epoch (`1970-01-01 00:00:00 UTC`).
///
/// It can represent time from `1970-01-01_00:00:00` to `2106-02-07_06:28:15`.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct TimeUnixU32 {
    /// The number of seconds since the Unix Epoch.
    pub seconds: u32,
}

impl TimeUnixI64 {
    /// Returns a new `TimeUnixI64` from the given amount of seconds.
    ///
    /// # Examples
    /// ```
    /// use devela::TimeUnixI64;
    ///
    /// assert_eq!["1970-01-01_00:00:01", TimeUnixI64::new(1).to_string()];
    /// assert_eq!["1969-12-31_23:59:59", TimeUnixI64::new(-1).to_string()];
    /// assert_eq!["2038-01-19_03:14:07", TimeUnixI64::new(i32::MAX as i64).to_string()];
    /// assert_eq!["2106-02-07_06:28:15", TimeUnixI64::new(u32::MAX as i64).to_string()];
    /// assert_eq!["1833-11-24_17:31:45", TimeUnixI64::new(u32::MAX as i64 * -1).to_string()];
    /// ```
    pub const fn new(seconds: i64) -> Self {
        Self { seconds }
    }

    /// Returns a new `TimeUnixI64` anchored to the current second.
    #[cfg(feature = "std")]
    // all(not(feature = "std"), feature = "unsafe", feature = "libc")
    #[cfg_attr(nightly_doc, doc(cfg(feature = "std")))]
    // all(feature = "no_std", feature = "unsafe", feature = "libc")
    pub fn now() -> Self {
        Self { seconds: Self::unix_time_64() }
    }

    /// Splits Unix time into proleptic Gregorian UTC components `{ y, mo, d, h, m, s }`.
    ///
    /// # Examples
    /// ```
    /// use devela::TimeUnixI64;
    ///
    /// assert_eq![(1970, 1, 1, 0, 0, 1), TimeUnixI64::new(1).split().to_tuple_y_s().unwrap()];
    /// assert_eq![(1969, 12, 31, 23, 59, 59),
    ///     TimeUnixI64::new(-1).split().to_tuple_y_s().unwrap()];
    /// ```
    // 104b
    #[must_use]
    pub const fn split(&self) -> TimeSplitYearSec<i64, u8, u8, u8, u8, u8> {
        split_unix_seconds(self.seconds)
    }
}

// private methods
impl TimeUnixI64 {
    /// Returns the number of seconds since `1970-01-01 00:00:00 UTC`.
    #[cfg(feature = "std")]
    fn unix_time_64() -> i64 {
        use crate::SystemTime;
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            .min(i64::MAX as u64) as i64
    }

    // /// Returns the number of seconds since 1970-01-01 00:00:00 UTC.
    // ///
    // /// Because of `u32` this will only work until `06:28:15 UTC on 07 February 2106`.
    // #[cfg(all(not(feature = "std"), feature = "unsafe", feature = "libc"))]
    // fn unix_time_64() -> i64 {
    //     // https://docs.rs/libc/latest/libc/fn.time.html
    //     #[allow(clippy::unnecessary_cast)] // could be i32 in other platforms?
    //     // SAFETY: safe since we pass a null pointer and do not dereference anything.
    //     unsafe {
    //         Libc::time(Ptr::null_mut()) as i64
    //     }
    // }
}

impl TimeUnixU32 {
    /// Returns a new `TimeUnixU32` from the given amount of seconds.
    ///
    /// # Examples
    /// ```
    /// use devela::TimeUnixU32;
    ///
    /// assert_eq!["1970-01-01_00:00:00", TimeUnixU32::new(0).to_string()];
    /// assert_eq!["2106-02-07_06:28:15", TimeUnixU32::new(u32::MAX).to_string()];
    /// ```
    pub const fn new(seconds: u32) -> Self {
        Self { seconds }
    }

    /// Returns a new `TimeUnixU32` anchored to the current second.
    #[cfg(feature = "std")]
    // all(not(feature = "std"), feature = "unsafe", feature = "libc")
    #[cfg_attr(nightly_doc, doc(cfg(feature = "std")))]
    // all(feature = "no_std", feature = "unsafe", feature = "libc")
    pub fn now() -> Self {
        Self { seconds: Self::unix_time_32() }
    }

    /// Splits Unix time into proleptic Gregorian UTC components `{ y, mo, d, h, m, s }`.
    ///
    /// # Examples
    /// ```
    /// use devela::TimeUnixU32;
    ///
    /// assert_eq![(1970, 1, 1, 0, 0, 1), TimeUnixU32::new(1).split().to_tuple_y_s().unwrap()];
    /// assert_eq![(2038, 1, 19, 3, 14, 7),
    ///     TimeUnixU32::new(i32::MAX as u32).split().to_tuple_y_s().unwrap()];
    /// ```
    // 56b
    pub const fn split(&self) -> TimeSplitYearSec<u16, u8, u8, u8, u8, u8> {
        let TimeSplit { y, mo, d, h, m, s, .. } = split_unix_seconds(self.seconds as i64);
        TimeSplit::new_year_sec(y as u16, mo, d, h, m, s)
    }
}

// private methods
impl TimeUnixU32 {
    /// Returns the number of seconds since `1970-01-01 00:00:00 UTC`.
    ///
    /// Because of `u32` this will only work until `06:28:15 UTC on 07 February 2106`.
    #[cfg(feature = "std")]
    fn unix_time_32() -> u32 {
        use crate::SystemTime;
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs()
            .min(u32::MAX as u64) as u32
    }

    // /// Returns the number of seconds since 1970-01-01 00:00:00 UTC.
    // ///
    // /// Because of `u32` this will only work until `06:28:15 UTC on 07 February 2106`.
    // #[cfg(all(not(feature = "std"), feature = "unsafe", feature = "libc"))]
    // fn unix_time_32() -> u32 {
    //     // SAFETY: safe since we pass a null pointer and do not dereference anything.
    //     unsafe { libc::time(core::ptr::null_mut()).clamp(0, u32::MAX as i64) as u32 }
    // }
}

/* private functions */

/// Decomposes signed Unix seconds into Gregorian date and time components.
const fn split_unix_seconds(seconds: i64) -> TimeSplitYearSec<i64, u8, u8, u8, u8, u8> {
    let days = seconds.div_euclid(86_400);
    let sod = seconds.rem_euclid(86_400);
    let (y, mo, d) = Gregorian::civil_from_days(days);
    TimeSplit::new_year_sec(y, mo, d, (sod / 3600) as u8, (sod / 60 % 60) as u8, (sod % 60) as u8)
}

/* impl traits */

impl Display for TimeUnixI64 {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let TimeSplit { y, mo, d, h, m, s, .. } = self.split();
        write![f, "{y:04}-{mo:02}-{d:02}_{h:02}:{m:02}:{s:02}"]
    }
}
impl Debug for TimeUnixI64 {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let TimeSplit { y, mo, d, h, m, s, .. } = self.split();
        write![f, "TimeUnixI64 {{ {y:04}-{mo:02}-{d:02}_{h:02}:{m:02}:{s:02} }}"]
    }
}
impl Display for TimeUnixU32 {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let TimeSplit { y, mo, d, h, m, s, .. } = self.split();
        write![f, "{y:04}-{mo:02}-{d:02}_{h:02}:{m:02}:{s:02}"]
    }
}
impl Debug for TimeUnixU32 {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let TimeSplit { y, mo, d, h, m, s, .. } = self.split();
        write![f, "TimeUnixU32 {{ {y:04}-{mo:02}-{d:02}_{h:02}:{m:02}:{s:02} }}"]
    }
}

impl From<TimeUnixU32> for TimeUnixI64 {
    fn from(ut: TimeUnixU32) -> TimeUnixI64 {
        TimeUnixI64 { seconds: ut.seconds.into() }
    }
}
impl TryFrom<TimeUnixI64> for TimeUnixU32 {
    type Error = TryFromIntError;

    fn try_from(ut: TimeUnixI64) -> Result<TimeUnixU32, Self::Error> {
        Ok(TimeUnixU32 { seconds: u32::try_from(ut.seconds)? })
    }
}

#[cfg(feature = "std")]
mod std_impls {
    use crate::{Cast, MismatchedCapacity, TimeUnixU32};
    use crate::{SystemTime, SystemTimeError, TimeUnixI64};

    impl TryFrom<SystemTime> for TimeUnixI64 {
        type Error = SystemTimeError;

        fn try_from(time: SystemTime) -> Result<Self, Self::Error> {
            let duration = time.duration_since(SystemTime::UNIX_EPOCH)?;
            Ok(TimeUnixI64 {
                seconds: duration.as_secs() as i64, // Assuming the range is acceptable for i64
            })
        }
    }

    impl TryFrom<SystemTime> for TimeUnixU32 {
        type Error = crate::TimeError;

        fn try_from(time: SystemTime) -> Result<Self, Self::Error> {
            let since = time.duration_since(SystemTime::UNIX_EPOCH)?;
            let seconds = u32::try_from(since.as_secs()).map_err(|_| {
                MismatchedCapacity::too_large_try(
                    Cast(since.as_secs()).checked_cast_to_usize(),
                    u32::MAX as usize,
                )
            })?;
            Ok(TimeUnixU32 { seconds })
        }
    }

    // impl From<SystemTime> for TimeUnixI64 {
    //     fn from(time: SystemTime) -> Self {
    //         match time.duration_since(SystemTime::UNIX_EPOCH) {
    //             Ok(duration) => TimeUnixI64 { seconds: duration.as_secs() as i64 },
    //             Err(e) => TimeUnixI64 { seconds: -(e.duration().as_secs() as i64) },
    //         }
    //     }
    // }
    // impl From<SystemTime> for TimeUnixU32 {
    //     fn from(time: SystemTime) -> Self {
    //         let duration = time.duration_since(SystemTime::UNIX_EPOCH)
    //             .expect("Time is before Unix epoch, which is unsupported for `TimeUnixU32`.");
    //         TimeUnixU32 {
    //             seconds: duration.as_secs() as u32, // Safe cast, as u32 covers the valid range for TimeUnixU32
    //         }
    //     }
    // }
}

// Implements From<primitive> for TimeUnix*
macro_rules! _phys_time_unix_impl_from_prim {
    // for many
    ($ut:ty, $($prim:ty),+) => { $( _phys_time_unix_impl_from_prim![% $ut, $prim]; )+ };
    (% $ut:ty, $prim:ty) => {
        impl From<$prim> for $ut {
            fn from(seconds: $prim) -> $ut {
                Self { seconds: seconds.into() }
            }
        }
    };
}
_phys_time_unix_impl_from_prim![TimeUnixI64, i64, i32, i16, i8, u32, u16, u8];
_phys_time_unix_impl_from_prim![TimeUnixU32, u32, u16, u8];

// Implements TryFrom<primitive> for TimeUnix*
macro_rules! _phys_time_unix_impl_try_from_prim {
    ($ut:ty, $($prim:ty),+) => { $( _phys_time_unix_impl_try_from_prim![% $ut, $prim]; )+ };
    (% $ut:ty, $prim:ty) => {
        impl TryFrom<$prim> for $ut {
            type Error = TryFromIntError;
            fn try_from(seconds: $prim) -> Result<$ut, Self::Error> {
                Ok(Self { seconds: seconds.try_into()? })
            }
        }
    };
}
_phys_time_unix_impl_try_from_prim![TimeUnixI64, u64, u128, usize, i128, isize];
_phys_time_unix_impl_try_from_prim![TimeUnixU32, u64, u128, usize, i8, i16, i32, i64, i128, isize];

#[cfg(test)]
mod _test {
    use super::*;

    #[test]
    fn unix_split() {
        let cases = [
            // Epoch boundaries.
            (-86_401, (1969, 12, 30, 23, 59, 59)),
            (-86_400, (1969, 12, 31, 0, 0, 0)),
            (-60, (1969, 12, 31, 23, 59, 0)),
            (-1, (1969, 12, 31, 23, 59, 59)),
            (0, (1970, 1, 1, 0, 0, 0)),
            (1, (1970, 1, 1, 0, 0, 1)),
            (86_400, (1970, 1, 2, 0, 0, 0)),
            // Leap-year boundaries.
            (68_169_600, (1972, 2, 29, 0, 0, 0)),
            (68_256_000, (1972, 3, 1, 0, 0, 0)),
            (94_694_400, (1973, 1, 1, 0, 0, 0)),
            // Gregorian century boundaries.
            (-2_203_891_200, (1900, 3, 1, 0, 0, 0)),
            (951_782_400, (2000, 2, 29, 0, 0, 0)),
            (4_107_542_400, (2100, 3, 1, 0, 0, 0)),
            // Representation boundaries.
            (i32::MAX as i64, (2038, 1, 19, 3, 14, 7)),
            (u32::MAX as i64, (2106, 2, 7, 6, 28, 15)),
            (253_402_300_799, (9999, 12, 31, 23, 59, 59)),
        ];

        for (seconds, expected) in cases {
            assert_eq!(
                TimeUnixI64::new(seconds).split().to_tuple_y_s(),
                Some(expected),
                "Unix timestamp: {seconds}",
            );

            if let Ok(seconds) = u32::try_from(seconds) {
                let (y, mo, d, h, m, s) = expected;
                assert_eq!(
                    TimeUnixU32::new(seconds).split().to_tuple_y_s(),
                    Some((y as u16, mo, d, h, m, s)),
                );
            }
        }
    }

    #[test]
    fn unix_split_extremes() {
        for seconds in [i64::MIN, i64::MAX] {
            let t = TimeUnixI64::new(seconds).split();

            assert!((1..=12).contains(&t.mo));
            assert!((1..=31).contains(&t.d));
            assert!(t.h < 24);
            assert!(t.m < 60);
            assert!(t.s < 60);
        }
    }
}
