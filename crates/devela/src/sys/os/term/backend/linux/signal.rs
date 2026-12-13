//
//! Implements signal handling methods for [`TermLinux`].
//

#[cfg(all(doc, feature = "control"))]
use crate::EventKind::Control;
#[cfg(doc)]
use crate::EventWindow::Resized;
#[cfg(feature = "control")]
use crate::{AppControl, AppControlSet, AtomicU16};
use crate::{AtomicBool, AtomicOrdering, c_int};
use crate::{Linux, LinuxSignalSet, TermLinux};

#[cfg(feature = "control")]
static PENDING_APP_CONTROLS: AtomicU16 = AtomicU16::new(0);
static PENDING_RESIZE: AtomicBool = AtomicBool::new(false);

/// # Signal handling
impl TermLinux {
    /// Registers Linux signals used by this terminal event source.
    ///
    /// This enables application control notices from `controls` and terminal resize
    /// notices from `SIGWINCH`. Pending notices are drained into this backend's event
    /// queue as `EventKind::`[`Control`] and `EventWindow::`[`Resized`].
    ///
    /// This installs process-wide signal handlers. Registering another handler for
    /// the same Linux signals may replace this path.
    #[cfg(feature = "control")]
    pub fn listen_signals(&mut self, controls: AppControlSet) {
        self.listen_app_controls(controls);
        self.listen_resize();
    }

    /// Registers application control notices as terminal events.
    ///
    /// This installs process-wide Linux signal handlers for the corresponding
    /// controls. Pending notices are drained into this backend's event queue as
    /// `EventKind::`[`Control`].
    ///
    /// Registering another handler for the same Linux signals may replace this path.
    #[cfg(feature = "control")]
    pub fn listen_app_controls(&mut self, controls: AppControlSet) {
        SIGNALS_ACTIVE.store(true, AtomicOrdering::SeqCst);
        Self::install_app_controls(controls);
    }

    /// Registers terminal resize notices as window resize events.
    ///
    /// This installs a process-wide `SIGWINCH` handler. Pending resize notices are
    /// drained into this backend's event queue as `EventWindow::`[`Resized`].
    ///
    /// Registering another handler for `SIGWINCH` may replace this path.
    pub fn listen_resize(&mut self) {
        SIGNALS_ACTIVE.store(true, AtomicOrdering::SeqCst);
        Self::install_resize();
    }
}

// Internal helpers
impl TermLinux {
    /* app controls */

    #[cfg(feature = "control")]
    fn install_app_controls(controls: AppControlSet) {
        Linux::app_control_handler(Self::app_control_handler, controls, None);
    }
    #[cfg(feature = "control")]
    fn app_control_handler(control: AppControl) {
        let bit = control.to_set().bits();
        PENDING_APP_CONTROLS.fetch_or(bit, AtomicOrdering::SeqCst);
        notify_waiter();
    }
    #[cfg(feature = "control")]
    pub(super) fn take_app_controls() -> AppControlSet {
        AppControlSet::from_bits(PENDING_APP_CONTROLS.swap(0, AtomicOrdering::SeqCst))
    }

    /* resize */

    fn install_resize() {
        Linux::sig_handler(Self::resize_handler, LinuxSignalSet::SIGWINCH, None);
    }
    fn resize_handler(_sig: c_int) {
        PENDING_RESIZE.store(true, AtomicOrdering::SeqCst);
        notify_waiter();
    }
    pub(super) fn take_resize() -> bool {
        PENDING_RESIZE.swap(false, AtomicOrdering::SeqCst)
    }
}

// Match the lifetime of the process-wide handlers. Closing a published fd
// would race a handler writing to a descriptor reused by unrelated code.
// The terminal has one input consumer. Signals may run on any thread.
static SIGNALS_ACTIVE: AtomicBool = AtomicBool::new(false);
static WAKE_FD: core::sync::atomic::AtomicI32 = core::sync::atomic::AtomicI32::new(-1);

pub(super) fn wake_fd() -> crate::LinuxResult<i32> {
    // A negative descriptor is ignored by ppoll. Register signals before waiting.
    if !SIGNALS_ACTIVE.load(AtomicOrdering::SeqCst) {
        return Ok(-1);
    }
    let fd = WAKE_FD.load(AtomicOrdering::SeqCst);
    if fd >= 0 {
        return Ok(fd);
    }
    let fd = Linux::term_event_fd()?;
    match WAKE_FD.compare_exchange(-1, fd, AtomicOrdering::SeqCst, AtomicOrdering::SeqCst) {
        Ok(_) => Ok(fd),
        Err(other) => {
            let _ = Linux::close_fd(fd);
            Ok(other)
        }
    }
}

fn notify_waiter() {
    let fd = WAKE_FD.load(AtomicOrdering::SeqCst);
    if fd >= 0 {
        // Raw nonblocking write. A full counter is already readable.
        let _ = Linux::write_fd(fd, &1_u64.to_ne_bytes());
    }
}
