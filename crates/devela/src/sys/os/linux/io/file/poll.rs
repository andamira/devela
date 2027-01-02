//
//! Defines [`LinuxPollFd`].
//

use crate::{c_int, c_short};

#[doc = crate::_tags!(linux fs io abi)]
/// A file descriptor to be polled, with its requested and returned events.
#[doc = crate::_doc_meta!{
    location("sys/os/linux/io", struct LinuxPollFd),
    test_size_of2(LinuxPollFd = 8 align 4),
}]
///
/// Represents the [`pollfd`] structure.
///
/// [`pollfd`]: https://www.man7.org/linux/man-pages/man2/poll.2.html
#[repr(C)]
#[must_use]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LinuxPollFd {
    /// The file descriptor. A negative one is ignored.
    pub fd: c_int,
    /// The requested events.
    pub events: c_short,
    /// The returned events, written by the kernel.
    pub revents: c_short,
}

/// # Events
impl LinuxPollFd {
    /// There's data to read.
    pub const IN: c_short = 0x1;
    /// There's an exceptional condition, like out-of-band data.
    pub const PRI: c_short = 0x2;
    /// Writing is possible.
    pub const OUT: c_short = 0x4;
    /// An error condition. Only returned.
    pub const ERR: c_short = 0x8;
    /// The other end hung up. Only returned.
    pub const HUP: c_short = 0x10;
    /// The descriptor isn't open. Only returned.
    pub const NVAL: c_short = 0x20;
}

/// # Methods
impl LinuxPollFd {
    /// Returns a new `LinuxPollFd` that requests the given `events`.
    pub const fn new(fd: c_int, events: c_short) -> Self {
        Self { fd, events, revents: 0 }
    }
    /// Returns whether any of the given `events` was returned.
    #[must_use]
    pub const fn returned(self, events: c_short) -> bool {
        self.revents & events != 0
    }
}
