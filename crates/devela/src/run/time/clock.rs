//
//! Defines [`RunClock`].
//

#[doc = crate::_tags!(runtime time)]
/// Advances simulation time in fixed steps, apart from presentation.
#[doc = crate::_doc_meta!{
    location("run/time", struct RunClock),
    test_size_of2(RunClock = {
        64: 48 align 8, 32: 48 align 8, 32a4: 48 align 4, 16a1: 45 align 1, 16a2: 46 align 2,
    }; niche Option),
}]
/// `RunClock` turns elapsed time into a whole number of fixed simulation steps,
/// and keeps what is left as a fraction for drawing between them.
///
/// Elapsed time comes from whatever the host samples, as a plain `u64` count
/// in a unit of its choosing (nanoseconds, microseconds…). The step is in the same unit.
///
/// On top of that it offers what a live simulation needs:
/// - a speed, as an exact ratio (`1/1`, `4/1`, `1/2`), with no drift;
/// - pause, while still running requested steps;
/// - requested steps, for single-stepping and deterministic fast-forward;
/// - a limit of steps per advance, so a slow frame can't snowball.
///   Time beyond the limit is dropped and counted; requested steps are never
///   dropped, only deferred to later advances.
///
/// It doesn't read the run phase, sample a clock, or call the simulation:
/// the host asks how many steps to run, runs them, and draws with [`alpha`][Self::alpha].
/// Presentation cadence is a separate concern (see `RunPacer`).
///
/// # Example
/// ```
/// # #[cfg(feature = "run")] {
/// use devela::RunClock;
///
/// // 60 steps per second, elapsed time in microseconds.
/// let mut clock = RunClock::new(16_667).unwrap();
///
/// // A slow frame: two steps to run, and 40% of the way into the next one.
/// assert_eq!(clock.advance(40_000), 2);
/// assert_eq!(clock.remainder(), 6_666);
///
/// // Four times faster.
/// clock.set_speed(4, 1);
/// assert_eq!(clock.advance(16_667), 4);
///
/// // Paused, then one step at a time.
/// clock.pause();
/// assert_eq!(clock.advance(1_000_000), 0);
/// clock.request_step();
/// assert_eq!(clock.advance(1_000_000), 1);
/// # }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RunClock {
    step: u64,
    accum: u64,
    dropped: u64,
    num: u32,
    den: u32,
    rem: u32,
    max: u32,
    pending: u32,
    paused: bool,
}

impl RunClock {
    /// The default limit of steps per advance.
    pub const DEFAULT_MAX_STEPS: u32 = 8;

    /// Creates a clock with a fixed `step` span, at normal speed.
    ///
    /// Returns `None` if `step` is zero.
    pub const fn new(step: u64) -> Option<Self> {
        if step == 0 {
            return None;
        }
        Some(Self {
            step,
            accum: 0,
            dropped: 0,
            num: 1,
            den: 1,
            rem: 0,
            max: Self::DEFAULT_MAX_STEPS,
            pending: 0,
            paused: false,
        })
    }

    /// Returns the clock with the given limit of steps per advance (at least 1).
    #[must_use]
    pub const fn with_max_steps(mut self, max: u32) -> Self {
        self.set_max_steps(max);
        self
    }

    /* advance */

    /// Takes `dt` of elapsed time and returns how many steps to run now.
    ///
    /// Scaled time accumulates and each whole step is consumed.
    /// Requested steps run too, even while paused.
    ///
    /// At most [`max_steps`][Self::max_steps] are returned. Time steps beyond the limit
    /// are dropped and counted in [`dropped`][Self::dropped]; requested steps wait
    /// for the next advance.
    pub const fn advance(&mut self, dt: u64) -> u32 {
        if !self.paused {
            self.accumulate(dt);
        }
        let avail = self.accum / self.step;
        let timed = if avail > self.max as u64 {
            self.dropped = self.dropped.saturating_add(avail - self.max as u64);
            self.accum %= self.step;
            self.max
        } else {
            self.accum -= avail * self.step;
            avail as u32
        };
        let room = self.max - timed;
        let requested = if self.pending < room { self.pending } else { room };
        self.pending -= requested;
        timed + requested
    }

    /// Predicts the first host point that will produce a step, without advancing.
    ///
    /// Pass the point through which elapsed time has already been accounted.
    /// Requests are due immediately. A paused or frozen clock without requests
    /// returns `Some(Never)`. Only an unrepresentable point returns `None`.
    ///
    /// ```
    /// use devela::{RunClock, RunPacer, TimeDeadline::At};
    /// let mut motion = RunClock::new(20).unwrap();
    /// let mut draw = RunPacer::new(16_u64).unwrap();
    /// // Both have accounted for the first 10 milliseconds.
    /// let now = 10_u64;
    /// motion.advance(now);
    /// draw.cycles(now);
    /// let step = motion.next_deadline(now).unwrap();
    /// let frame = draw.next_deadline(now).unwrap();
    /// assert_eq!(frame.earliest(step), At(16));
    /// // At 16 ms draw with alpha() = 0.8. The next simulation step stays at 20.
    /// assert_eq!(motion.advance(6), 0);
    /// assert_eq!(motion.next_deadline(16), Some(At(20)));
    /// ```
    #[cfg(feature = "time")]
    pub const fn next_deadline(&self, now: u64) -> Option<crate::TimeDeadline<u64>> {
        use crate::TimeDeadline::{At, Never};
        if self.pending != 0 {
            return Some(At(now));
        }
        if self.paused || self.num == 0 {
            return Some(Never);
        }
        // Invert accumulate(), including the fractional carry. Round up once.
        let need = (self.step - self.accum) as u128 * self.den as u128 - self.rem as u128;
        let dt = need.div_ceil(self.num as u128);
        if dt > (u64::MAX - now) as u128 { None } else { Some(At(now + dt as u64)) }
    }

    /// Adds `dt` scaled by the speed, carrying the remainder of the division.
    const fn accumulate(&mut self, dt: u64) {
        let total = dt as u128 * self.num as u128 + self.rem as u128;
        let den = self.den as u128;
        self.rem = (total % den) as u32;
        let add = total / den;
        let add = if add > u64::MAX as u128 { u64::MAX } else { add as u64 };
        self.accum = self.accum.saturating_add(add);
    }

    /// Returns how far the remainder is into the next step, from `0.0` up to `1.0`.
    ///
    /// Draw the simulation this fraction of the way from its previous state to its
    /// current one, so motion stays smooth at any step and any speed.
    /// With integers, use [`remainder`][Self::remainder] over [`step`][Self::step].
    #[must_use]
    pub const fn alpha(&self) -> f32 {
        self.accum as f32 / self.step as f32
    }

    /* requests */

    /// Requests one step, run at the next advance even while paused.
    pub const fn request_step(&mut self) {
        self.request_steps(1);
    }
    /// Requests `n` more steps, run at most [`max_steps`][Self::max_steps] per advance.
    ///
    /// This is a deterministic fast-forward: the same steps, spread over advances.
    pub const fn request_steps(&mut self, n: u32) {
        self.pending = self.pending.saturating_add(n);
    }
    /// Cancels the requested steps not yet run.
    pub const fn clear_requests(&mut self) {
        self.pending = 0;
    }

    /* pause, speed, limit */

    /// Stops accumulating elapsed time. Requested steps still run.
    pub const fn pause(&mut self) {
        self.paused = true;
    }
    /// Accumulates elapsed time again.
    pub const fn resume(&mut self) {
        self.paused = false;
    }
    /// Returns `true` if the clock is paused.
    #[must_use]
    pub const fn is_paused(&self) -> bool {
        self.paused
    }

    /// Sets the speed as the ratio `num / den` of simulated to elapsed time.
    ///
    /// `0/1` freezes time without pausing. Discards the scaling remainder,
    /// less than one unit. Returns `false`, changing nothing, if `den` is zero.
    pub const fn set_speed(&mut self, num: u32, den: u32) -> bool {
        if den == 0 {
            return false;
        }
        self.num = num;
        self.den = den;
        self.rem = 0;
        true
    }
    /// Returns the speed as a `(num, den)` ratio.
    #[must_use]
    pub const fn speed(&self) -> (u32, u32) {
        (self.num, self.den)
    }

    /// Sets the limit of steps per advance (at least 1).
    pub const fn set_max_steps(&mut self, max: u32) {
        self.max = if max == 0 { 1 } else { max };
    }
    /// Returns the limit of steps per advance.
    #[must_use]
    pub const fn max_steps(&self) -> u32 {
        self.max
    }

    /* state */

    /// Returns the fixed step span.
    #[must_use]
    pub const fn step(&self) -> u64 {
        self.step
    }
    /// Returns the accumulated span not yet consumed by a step.
    #[must_use]
    pub const fn remainder(&self) -> u64 {
        self.accum
    }
    /// Returns the requested steps not yet run.
    #[must_use]
    pub const fn pending(&self) -> u32 {
        self.pending
    }
    /// Returns how many time steps were dropped by the limit so far.
    #[must_use]
    pub const fn dropped(&self) -> u64 {
        self.dropped
    }

    /// Clears accumulated time, requested steps and the dropped count.
    ///
    /// Keeps the step, the speed, the limit and the pause.
    pub const fn reset(&mut self) {
        self.accum = 0;
        self.rem = 0;
        self.pending = 0;
        self.dropped = 0;
    }
}

#[cfg(test)]
mod _test {
    use super::*;

    #[cfg(feature = "time")]
    #[test]
    fn deadline_is_the_first_productive_tick() {
        use crate::TimeDeadline::{At, Never};
        for num in 1..=7 {
            for den in 1..=7 {
                let mut clock = RunClock::new(13).unwrap();
                clock.set_speed(num, den);
                for now in 0..40 {
                    let Some(At(next)) = clock.next_deadline(now) else { panic!() };
                    let mut probe = clock;
                    assert_eq!(probe.advance(next - now - 1), 0);
                    assert_eq!(probe.advance(1), 1);
                    clock.advance(1);
                }
            }
        }
        let mut clock = RunClock::new(u64::MAX).unwrap();
        assert_eq!(clock.next_deadline(1), None);
        clock.set_speed(1, u32::MAX);
        assert_eq!(clock.next_deadline(0), None);
        clock.set_speed(0, 1);
        assert_eq!(clock.next_deadline(9), Some(Never));
        clock.pause();
        clock.request_step();
        assert_eq!(clock.next_deadline(9), Some(At(9)));
    }

    #[test]
    fn zero_step_is_rejected() {
        assert!(RunClock::new(0).is_none());
    }
    #[test]
    fn elapsed_splits_into_steps_and_remainder() {
        let mut c = RunClock::new(10).unwrap();
        assert_eq!(c.advance(25), 2);
        assert_eq!(c.remainder(), 5);
        assert_eq!(c.alpha(), 0.5);
        assert_eq!(c.advance(5), 1);
        assert_eq!(c.remainder(), 0);
    }
    #[test]
    fn small_advances_add_up_like_one() {
        let (mut a, mut b) = (RunClock::new(7).unwrap(), RunClock::new(7).unwrap());
        a.set_speed(3, 2);
        b.set_speed(3, 2);
        let mut steps = 0;
        for _ in 0..31 {
            steps += a.advance(1);
        }
        assert_eq!(steps, b.advance(31));
        assert_eq!(a.remainder(), b.remainder());
    }
    #[test]
    fn fractional_speed_has_no_drift() {
        let mut c = RunClock::new(10).unwrap();
        c.set_speed(1, 3);
        let mut steps = 0;
        for _ in 0..300 {
            steps += c.advance(1);
        }
        assert_eq!(steps, 10);
        assert_eq!(c.remainder(), 0);
    }
    #[test]
    fn zero_denominator_changes_nothing() {
        let mut c = RunClock::new(10).unwrap();
        assert!(!c.set_speed(2, 0));
        assert_eq!(c.speed(), (1, 1));
    }
    #[test]
    fn pause_keeps_the_fraction_and_runs_requests() {
        let mut c = RunClock::new(10).unwrap();
        c.advance(4);
        c.pause();
        assert_eq!(c.advance(100), 0);
        assert_eq!(c.remainder(), 4);
        c.request_step();
        assert_eq!(c.advance(100), 1);
        assert_eq!(c.remainder(), 4);
        c.resume();
        assert_eq!(c.advance(6), 1);
    }
    #[test]
    fn limit_drops_time_and_defers_requests() {
        let mut c = RunClock::new(10).unwrap().with_max_steps(4);
        assert_eq!(c.advance(73), 4);
        assert_eq!(c.dropped(), 3);
        assert_eq!(c.remainder(), 3);
        c.request_steps(6);
        assert_eq!(c.advance(20), 4); // 2 timed + 2 requested
        assert_eq!(c.pending(), 4);
        assert_eq!(c.advance(0), 4);
        assert_eq!(c.pending(), 0);
        assert_eq!(c.dropped(), 3);
    }
    #[test]
    fn requests_can_be_cleared() {
        let mut c = RunClock::new(10).unwrap();
        c.request_steps(50);
        c.clear_requests();
        assert_eq!(c.advance(0), 0);
    }
    #[test]
    fn huge_elapsed_saturates() {
        let mut c = RunClock::new(1).unwrap();
        c.set_speed(u32::MAX, 1);
        assert_eq!(c.advance(u64::MAX), RunClock::DEFAULT_MAX_STEPS);
        assert_eq!(c.remainder(), 0);
    }
}
