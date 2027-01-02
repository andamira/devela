//
//! Defines [`LinuxSeekFrom`].
//

use crate::c_off_t;
#[crate::macro_apply(crate::_linux_syscall)]
use crate::{LINUX_SEEK, c_int};

#[doc = crate::_tags!(linux fs)]
/// A Linux file-positioning directive.
#[doc = crate::_doc_meta!{
    location("sys/os/linux/io", enum LinuxSeekFrom),
    test_size_of2(LinuxSeekFrom = {
        64: 16 align 8, 32: 16 align 8, 32a4: 12 align 4,
    }; niche Option),
}]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinuxSeekFrom {
    /// Seek from the start of the file.
    Start(c_off_t),

    /// Seek from the current file position.
    Current(c_off_t),

    /// Seek from the end of the file.
    End(c_off_t),

    /// Seek to the next data region at or after the offset.
    Data(c_off_t),

    /// Seek to the next hole at or after the offset.
    Hole(c_off_t),
}

#[crate::macro_apply(crate::_linux_syscall)]
impl LinuxSeekFrom {
    /// Returns the raw Linux `offset` and `whence`.
    pub(crate) const fn raw(self) -> (c_off_t, c_int) {
        match self {
            Self::Start(offset) => (offset, LINUX_SEEK::SET),
            Self::Current(offset) => (offset, LINUX_SEEK::CUR),
            Self::End(offset) => (offset, LINUX_SEEK::END),
            Self::Data(offset) => (offset, LINUX_SEEK::DATA),
            Self::Hole(offset) => (offset, LINUX_SEEK::HOLE),
        }
    }
}
