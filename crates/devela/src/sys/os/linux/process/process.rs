//
//! Defines [`LinuxProcess`].
//

use crate::{
    LINUX_ERRNO, Linux, LinuxError, LinuxProcessStatus, LinuxResult, LinuxSignal, c_int, is,
};

#[doc = crate::_tags!(linux concurrency)]
/// A running or exited child process.
#[doc = crate::_doc_meta!{
    location("sys/os/linux/process", struct LinuxProcess),
    test_size_of2(LinuxProcess = 12 align 4),
}]
///
/// Once it ends, its status is read from the kernel once, and remembered.
/// From then on it can't be signaled, since its identifier could be reused.
///
/// Dropping it neither ends the process nor waits for it. A process that ends without
/// being waited for remains as a *zombie* until its parent ends.
#[must_use]
#[derive(Debug)]
pub struct LinuxProcess {
    pid: c_int,
    status: Option<LinuxProcessStatus>,
}

impl LinuxProcess {
    /// Returns a child process from its process identifier.
    ///
    /// # Safety
    /// It must be a child of this process that nothing else waits for.
    pub const unsafe fn from_raw(pid: c_int) -> Self {
        Self { pid, status: None }
    }
    /// Returns the process identifier.
    #[must_use]
    pub const fn pid(&self) -> c_int {
        self.pid
    }

    /// Waits until the process ends, and returns how it did.
    pub fn wait(&mut self) -> LinuxResult<LinuxProcessStatus> {
        loop {
            is! { let Some(status) = self.wait_with(0)?, return Ok(status) }
        }
    }
    /// Returns how the process ended, or `None` if it's still running.
    pub fn try_wait(&mut self) -> LinuxResult<Option<LinuxProcessStatus>> {
        const WNOHANG: c_int = 1;
        self.wait_with(WNOHANG)
    }
    fn wait_with(&mut self, options: c_int) -> LinuxResult<Option<LinuxProcessStatus>> {
        while self.status.is_none() {
            let mut raw = 0;
            // SAFETY: `raw` is valid for writes, and `rusage` is allowed to be null.
            let n = unsafe {
                Linux::sys_wait4(self.pid, &raw mut raw, options, ::core::ptr::null_mut())
            };
            match n as isize {
                0 => return Ok(None),
                1.. => self.status = Some(LinuxProcessStatus::from_raw(raw)),
                n if n == -LINUX_ERRNO::EINTR => {}
                n => return Err(LinuxError::from_syscall(n)),
            }
        }
        Ok(self.status)
    }

    /// Sends a signal to the process.
    ///
    /// # Errors
    /// Returns `ESRCH` if the process has already been waited for.
    pub fn signal(&self, signal: LinuxSignal) -> LinuxResult<()> {
        is! { self.status.is_some(), return Err(LinuxError::Sys(LINUX_ERRNO::ESRCH)) }
        // SAFETY: the identifier can't be reused before waiting for the process.
        let n = unsafe { Linux::sys_kill(self.pid, signal.as_c_int()) };
        if n < 0 { Err(LinuxError::from_syscall(n)) } else { Ok(()) }
    }
    /// Ends the process immediately, with `SIGKILL`.
    ///
    /// It still has to be waited for.
    pub fn kill(&self) -> LinuxResult<()> {
        self.signal(LinuxSignal::SIGKILL)
    }
}
