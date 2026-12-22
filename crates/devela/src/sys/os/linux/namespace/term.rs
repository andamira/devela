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
    use crate::{LINUX_ERRNO, LINUX_O_FLAGS, LINUX_SYS, Linux, LinuxError, LinuxResult};

    #[repr(C)]
    struct PollFd {
        fd: i32,
        events: i16,
        revents: i16,
    }

    impl Linux {
        // One nonblocking counter for the process-wide terminal signal handlers.
        pub(crate) fn term_event_fd() -> LinuxResult<i32> {
            let flags = LINUX_O_FLAGS::CLOEXEC | LINUX_O_FLAGS::NONBLOCK;
            // SAFETY: eventfd2 takes an initial counter and flags, both by value.
            let n = unsafe { Self::syscall2(LINUX_SYS::EVENTFD2, 0, flags as usize) };
            if n < 0 { Err(LinuxError::Sys(n)) } else { Ok(n as i32) }
        }

        // Recheck the parser, pending signals and clock after every return.
        pub(crate) fn term_wait(signal: i32, nanos: Option<u64>) -> LinuxResult<()> {
            let mut fds = [
                PollFd { fd: 0, events: 1, revents: 0 },
                PollFd { fd: signal, events: 1, revents: 0 },
            ];
            // The kernel may write back the remaining time.
            // A 64-bit timespec, used with `ppoll_time64` on 32-bit targets.
            let mut ts = [0_i64; 2];
            let timeout = if let Some(ns) = nanos {
                ts[0] = (ns / 1_000_000_000) as i64;
                ts[1] = (ns % 1_000_000_000) as i64;
                ts.as_mut_ptr() as usize
            } else {
                0
            };
            #[cfg(target_pointer_width = "64")]
            let nr = LINUX_SYS::PPOLL;
            #[cfg(target_pointer_width = "32")]
            let nr = LINUX_SYS::PPOLL_TIME64;
            // SAFETY: both pollfd entries and the optional timespec
            // remain writable through ppoll. No signal mask is supplied.
            let n = unsafe { Self::syscall5(nr, fds.as_mut_ptr() as usize, 2, timeout, 0, 0) };
            // Linux before 5.1 only has the 32-bit `ppoll`.
            // A longer wait than it can represent ends early, which is rechecked by the caller.
            #[cfg(any(target_arch = "x86", target_arch = "arm"))]
            let n = if n == -LINUX_ERRNO::ENOSYS {
                let mut ts32 = [ts[0].min(i32::MAX as i64) as i32, ts[1] as i32];
                let timeout = if nanos.is_some() { ts32.as_mut_ptr() as usize } else { 0 };
                let fds = fds.as_mut_ptr() as usize;
                // SAFETY: as above, with the timespec that this syscall expects.
                unsafe { Self::syscall5(LINUX_SYS::PPOLL, fds, 2, timeout, 0, 0) }
            } else {
                n
            };
            if n == -LINUX_ERRNO::EINTR {
                return Ok(());
            }
            if n < 0 {
                return Err(LinuxError::Sys(n));
            }
            if fds[1].revents & 1 != 0 {
                // A concurrent drain is harmless. Flags carry the actual events.
                match Self::read_fd(signal, &mut [0; 8]) {
                    Err(LinuxError::Sys(n)) if n == -LINUX_ERRNO::EAGAIN => {}
                    result => {
                        result?;
                    }
                }
            }
            if fds.iter().any(|fd| fd.revents & (8 | 16 | 32) != 0) {
                return Err(LinuxError::Other("terminal wait failed or disconnected"));
            }
            Ok(())
        }
    }
}
