//
//! Terminal backend traits.
//

use crate::{Debug, TermCaps, TermMode, TermSize};
#[cfg(feature = "event")]
use crate::{EventKind, TermPollPolicy};

#[doc = crate::_tags!(term platform)]
/// Backend interface for terminal host adapters.
#[doc = crate::_doc_meta!{
    location("sys/os/term/backend", trait TermBackend),
}]
///
/// With `event`, polling and waiting consume the same event stream.
/// Backends with deadline support also implement `RunWait<P>` with
/// `Event = EventKind` and the same error type. The host chooses the clock.
pub trait TermBackend: Sized {
    /// Backend error type.
    type Error;

    /// Guard type returned when entering a terminal session.
    type Session: Debug;

    /* required methods */

    /// Opens a terminal backend.
    fn open() -> Result<Self, Self::Error>;

    /// Enters a scoped terminal session.
    fn session(&mut self, mode: TermMode) -> Result<Self::Session, Self::Error>;

    /// Writes bytes to the terminal output stream.
    fn print(&mut self, bytes: &[u8]) -> Result<(), Self::Error>;

    /// Returns the last known terminal size.
    fn size(&self) -> Option<TermSize>;

    /// Refreshes and returns the terminal size.
    fn refresh_size(&mut self) -> Result<Option<TermSize>, Self::Error>;

    /// Returns the last known terminal protocol capabilities.
    fn term_capabilities(&self) -> TermCaps;

    /// Enables resize events. Backends already delivering them need no setup.
    ///
    /// Call once before waiting. Registration may install a process-wide handler.
    #[cfg(feature = "event")]
    fn listen_resize(&mut self);

    /// Waits for one event, handling transient interruptions internally.
    ///
    /// Equivalent to a successful blocking poll with the event unwrapped.
    #[cfg(feature = "event")]
    fn wait_event(&mut self) -> Result<EventKind, Self::Error>;

    /// Polls for one terminal event using `policy`.
    ///
    /// Blocking returns an event or an error. The timeout policy only resolves
    /// ambiguous Escape input. Hosts delivering decoded keys can poll immediately
    /// for all nonblocking policies. Use `RunWait::wait_event_until` for deadlines.
    #[cfg(feature = "event")]
    fn poll_event_with(&mut self, policy: TermPollPolicy)
    -> Result<Option<EventKind>, Self::Error>;

    /* provided methods */

    /// Enters a scoped raw terminal session.
    fn session_raw(&mut self) -> Result<Self::Session, Self::Error> {
        self.session(TermMode::raw())
    }
    /// Probes terminal protocol capabilities.
    ///
    /// Backends that cannot probe may keep the cached/default capabilities.
    fn probe_term_capabilities(&mut self) -> Result<TermCaps, Self::Error> {
        Ok(self.term_capabilities())
    }
    /// Probes just the image protocols.
    ///
    /// Backends that cannot probe may keep the cached/default capabilities.
    fn probe_image_capabilities(&mut self) -> Result<TermCaps, Self::Error> {
        Ok(self.term_capabilities())
    }
    /// Polls for one terminal event using the default immediate policy.
    #[cfg(feature = "event")]
    fn poll_event(&mut self) -> Result<Option<EventKind>, Self::Error> {
        self.poll_event_with(TermPollPolicy::Immediate)
    }
}
