//
//! One-shot monotonic timers registered on the activity's main looper.
//

use crate::{Duration, Ptr, c_int, c_long, c_void};

const MONOTONIC: c_int = 1;
const NONBLOCK: c_int = 0x800;
const CLOEXEC: c_int = 0x80000;
pub(super) const INPUT: c_int = 1;

// Bionic uses C long for time_t and tv_nsec on both supported pointer widths.
#[repr(C)]
struct Timespec {
    seconds: c_long,
    nanos: c_long,
}
#[repr(C)]
struct Itimerspec {
    interval: Timespec,
    value: Timespec,
}

#[link(name = "android")]
unsafe extern "C" {
    fn ALooper_forThread() -> *mut c_void;
    fn ALooper_addFd(
        looper: *mut c_void,
        fd: c_int,
        ident: c_int,
        events: c_int,
        callback: unsafe extern "C" fn(c_int, c_int, *mut c_void) -> c_int,
        data: *mut c_void,
    ) -> c_int;
    fn ALooper_removeFd(looper: *mut c_void, fd: c_int) -> c_int;
}
unsafe extern "C" {
    fn timerfd_create(clock: c_int, flags: c_int) -> c_int;
    fn timerfd_settime(
        fd: c_int,
        flags: c_int,
        value: *const Itimerspec,
        old: *mut Itimerspec,
    ) -> c_int;
    fn read(fd: c_int, buffer: *mut c_void, len: usize) -> isize;
    fn close(fd: c_int) -> c_int;
}

pub(super) struct Timer {
    looper: *mut c_void,
    fd: c_int,
}

impl Timer {
    // SAFETY: the calling main looper must outlive the registration. Data is an opaque
    // host ID, never a borrowed pointer to an activity.
    pub(super) unsafe fn attach(
        callback: unsafe extern "C" fn(c_int, c_int, *mut c_void) -> c_int,
        data: *mut c_void,
    ) -> Option<Self> {
        let looper = unsafe { ALooper_forThread() };
        if looper.is_null() {
            return None;
        }
        let fd = unsafe { timerfd_create(MONOTONIC, NONBLOCK | CLOEXEC) };
        if fd < 0 {
            return None;
        }
        if unsafe { ALooper_addFd(looper, fd, -1, INPUT, callback, data) } != 1 {
            unsafe { close(fd) };
            return None;
        }
        Some(Self { looper, fd })
    }

    pub(super) fn schedule(&self, delay: Option<Duration>) -> bool {
        let value = match delay {
            None => Timespec { seconds: 0, nanos: 0 },
            Some(delay) => {
                let Ok(seconds) = c_long::try_from(delay.as_secs()) else { return false };
                let nanos = if delay.is_zero() { 1 } else { delay.subsec_nanos() as c_long };
                Timespec { seconds, nanos }
            }
        };
        let spec = Itimerspec { interval: Timespec { seconds: 0, nanos: 0 }, value };
        unsafe { timerfd_settime(self.fd, 0, &spec, Ptr::null_mut()) == 0 }
    }

    // Nonblocking: a previously queued looper response may be stale after rearming.
    pub(super) fn expired(&self, fd: c_int) -> bool {
        if fd != self.fd {
            return false;
        }
        let mut count = 0u64;
        unsafe { read(fd, (&mut count as *mut u64).cast(), 8) == 8 }
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        unsafe {
            ALooper_removeFd(self.looper, self.fd);
            close(self.fd);
        }
    }
}
