//
//! Defines [`TimePoint`] and [`TimeAdvance`].
//

#[cfg(doc)]
use crate::TimeSource;
use crate::{Duration, Ordering, TimeSpan};

#[doc = crate::_tags!(time)]
/// A comparable representation of a point on a time-like timeline.
#[doc = crate::_doc_meta!{
    location("phys/time/source", trait TimePoint),
}]
/// `TimePoint` defines ordering and forward elapsed-difference semantics
/// for a concrete timestamp representation.
///
/// A time point answers **where** on a timeline a value lies.
/// The associated [`Elapsed`][Self::Elapsed] type answers **how much time**
/// lies between two points, and must implement [`TimeSpan`].
///
/// The point type itself does not define the source, origin, or sampling policy.
/// Those belong to the [`TimeSource`] that produces or interprets it.
///
/// ## Semantics
/// - `TimePoint` represents timeline position.
/// - [`TimeSpan`] represents elapsed or interval-like quantity.
/// - [`TimeSource`] represents sampling and projection.
///
/// `time_elapsed_checked(later, earlier)` models a **forward** elapsed difference,
/// not a signed directional difference. The most common failure case is `later < earlier`.
pub trait TimePoint: Copy {
    /// The elapsed-difference type between two time points.
    type Elapsed: TimeSpan;

    /// Compares two time points on the same timeline.
    fn time_cmp(a: Self, b: Self) -> Ordering;

    /// Returns the forward elapsed difference from `earlier` to `later`,
    /// or `None` if it is not valid or not representable.
    fn time_elapsed_checked(later: Self, earlier: Self) -> Option<Self::Elapsed>;

    /* provided */

    /// Returns the forward elapsed difference from `earlier` to `later`.
    ///
    /// # Panics
    /// May panic if `time_elapsed_checked(later, earlier)` would return `None`.
    fn time_elapsed(later: Self, earlier: Self) -> Self::Elapsed {
        match Self::time_elapsed_checked(later, earlier) {
            Some(delta) => delta,
            None => panic!("invalid forward time delta"),
        }
    }
}

#[doc = crate::_tags!(time)]
/// A point that can advance by a representable forward span.
#[doc = crate::_doc_meta!{location("phys/time/source", trait TimeAdvance)}]
///
/// For a successful advance from `a` to `b`, `time_elapsed_checked(b, a)`
/// must recover the span. Reject negative spans, overflow and wraparound.
/// Comparing and measuring points alone only requires [`TimePoint`].
pub trait TimeAdvance: TimePoint {
    /// Returns the later point, or `None` if the advance is invalid.
    fn time_advance_checked(self, elapsed: Self::Elapsed) -> Option<Self>;
}

impl TimeAdvance for u32 {
    fn time_advance_checked(self, elapsed: u32) -> Option<Self> {
        self.checked_add(elapsed)
    }
}
impl TimeAdvance for u64 {
    fn time_advance_checked(self, elapsed: u64) -> Option<Self> {
        self.checked_add(elapsed)
    }
}
impl TimeAdvance for Duration {
    fn time_advance_checked(self, elapsed: Duration) -> Option<Self> {
        self.checked_add(elapsed)
    }
}

impl TimePoint for u32 {
    type Elapsed = u32;
    fn time_cmp(a: Self, b: Self) -> Ordering {
        a.cmp(&b)
    }
    fn time_elapsed_checked(later: Self, earlier: Self) -> Option<Self::Elapsed> {
        later.checked_sub(earlier)
    }
    fn time_elapsed(later: Self, earlier: Self) -> Self::Elapsed {
        later - earlier
    }
}
impl TimePoint for u64 {
    type Elapsed = u64;
    fn time_cmp(a: Self, b: Self) -> Ordering {
        a.cmp(&b)
    }
    fn time_elapsed_checked(later: Self, earlier: Self) -> Option<Self::Elapsed> {
        later.checked_sub(earlier)
    }
    fn time_elapsed(later: Self, earlier: Self) -> Self::Elapsed {
        later - earlier
    }
}

impl TimePoint for Duration {
    type Elapsed = Duration;
    fn time_cmp(a: Self, b: Self) -> Ordering {
        a.cmp(&b)
    }
    fn time_elapsed_checked(later: Self, earlier: Self) -> Option<Self::Elapsed> {
        later.checked_sub(earlier)
    }
    fn time_elapsed(later: Self, earlier: Self) -> Self::Elapsed {
        later - earlier
    }
}

#[rustfmt::skip]
#[cfg(feature = "std")]
#[cfg_attr(nightly_doc, doc(cfg(feature = "std")))]
mod impl_std {
    use crate::{SystemInstant, SystemTime};
    use super::*;

    impl TimeAdvance for SystemTime {
        fn time_advance_checked(self, elapsed: Duration) -> Option<Self> { self.checked_add(elapsed) }
    }
    impl TimeAdvance for SystemInstant {
        fn time_advance_checked(self, elapsed: Duration) -> Option<Self> { self.checked_add(elapsed) }
    }

    impl TimePoint for SystemTime {
        type Elapsed = Duration;
        fn time_cmp(a: Self, b: Self) -> Ordering {
            a.cmp(&b)
        }
        fn time_elapsed_checked(later: Self, earlier: Self) -> Option<Self::Elapsed> {
            later.duration_since(earlier).ok()
        }
        fn time_elapsed(later: Self, earlier: Self) -> Self::Elapsed {
            later.duration_since(earlier).expect("backwards system time")
        }
    }
    impl TimePoint for SystemInstant {
        type Elapsed = Duration;
        fn time_cmp(a: Self, b: Self) -> Ordering {
            a.cmp(&b)
        }
        fn time_elapsed_checked(later: Self, earlier: Self) -> Option<Self::Elapsed> {
            later.checked_duration_since(earlier)
        }
        fn time_elapsed(later: Self, earlier: Self) -> Self::Elapsed {
            later.duration_since(earlier)
        }
    }
}
