//
//! Defines [`RunWait`] and [`RunWaitError`].
//

use crate::{TimeAdvance, TimeDeadline, TimePoint, TimeSourceCfg};

#[doc = crate::_tags!(runtime time)]
/// A host that can wait for one event or an absolute deadline.
#[doc = crate::_doc_meta!{location("run/time", trait RunWait)}]
///
/// Prefer [`deadline_after`][Self::deadline_after] when composing waits.
/// A raw [`TimeDeadline::At`] must use the same source, configuration, origin
/// and units as this host. Two `u64` clocks can disagree even in nanoseconds.
/// For example, a process-relative point cannot be passed as a Linux
/// monotonic timestamp. Use a monotonic timeline for real waits.
///
/// Independent of [`RunBackend`][crate::RunBackend]. Callback-driven hosts
/// can schedule a [`TimeDeadline`] without blocking or implementing this trait.
pub trait RunWait<P: TimePoint> {
    /// The timeline against which this host interprets points.
    type Source: TimeSourceCfg<P>;
    /// The event delivered by this host.
    type Event;
    /// The failure reported by this host.
    type Error;

    /// Selects the host's clock. Fixed sources return `()`.
    fn wait_config(&self) -> <Self::Source as TimeSourceCfg<P>>::Config;

    /// Returns an event as soon as available, `None` only when due, and
    /// failures (including disconnects) as errors. A due deadline may leave
    /// events queued. Preserve the deadline across retries and internal events.
    fn wait_event_until(
        &mut self,
        deadline: TimeDeadline<P>,
    ) -> Result<Option<Self::Event>, Self::Error>;

    /// Samples the timeline used by this wait. Share one sample across
    /// simulation and presentation when computing their next deadlines.
    fn wait_now(&self) -> P {
        Self::Source::time_now(self.wait_config())
    }

    /// Samples this host once. Returns `None` if the deadline cannot be represented.
    fn deadline_after(&self, span: P::Elapsed) -> Option<TimeDeadline<P>>
    where
        P: TimeAdvance,
    {
        TimeDeadline::after_at(self.wait_now(), span)
    }

    /// Waits for up to one span in this timeline's units.
    /// Zero is immediately due and may leave input queued. Use polling to drain it.
    fn wait_event_for(
        &mut self,
        span: P::Elapsed,
    ) -> Result<Option<Self::Event>, RunWaitError<Self::Error>>
    where
        P: TimeAdvance,
    {
        let deadline = self.deadline_after(span).ok_or(RunWaitError::InvalidDeadline)?;
        self.wait_event_until(deadline).map_err(RunWaitError::Backend)
    }
}

#[doc = crate::_tags!(runtime error)]
/// Failure to construct a deadline or wait for an event.
#[doc = crate::_doc_meta!{location("run/time", enum RunWaitError)}]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RunWaitError<E> {
    /// The requested advance was invalid. The host did not wait.
    InvalidDeadline,
    /// Waiting failed after the deadline was constructed.
    Backend(E),
}

macro_rules! impl_wait {
    ($host:ty) => {
        impl<P: TimePoint, W: RunWait<P> + ?Sized> RunWait<P> for $host {
            type Source = W::Source;
            type Event = W::Event;
            type Error = W::Error;
            fn wait_config(&self) -> <W::Source as TimeSourceCfg<P>>::Config {
                (**self).wait_config()
            }
            fn wait_now(&self) -> P {
                (**self).wait_now()
            }
            fn wait_event_until(
                &mut self,
                deadline: TimeDeadline<P>,
            ) -> Result<Option<Self::Event>, Self::Error> {
                (**self).wait_event_until(deadline)
            }
        }
    };
}
impl_wait!(&mut W);
#[cfg(feature = "alloc")]
impl_wait!(crate::Box<W>);
