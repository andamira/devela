//
//! Defines [`LinuxProcessStatus`].
//

use crate::c_int;

#[doc = crate::_tags!(linux concurrency abi)]
/// How a child process ended, stopped or continued.
#[doc = crate::_doc_meta!{
    location("sys/os/linux/process", struct LinuxProcessStatus),
    test_size_of2(LinuxProcessStatus = 4 align 4; niche !Option),
}]
///
/// It decodes the status written by [`wait4`].
///
/// [`wait4`]: https://www.man7.org/linux/man-pages/man2/wait4.2.html
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LinuxProcessStatus {
    raw: c_int,
}

#[rustfmt::skip]
impl LinuxProcessStatus {
    /// Returns a status from its raw encoding.
    pub const fn from_raw(raw: c_int) -> Self { Self { raw } }
    /// Returns the raw encoding.
    #[must_use]
    pub const fn as_raw(self) -> c_int { self.raw }

    /// Returns whether the process exited with a code of 0.
    #[must_use]
    pub const fn is_success(self) -> bool { self.raw == 0 }

    /// Returns the exit code, if the process exited by itself.
    #[must_use]
    pub const fn exit_code(self) -> Option<u8> {
        if self.raw & 0x7f == 0 { Some((self.raw >> 8) as u8) } else { None }
    }
    /// Returns the number of the signal that killed the process, if one did.
    #[must_use]
    pub const fn kill_signal(self) -> Option<c_int> {
        let signal = self.raw & 0x7f;
        if signal != 0 && signal != 0x7f { Some(signal) } else { None }
    }
    /// Returns whether the process was killed by a signal and dumped its core.
    #[must_use]
    pub const fn has_core_dump(self) -> bool {
        self.kill_signal().is_some() && self.raw & 0x80 != 0
    }
    /// Returns the number of the signal that stopped the process, if it's stopped.
    #[must_use]
    pub const fn stop_signal(self) -> Option<c_int> {
        if self.raw & 0xff == 0x7f { Some((self.raw >> 8) & 0xff) } else { None }
    }
    /// Returns whether the process was continued after being stopped.
    #[must_use]
    pub const fn is_continued(self) -> bool { self.raw == 0xffff }
}

#[cfg(test)]
mod tests {
    use super::LinuxProcessStatus as S;

    #[test]
    fn process_status() {
        let all = |s: S| (s.exit_code(), s.kill_signal(), s.stop_signal(), s.is_continued());
        assert_eq![all(S::from_raw(0)), (Some(0), None, None, false)];
        assert_eq![all(S::from_raw(255 << 8)), (Some(255), None, None, false)];
        assert_eq![all(S::from_raw(9)), (None, Some(9), None, false)];
        assert_eq![all(S::from_raw(11 | 0x80)), (None, Some(11), None, false)];
        assert_eq![all(S::from_raw(19 << 8 | 0x7f)), (None, None, Some(19), false)];
        assert_eq![all(S::from_raw(0xffff)), (None, None, None, true)];
        assert![S::from_raw(0).is_success() && !S::from_raw(1 << 8).is_success()];
        assert![S::from_raw(11 | 0x80).has_core_dump() && !S::from_raw(11).has_core_dump()];
    }
}
