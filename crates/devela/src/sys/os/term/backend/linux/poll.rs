//
//! Implements polling methods for  [`TermLinux`].
//

#[cfg(feature = "time")]
use crate::{Duration, EventTimestamp, LinuxInstant, TimeDeadline, TimeSource};
use crate::{Event, EventKind, EventWindow};
use crate::{Linux, LinuxResult, TermLinux, TermPollPolicy};
use crate::{ext, is};

#[cfg(feature = "time")]
const TERM_ESC_BLOCKING_TIMEOUT: Duration = Duration::from_millis(10);
// longer sequences can arrive split, over slow links
#[cfg(feature = "time")]
const TERM_SEQUENCE_TIMEOUT: Duration = Duration::from_millis(100);

/// # Event polling
impl TermLinux {
    /// Polls for one terminal event using the default low-latency policy.
    ///
    /// This is non-blocking. It drains ready bytes and resolves a pending
    /// lone Escape when no more bytes are immediately available.
    pub fn poll_event(&mut self) -> LinuxResult<Option<EventKind>> {
        self.poll_event_immediate_impl()
    }
    /// Polls for one terminal event using `policy`.
    ///
    /// # Features
    /// With the `time` feature, this also supports [`TermPollPolicy::Timeout`].
    pub fn poll_event_with(&mut self, policy: TermPollPolicy) -> LinuxResult<Option<EventKind>> {
        match policy {
            TermPollPolicy::Pending => self.poll_event_pending(),
            TermPollPolicy::Immediate => self.poll_event(),
            #[cfg(feature = "time")]
            TermPollPolicy::Timeout(timeout) => self.poll_event_timeout(timeout),
            TermPollPolicy::Blocking => self.wait_event().map(Some),
        }
    }
    /// Non-blocking. Preserves pending partial input sequences.
    pub fn poll_event_pending(&mut self) -> LinuxResult<Option<EventKind>> {
        loop {
            is! { let Some(ev) = self.poll_buffered_event(), return Ok(Some(ev)) }
            is! { self.input_buf.refill_from_stdin()? == 0, return Ok(None) }
        }
    }
    /// Non-blocking. Resolves pending lone Escape after ready bytes are drained.
    ///
    /// With `time`, it also ends other sequences that have been pending for too long.
    fn poll_event_immediate_impl(&mut self) -> LinuxResult<Option<EventKind>> {
        loop {
            is! { let Some(ev) = self.poll_buffered_event(), return Ok(Some(ev)) }
            is! { self.input_buf.refill_from_stdin()? == 0, return Ok(self.flush_idle_input()) }
        }
    }
    /// Non-blocking. Resolves pending lone Escape after `timeout`.
    ///
    /// This only waits when the parser is holding a pending `ESC`.
    #[cfg(feature = "time")]
    pub fn poll_event_timeout(&mut self, timeout: Duration) -> LinuxResult<Option<EventKind>> {
        loop {
            is! { let Some(ev) = self.poll_buffered_event(), return Ok(Some(ev)) }
            is! { self.input_buf.refill_from_stdin()? != 0, continue }

            // No ready bytes. If there is no pending ESC, return immediately.
            is! { !self.parser.is_pending_escape(), return Ok(self.flush_idle_input()) }

            // Pending ESC: give a real escape sequence a short chance to arrive.
            Linux::sleep(timeout)?;

            is! { self.input_buf.refill_from_stdin()? != 0, continue }
            return Ok(self.parser.flush_escape());
        }
    }
    /// Blocks until a terminal event is available.
    ///
    /// Buffered events are returned first. Newly read bytes are parsed through
    /// the semantic event queue, preserving the same construction
    /// and timestamping path used by non-blocking polling.
    ///
    /// With `time`, a pending lone `ESC` is briefly disambiguated
    /// before being emitted as an Escape event.
    pub fn wait_event(&mut self) -> LinuxResult<EventKind> {
        #[cfg(feature = "time")]
        return self.wait_event_until(TimeDeadline::Never).map(|ev| ev.expect("unbounded wait"));
        #[cfg(not(feature = "time"))]
        {
            let fd = super::signal::wake_fd()?;
            loop {
                if let Some(ev) = self.poll_buffered_event() {
                    return Ok(ev);
                }
                if self.refill_wait()? {
                    continue;
                }
                if let Some(ev) = self.parser.flush_escape() {
                    return Ok(ev);
                }
                Linux::term_wait(fd, None)?;
            }
        }
    }

    fn refill_wait(&mut self) -> LinuxResult<bool> {
        match self.input_buf.refill_from_stdin() {
            Err(crate::LinuxError::Sys(n)) if n == crate::LINUX_ERRNO::EINTR => Ok(true),
            result => result.map(|n| n != 0),
        }
    }

    /// Waits for input, a registered signal or a monotonic deadline.
    ///
    /// Points are [`LinuxInstant`] nanoseconds. Do not pass elapsed time from
    /// a process-local origin. With `std` and `run`, use
    /// `RunWait::<SystemInstant>::wait_event_until(&mut term, deadline)`
    /// for the desktop timeline. Use one raw terminal reader.
    /// When signals are registered, the first wait reserves one
    /// process-wide close-on-exec descriptor for notifications.
    /// A deadline leaves partial input intact.
    #[cfg(feature = "time")]
    pub fn wait_event_until(
        &mut self,
        deadline: TimeDeadline<u64>,
    ) -> LinuxResult<Option<EventKind>> {
        self.wait_remaining(|| deadline.remaining::<LinuxInstant>())
    }

    // Only compare remaining spans. The application and parser can have
    // unrelated clock origins. Recompute both after each interruption.
    #[cfg(feature = "time")]
    fn wait_remaining(
        &mut self,
        remaining_ns: impl Fn() -> Option<u64>,
    ) -> LinuxResult<Option<EventKind>> {
        let fd = super::signal::wake_fd()?;
        loop {
            if remaining_ns() == Some(0) {
                return Ok(None);
            }
            if let Some(ev) = self.poll_buffered_event() {
                return Ok(Some(ev));
            }
            if self.refill_wait()? {
                continue;
            }
            let mut delay = remaining_ns();
            if self.parser.is_pending() {
                let escape = TimeDeadline::At(self.escape_ns);
                let left = escape.remaining::<LinuxInstant>().expect("finite Escape deadline");
                if left == 0 {
                    if let Some(ev) = self.parser.flush() {
                        let queued = self.queue_event(ev);
                        debug_assert!(queued);
                        return Ok(self.pop_event_kind());
                    }
                    continue; // discarded
                }
                delay = Some(delay.map_or(left, |ns| ns.min(left)));
            }
            Linux::term_wait(fd, delay)?;
        }
    }
}

// Internal helpers
impl TermLinux {
    #[cfg(feature = "time")]
    fn event_from_kind(&self, kind: EventKind) -> Event {
        let ns = <LinuxInstant as TimeSource<u64>>::time_now();
        let ms = (ns / 1_000_000).min(u32::MAX as u64) as u32;
        Event::new(kind, Some(EventTimestamp::from_millis_u32(ms)))
    }
    #[cfg(not(feature = "time"))]
    fn event_from_kind(&self, kind: EventKind) -> Event {
        Event::new(kind, None)
    }

    /// Feeds one byte into the parser and queues a completed event, if any.
    ///
    /// Returns `true` if an event was queued.
    pub(super) fn feed_byte_to_event_queue(&mut self, byte: u8) -> bool {
        let event = self.parser.feed(byte);
        #[cfg(feature = "time")]
        if self.parser.is_pending() {
            let timeout = if self.parser.is_pending_escape() {
                TERM_ESC_BLOCKING_TIMEOUT
            } else {
                TERM_SEQUENCE_TIMEOUT
            };
            self.escape_ns = <LinuxInstant as TimeSource<u64>>::time_now()
                .saturating_add(timeout.as_nanos() as u64);
        }
        is! { let Some(ev) = event, self.queue_event(ev), false }
    }
    /// Resolves what the parser holds, when there are no bytes ready.
    ///
    /// A lone Escape is resolved at once, other sequences only after their timeout.
    fn flush_idle_input(&mut self) -> Option<EventKind> {
        is! { self.parser.is_pending_escape(), return self.parser.flush_escape() }
        #[cfg(feature = "time")]
        if self.parser.is_pending()
            && <LinuxInstant as TimeSource<u64>>::time_now() >= self.escape_ns
        {
            return self.parser.flush();
        }
        None
    }
    /// Feeds buffered bytes into the parser
    /// until the semantic event queue is full or the byte buffer is empty.
    fn fill_event_queue_from_input(&mut self) {
        while !self.events.is_full() {
            let Some(byte) = self.input_buf.pop_front() else { break };
            let queued = self.feed_byte_to_event_queue(byte);
            debug_assert!(!queued || !self.events.is_empty());
        }
    }
    #[cfg(feature = "control")]
    fn fill_event_queue_from_app_controls(&mut self) {
        let controls = Self::take_app_controls();
        controls.for_each_while(|control| {
            let queued = self.queue_event(EventKind::Control(control));
            debug_assert!(queued || self.events.is_full());
            !self.events.is_full()
        });
    }
    fn fill_event_queue_from_resize(&mut self) {
        is! { !Self::take_resize(), return }
        if let Ok(Some(size)) = self.refresh_size() {
            let extent = ext![size.cols as u32, size.rows as u32];
            let queued = self.queue_event(EventKind::Window(EventWindow::Resized(Some(extent))));
            debug_assert!(queued || self.events.is_full());
        } else {
            let queued = self.queue_event(EventKind::Window(EventWindow::Resized(None)));
            debug_assert!(queued || self.events.is_full());
        }
    }
    /// Returns one queued event, filling the queue from buffered input if needed.
    fn poll_buffered_event(&mut self) -> Option<EventKind> {
        // events already queued have top priority
        is! { let Some(ev) = self.pop_event_kind(), return Some(ev) }

        #[cfg(feature = "control")]
        // control notices have priority over newly parsed input
        self.fill_event_queue_from_app_controls();

        is! { let Some(ev) = self.pop_event_kind(), return Some(ev) }
        // resize notices are also external semantic events
        self.fill_event_queue_from_resize();
        is! { let Some(ev) = self.pop_event_kind(), return Some(ev) }
        self.fill_event_queue_from_input();
        self.pop_event_kind()
    }
    /// Queues one terminal event kind as a global event.
    ///
    /// Returns `false` if the semantic event queue is full.
    pub(super) fn queue_event(&mut self, kind: EventKind) -> bool {
        let ev = self.event_from_kind(kind);
        self.events.try_push(ev).is_ok()
    }
    /// Pops the oldest queued terminal event kind.
    fn pop_event_kind(&mut self) -> Option<EventKind> {
        self.events.pop().map(|ev| ev.kind)
    }
}

#[cfg(all(feature = "time", feature = "run"))]
impl crate::RunWait<u64> for TermLinux {
    type Source = LinuxInstant;
    fn wait_config(&self) {}
    type Event = EventKind;
    type Error = crate::LinuxError;
    fn wait_event_until(&mut self, deadline: TimeDeadline<u64>) -> LinuxResult<Option<EventKind>> {
        TermLinux::wait_event_until(self, deadline)
    }
}

#[cfg(all(feature = "time", feature = "run", feature = "std"))]
impl crate::RunWait<crate::SystemInstant> for TermLinux {
    type Source = crate::SystemInstant;
    type Event = EventKind;
    type Error = crate::LinuxError;
    fn wait_config(&self) {}
    fn wait_event_until(
        &mut self,
        deadline: TimeDeadline<crate::SystemInstant>,
    ) -> LinuxResult<Option<EventKind>> {
        // Cap a single kernel wait, retaining the original absolute point.
        self.wait_remaining(|| {
            deadline
                .remaining::<crate::SystemInstant>()
                .map(|dt| dt.as_nanos().min(u64::MAX as u128) as u64)
        })
    }
}

#[cfg(all(feature = "time", feature = "run", feature = "std"))]
impl TermLinux {
    /// Waits for up to a desktop duration. For raw Linux nanoseconds use
    /// `RunWait::<u64>::wait_event_for(&mut term, ns)`.
    pub fn wait_event_for(
        &mut self,
        span: Duration,
    ) -> Result<Option<EventKind>, crate::RunWaitError<crate::LinuxError>> {
        crate::RunWait::<crate::SystemInstant>::wait_event_for(self, span)
    }
}

#[cfg(all(test, feature = "time"))]
#[test]
fn deadline_preserves_partial_escape_and_queued_key() {
    use crate::{Key, TermBackend};
    #[cfg(feature = "run")]
    fn check_host<T>()
    where
        T: TermBackend + crate::RunWait<u64, Event = EventKind, Error = <T as TermBackend>::Error>,
    {
    }
    #[cfg(feature = "run")]
    check_host::<TermLinux>();
    let mut term = TermLinux::open().unwrap();
    assert!(!term.feed_byte_to_event_queue(27));
    let before = term.escape_ns;
    #[cfg(all(feature = "run", feature = "std"))]
    {
        assert!(term.wait_event_for(Duration::ZERO).unwrap().is_none());
        let d = TimeDeadline::At(crate::SystemInstant::now());
        assert!(crate::RunWait::wait_event_until(&mut term, d).unwrap().is_none());
    }
    assert!(term.wait_event_until(TimeDeadline::At(0)).unwrap().is_none());
    assert_eq!(term.escape_ns, before);
    assert!(!term.feed_byte_to_event_queue(b'['));
    assert!(term.feed_byte_to_event_queue(b'A'));
    assert!(term.wait_event_until(TimeDeadline::At(0)).unwrap().is_none());
    let event = TermBackend::wait_event(&mut term).unwrap();
    assert_eq!(event.some_key().unwrap().semantic, Key::Up);
}
