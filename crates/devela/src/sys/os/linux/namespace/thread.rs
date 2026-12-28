#[cfg(feature = "time")]
use crate::{
    Duration, LINUX_ERRNO as ERRNO, LinuxClock, LinuxError, LinuxResult, LinuxTimespec, is,
};
use crate::{LINUX_EXIT, Linux, c_int};

/// # Thread-related methods.
impl Linux {
    #[must_use]
    /// Returns the current process number.
    pub fn getpid() -> c_int {
        unsafe { Linux::sys_getpid() }
    }

    /// Terminates the process, with all of its threads, with a normalized exit `status` (0–255).
    ///
    /// Destructors don't run, and buffers aren't flushed.
    ///
    /// See also [`exit_thread`][Self::exit_thread] and [`LINUX_EXIT`].
    pub fn exit(status: c_int) -> ! {
        unsafe {
            Linux::sys_exit_group(status & LINUX_EXIT::MAX);
        }
    }

    /// Ends only the calling thread, with a normalized exit `status` (0–255).
    ///
    /// **Warning:** the other threads keep running. To end the program use [`exit`][Self::exit].
    ///
    /// # Safety
    /// The thread disappears without unwinding nor running destructors. Nothing must rely
    /// on it finishing normally: locks that it holds stay locked, what it owns leaks,
    /// and waiting for it, as with `JoinHandle::join`, may never return or may panic.
    pub unsafe fn exit_thread(status: c_int) -> ! {
        unsafe {
            Linux::sys_exit(status & LINUX_EXIT::MAX);
        }
    }
}

#[cfg(all(test, feature = "std", not(miri)))]
mod _test {
    use super::*;
    use std::{env, process::Command, thread, time::Duration};

    /// Runs this same test in another process, where `child` must end it.
    fn exit_code_of(test: &str, child: fn()) -> Option<i32> {
        const CHILD: &str = "DEVELA_TEST_EXIT";
        if env::var_os(CHILD).is_some() {
            child();
        }
        let path = concat!(module_path!(), "::").split_once("::").unwrap().1;
        let status = Command::new(env::current_exe().unwrap())
            .args([&format!("{path}{test}"), "--exact"])
            .env(CHILD, "1")
            .status();
        status.unwrap().code()
    }

    #[test]
    fn exit_ends_all_threads() {
        let code = exit_code_of("exit_ends_all_threads", || {
            thread::spawn(|| Linux::exit(42));
            thread::sleep(Duration::from_secs(10));
        });
        assert_eq!(code, Some(42));
    }

    #[test]
    fn exit_thread_ends_one_thread() {
        let code = exit_code_of("exit_thread_ends_one_thread", || {
            // SAFETY: nothing waits for this thread, and it owns nothing.
            thread::spawn(|| unsafe { Linux::exit_thread(1) });
            thread::sleep(Duration::from_millis(100));
            Linux::exit(43);
        });
        assert_eq!(code, Some(43));
    }
}

/// # Time-related methods.
#[cfg(feature = "time")]
#[cfg_attr(nightly_doc, doc(cfg(feature = "time")))]
impl Linux {
    /// Gets clock resolution for the specified clock.
    ///
    /// It typically returns 1 ns even though the clock resolution may be coarser.
    pub fn clock_getres(clock_id: LinuxClock) -> LinuxResult<LinuxTimespec> {
        let mut res = LinuxTimespec::default();
        let ret = unsafe { Self::sys_clock_getres(clock_id, res.as_mut_ptr()) };
        if ret == 0 { Ok(res) } else { Err(LinuxError::from_syscall(ret)) }
    }

    /// Gets the current time from the specified clock
    pub fn clock_gettime(clock_id: LinuxClock) -> LinuxResult<LinuxTimespec> {
        let mut tp = LinuxTimespec::default();
        let ret = unsafe { Self::sys_clock_gettime(clock_id, tp.as_mut_ptr()) };
        is![ret == 0, Ok(tp), Err(LinuxError::from_syscall(ret))]
    }

    /// Suspends execution of calling thread for the given `duration`.
    pub fn sleep(duration: Duration) -> LinuxResult<()> {
        let mut req = LinuxTimespec::with_saturating_duration(duration);
        let mut rem = LinuxTimespec::default();
        loop {
            let n = unsafe { Linux::sys_nanosleep(req.as_ptr(), rem.as_mut_ptr()) };
            if n == 0 {
                break Ok(()); // Success
            } else if n == -ERRNO::EINTR {
                req = rem; // Retry with remaining time
                continue;
            } else {
                // Actual error
                return Err(LinuxError::from_syscall(n));
            }
        }
    }
    /// Suspends execution of calling thread for the given `milliseconds`.
    pub fn sleep_ms(milliseconds: u64) -> LinuxResult<()> {
        Linux::sleep(Duration::from_millis(milliseconds))
    }
}
