//
//! Defines [`TimeDeadline`].
//

use crate::{TimePoint, TimeSource, TimeSourceCfg, TimeSpan};

#[doc = crate::_tags!(time)]
/// The next point at which a timeline needs attention.
#[doc = crate::_doc_meta!{
    location("phys/time", enum TimeDeadline),
}]
/// Combine independent requests with [`earliest`][Self::earliest].
/// Use points from one timeline, including the same origin and scale.
/// A numeric representation alone cannot enforce this. For real waits,
/// use a monotonic source. A simulated host can supply its own point.
///
/// ```
/// use devela::TimeDeadline::{At, Never};
/// let next = Never.earliest(At(350_u32)).earliest(At(200));
/// assert_eq!(next.remaining_at(180), Some(20));
/// assert!(next.is_due_at(200));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[must_use]
pub enum TimeDeadline<P> {
    /// No time-driven wakeup is requested.
    Never,
    /// Due at this point and thereafter.
    At(P),
}

impl<P> Default for TimeDeadline<P> {
    fn default() -> Self { Self::Never }
}

impl<P: TimePoint> TimeDeadline<P> {
    /// Returns the earlier request. `Never` is the identity.
    pub fn earliest(self, other: Self) -> Self {
        match (self, other) {
            (Self::Never, d) | (d, Self::Never) => d,
            (Self::At(a), Self::At(b)) if P::time_cmp(a, b).is_gt() => other,
            _ => self,
        }
    }

    /// Whether the deadline has been reached at the supplied point.
    pub fn is_due_at(self, now: P) -> bool {
        matches!(self, Self::At(p) if !P::time_cmp(p, now).is_gt())
    }

    /// Returns zero when due and `None` only for `Never`.
    ///
    /// # Panics
    /// May panic if the forward span is unrepresentable, as in [`TimePoint::time_elapsed`].
    pub fn remaining_at(self, now: P) -> Option<P::Elapsed> {
        match self {
            Self::Never => None,
            Self::At(p) if P::time_cmp(p, now).is_gt() => Some(P::time_elapsed(p, now)),
            Self::At(_) => Some(P::Elapsed::TIME_ZERO),
        }
    }

    /// Samples the chosen source once for a finite deadline.
    ///
    /// # Panics
    /// As in [`remaining_at`][Self::remaining_at].
    pub fn remaining<S: TimeSource<P>>(self) -> Option<P::Elapsed> {
        self.remaining_with::<S>(())
    }

    /// Samples a configured timeline once for a finite deadline.
    ///
    /// # Panics
    /// As in [`remaining_at`][Self::remaining_at].
    pub fn remaining_with<S: TimeSourceCfg<P>>(self, cfg: S::Config) -> Option<P::Elapsed> {
        match self {
            Self::Never => None,
            Self::At(_) => self.remaining_at(S::time_now(cfg)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TimeDeadline::{At, Never};

    #[cfg(target_has_atomic = "64")]
    #[test]
    fn configured_deadline() {
        use crate::{TimeFake, TimeFakeRef};
        let clock = TimeFake::new_millis(650);
        let d = At(1000_u64);
        assert_eq!(d.remaining_with::<TimeFakeRef>(clock.view()), Some(350));
        clock.advance_millis(351);
        assert_eq!(d.remaining_with::<TimeFakeRef>(clock.view()), Some(0));
    }

    #[test]
    fn combine_and_expire() {
        let d = At(12_u64);
        assert_eq!(d.earliest(Never), Never.earliest(d));
        assert_eq!(d.earliest(At(15)), d);
        assert_eq!(At(15).earliest(d), d);
        assert_eq!(Never.remaining_at(2_u32), None);
        assert!(!Never.is_due_at(u64::MAX));
        assert_eq!(d.remaining_at(10), Some(2));
        assert_eq!(d.remaining_at(12), Some(0));
        assert_eq!(d.remaining_at(13), Some(0));
        assert!(d.is_due_at(12));
    }
}
