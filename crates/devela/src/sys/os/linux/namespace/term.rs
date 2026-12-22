use crate::{DropGuard, FdRaw, LinuxTermios, TermSize};
use crate::{Linux, LinuxResult as Result};

pub(crate) type LinuxTermModeGuard = DropGuard<LinuxTermios, fn(LinuxTermios)>;

/// # Terminal-related methods.
#[cfg(feature = "term")]
impl Linux {
    /// Returns `true` if standard input is a terminal.
    #[must_use]
    pub fn is_terminal() -> bool {
        LinuxTermios::is_terminal()
    }
    /// Returns `true` if the file descriptor `fd` is a terminal.
    #[must_use]
    pub fn is_terminal_fd(fd: FdRaw) -> bool {
        LinuxTermios::is_terminal_fd(fd)
    }
    /// Returns the dimensions of the terminal on standard input.
    pub fn terminal_size() -> Result<TermSize> {
        LinuxTermios::read_window_size()
    }
    /// Returns the dimensions of the terminal behind the file descriptor `fd`.
    pub fn terminal_size_fd(fd: FdRaw) -> Result<TermSize> {
        LinuxTermios::read_window_size_fd(fd)
    }

    /// Enters a scoped event-oriented terminal input mode.
    pub fn scoped_event_mode() -> Result<LinuxTermModeGuard> {
        Self::scoped_termios_update(|state| state.make_event())
    }
    /// Enters a scoped raw terminal input mode.
    pub fn scoped_raw_mode() -> Result<LinuxTermModeGuard> {
        Self::scoped_termios_update(|state| state.make_raw())
    }

    /// Enters a scoped termios state update.
    ///
    /// Reads the current termios state, applies `f`, writes the modified state,
    /// and returns a guard that restores the original state on drop.
    pub fn scoped_termios_update(f: impl FnOnce(&mut LinuxTermios)) -> Result<LinuxTermModeGuard> {
        let initial_state = LinuxTermios::read_state()?;
        let mut active_state = initial_state;
        f(&mut active_state);
        active_state.write_state()?;
        Ok(DropGuard::new(initial_state, Self::restore_linux_termios))
    }

    /// Enables raw mode.
    ///
    /// Raw mode is a way to configure the terminal so that it does not process or
    /// interpret any of the input but instead passes it directly to the program.
    pub fn enable_raw_mode() -> Result<()> {
        LinuxTermios::enable_raw_mode()
    }
    /// Disables raw mode.
    pub fn reset_cooked_mode() -> Result<()> {
        LinuxTermios::reset_cooked_mode()
    }

    fn restore_linux_termios(state: LinuxTermios) {
        let _ = state.write_state();
    }
}

#[cfg(feature = "event")]
mod wait {
    use crate::{LINUX_ERRNO, LINUX_O_FLAGS, LINUX_SYS};
    use crate::{Linux, LinuxError, LinuxPollFd, LinuxResult};
    use ::core::ptr::{null, null_mut};

    impl Linux {
        // One nonblocking counter for the process-wide terminal signal handlers.
        pub(crate) fn term_event_fd() -> LinuxResult<i32> {
            let flags = LINUX_O_FLAGS::CLOEXEC | LINUX_O_FLAGS::NONBLOCK;
            // SAFETY: eventfd2 takes an initial counter and flags, both by value.
            let n = unsafe { Self::syscall2(LINUX_SYS::EVENTFD2, 0, flags as usize) };
            if n < 0 { Err(LinuxError::from_syscall(n)) } else { Ok(n as i32) }
        }

        // Recheck the parser, pending signals and clock after every return.
        pub(crate) fn term_wait(signal: i32, nanos: Option<u64>) -> LinuxResult<()> {
            let mut fds =
                [LinuxPollFd::new(0, LinuxPollFd::IN), LinuxPollFd::new(signal, LinuxPollFd::IN)];
            let mut ts = nanos.map(|ns| [(ns / 1_000_000_000) as i64, (ns % 1_000_000_000) as i64]);
            let timeout = ts.as_mut().map_or(null_mut(), |ts| &raw mut *ts);
            // SAFETY: both pollfd entries and the optional timespec
            // remain writable through ppoll. No signal mask is supplied.
            let n = unsafe { Self::ppoll_time64(fds.as_mut_ptr(), 2, timeout, null(), 0) };
            if n == -LINUX_ERRNO::EINTR {
                return Ok(());
            }
            if n < 0 {
                return Err(LinuxError::from_syscall(n));
            }
            if fds[1].returned(LinuxPollFd::IN) {
                // A concurrent drain is harmless. Flags carry the actual events.
                match Self::read_fd(signal, &mut [0; 8]) {
                    Err(LinuxError::Sys(n)) if n == LINUX_ERRNO::EAGAIN => {}
                    result => {
                        result?;
                    }
                }
            }
            let failed = LinuxPollFd::ERR | LinuxPollFd::HUP | LinuxPollFd::NVAL;
            if fds.iter().any(|fd| fd.returned(failed)) {
                return Err(LinuxError::Other("terminal wait failed or disconnected"));
            }
            Ok(())
        }
    }
}
