//
//! Defines [`RunPacer`].
//

use crate::TimeSpan;

#[doc = crate::_tags!(runtime time)]
/// Controls presentation cadence independently of simulation.
#[doc = crate::_doc_meta!{
    location("run/time", struct RunPacer),
    test_size_of2(RunPacer<u32> = {
        64: 8 align 4, 32: 8 align 4, 16a1: 8 align 1, 16a2: 8 align 2,
    }; niche !Option),
}]
/// `RunPacer` accumulates elapsed span and decides when presentation is due.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunPacer<T: TimeSpan> {
    interval: T,
    accum: T,
}

impl<T: TimeSpan> RunPacer<T> {
    /// Creates a pacer targeting a fixed presentation interval.
    ///
    /// Returns `None` if `interval` is zero.
    pub fn new(interval: T) -> Option<Self> {
        if interval.time_is_zero() {
            None
        } else {
            Some(Self { interval, accum: T::TIME_ZERO })
        }
    }

    /// Returns the fixed presentation interval.
    pub const fn interval(&self) -> T {
        self.interval
    }
    /// Returns the currently accumulated remainder.
    ///
    /// This is the elapsed span retained after prior interval consumption.
    pub const fn accum(&self) -> T {
        self.accum
    }

    /// Predicts the next presentation from the last accounted point.
    ///
    /// A backlog left by [`allow`][Self::allow] is due immediately.
    /// Returns `None` if the remaining span or point cannot be represented.
    pub fn next_deadline<P: crate::TimeAdvance<Elapsed = T>>(
        &self,
        now: P,
    ) -> Option<crate::TimeDeadline<P>> {
        if self.accum >= self.interval {
            return Some(crate::TimeDeadline::At(now));
        }
        crate::TimeDeadline::after_at(now, self.interval.time_sub_checked(self.accum)?)
    }

    /// Returns `true` if at least one presentation interval became due.
    ///
    /// This is the cheaper path. It consumes at most one interval.
    ///
    /// # Panics
    /// May panic if span arithmetic is not representable.
    pub fn allow(&mut self, dt: T) -> bool {
        self.allow_checked(dt).expect("RunPacer span arithmetic overflowed or underflowed")
    }
    /// Returns `Some(true)` if at least one presentation interval became due.
    ///
    /// This is the cheaper fallible path. It consumes at most one interval.
    pub fn allow_checked(&mut self, dt: T) -> Option<bool> {
        self.accum = self.accum.time_add_checked(dt)?;
        if self.accum >= self.interval {
            self.accum = self.accum.time_sub_checked(self.interval)?;
            Some(true)
        } else {
            Some(false)
        }
    }

    /// Returns how many whole presentation intervals became due.
    ///
    /// This is the fuller path. It repeatedly consumes intervals until the
    /// remainder is less than `interval`.
    ///
    /// # Panics
    /// May panic if span arithmetic or cycle counting is not representable.
    pub fn cycles(&mut self, dt: T) -> u64 {
        self.cycles_checked(dt).expect("RunPacer span arithmetic overflowed or underflowed")
    }
    /// Returns how many whole presentation intervals became due.
    ///
    /// This is the fuller fallible path. It repeatedly consumes intervals until
    /// the remainder is less than `interval`.
    pub fn cycles_checked(&mut self, dt: T) -> Option<u64> {
        self.accum = self.accum.time_add_checked(dt)?;
        let mut cycles = 0_u64;
        while self.accum >= self.interval {
            self.accum = self.accum.time_sub_checked(self.interval)?;
            cycles = cycles.checked_add(1)?;
        }
        Some(cycles)
    }
}

#[cfg(test)]
#[test]
fn presentation_deadline_keeps_phase() {
    use crate::TimeDeadline::At;
    let mut pacer = RunPacer::new(16_u64).unwrap();
    assert!(pacer.allow(37));
    assert_eq!(pacer.next_deadline(37_u64), Some(At(37)));
    assert_eq!(pacer.cycles(0), 1);
    assert_eq!(pacer.next_deadline(37_u64), Some(At(48)));
    assert_eq!(pacer.next_deadline(u64::MAX), None);
}
