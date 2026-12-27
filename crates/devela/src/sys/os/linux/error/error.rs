//
//! Typed Linux error model.
//!
//! Defines [`LinuxError`] and [`LinuxResult`], providing a structured representation
//! of Linux-related failures and mappings to and from standard I/O error types.
//
// TOC
// - type LinuxResult
// - enum LinuxError
// - impl Error & Display
// - impl From/Into IoError
// - impl From Overflow
// - to LINUX_EXIT

use crate::{
    Display, Error, FmtResult, Formatter, IoError, IoErrorKind, LINUX_ERRNO as ERRNO,
    LINUX_EXIT as EXIT, Overflow, is,
};

#[doc = crate::_tags!(linux result)]
/// The return type for Linux-related functions that can fail.
#[doc = crate::_doc_meta!{
    location("sys/os/linux", type LinuxResult),
}]
pub type LinuxResult<T> = crate::Result<T, LinuxError>;

#[doc = crate::_tags!(linux error_composite)]
/// Represents a Linux-related error.
#[doc = crate::_doc_meta!{
    location("sys/os/linux", enum LinuxError),
    #[cfg(target_pointer_width = "32")]
    test_size_of(LinuxError = 12|96; niche Option),
    #[cfg(target_pointer_width = "64")]
    test_size_of(LinuxError = 24|192; niche Option),
}]
/// Encapsulates errors that can occur when interacting with Linux syscalls or
/// performing Linux-specific operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinuxError {
    /// An error reported by the system, containing a positive [`LINUX_ERRNO`][ERRNO] code.
    ///
    /// Use [`from_syscall`][Self::from_syscall] with the negative result of a system call.
    ///
    /// This wraps error codes from:
    /// - Failed system calls (when they return -1 and set errno)
    /// - Standard library functions that follow errno conventions
    /// - Other OS interfaces using the same error numbering
    Sys(isize),
    /// No input was available (e.g., when reading from stdin).
    NoInput,
    /// The input was not a valid UTF-8 sequence.
    InvalidUtf8,
    /// A custom error with a static string message.
    Other(&'static str),
}

impl Error for LinuxError {}
impl Display for LinuxError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        match self {
            LinuxError::Sys(errno) => match Self::describe(*errno) {
                Some(text) => write!(f, "{text} (ERRNO:{errno})"),
                None => write!(f, "System error ERRNO:{errno}."),
            },
            LinuxError::NoInput => f.write_str("No input available"),
            LinuxError::InvalidUtf8 => f.write_str("Invalid UTF-8 data"),
            LinuxError::Other(s) => f.write_str(s),
        }
    }
}

macro_rules! _match_linux_to_io {
    ($self:ident) => {
        match $self {
            LinuxError::Sys(errno) => {
                let kind = match errno {
                    ERRNO::EPERM => IoErrorKind::PermissionDenied,
                    ERRNO::ENOENT => IoErrorKind::NotFound,
                    ERRNO::EINTR => IoErrorKind::Interrupted,
                    ERRNO::EIO => IoErrorKind::Other,
                    ERRNO::ENXIO => IoErrorKind::NotFound,
                    ERRNO::EAGAIN => IoErrorKind::WouldBlock,
                    ERRNO::ENOMEM => IoErrorKind::OutOfMemory,
                    ERRNO::EACCES => IoErrorKind::PermissionDenied,
                    ERRNO::EFAULT => IoErrorKind::InvalidInput,
                    ERRNO::EBUSY => IoErrorKind::ResourceBusy,
                    ERRNO::EEXIST => IoErrorKind::AlreadyExists,
                    ERRNO::ENOTDIR => IoErrorKind::NotADirectory,
                    ERRNO::EISDIR => IoErrorKind::IsADirectory,
                    ERRNO::EINVAL => IoErrorKind::InvalidInput,
                    ERRNO::ENOSPC => IoErrorKind::StorageFull,
                    ERRNO::EROFS => IoErrorKind::ReadOnlyFilesystem,
                    ERRNO::EMLINK => IoErrorKind::TooManyLinks,
                    ERRNO::EPIPE => IoErrorKind::BrokenPipe,
                    ERRNO::EDOM => IoErrorKind::InvalidInput,
                    ERRNO::ERANGE => IoErrorKind::InvalidInput,
                    ERRNO::EDEADLK => IoErrorKind::Deadlock,
                    ERRNO::ENAMETOOLONG => IoErrorKind::InvalidFilename,
                    ERRNO::ENOLCK => IoErrorKind::ResourceBusy,
                    ERRNO::ENOSYS => IoErrorKind::Unsupported,
                    ERRNO::ENOTEMPTY => IoErrorKind::DirectoryNotEmpty,
                    // WAIT:1.?? [io_error_more](https://github.com/rust-lang/rust/issues/86442)
                    // ERRNO::ELOOP => IoErrorKind::FilesystemLoop,
                    ERRNO::ENODEV => IoErrorKind::NotFound,
                    ERRNO::ETIMEDOUT => IoErrorKind::TimedOut,
                    ERRNO::EXDEV => IoErrorKind::CrossesDevices,
                    ERRNO::ETXTBSY => IoErrorKind::ExecutableFileBusy,
                    _ => IoErrorKind::Other,
                };
                IoError::new(kind, "system call failed")
            }
            LinuxError::NoInput => IoError::new(IoErrorKind::UnexpectedEof, "no input available"),
            LinuxError::InvalidUtf8 => IoError::new(IoErrorKind::InvalidData, "invalid UTF-8 data"),
            LinuxError::Other(s) => IoError::new(IoErrorKind::Other, s),
        }
    };
}
macro_rules! _match_io_to_linux {
    ($err:ident) => {
        match $err.kind() {
            IoErrorKind::PermissionDenied => LinuxError::Sys(ERRNO::EACCES),
            IoErrorKind::NotFound => LinuxError::Sys(ERRNO::ENOENT),
            IoErrorKind::Interrupted => LinuxError::Sys(ERRNO::EINTR),
            IoErrorKind::WouldBlock => LinuxError::Sys(ERRNO::EAGAIN),
            IoErrorKind::OutOfMemory => LinuxError::Sys(ERRNO::ENOMEM),
            IoErrorKind::InvalidInput => LinuxError::Sys(ERRNO::EINVAL),
            IoErrorKind::StorageFull => LinuxError::Sys(ERRNO::ENOSPC),
            IoErrorKind::BrokenPipe => LinuxError::Sys(ERRNO::EPIPE),
            IoErrorKind::UnexpectedEof => LinuxError::NoInput,
            IoErrorKind::InvalidData => LinuxError::InvalidUtf8,
            _ => LinuxError::Sys(ERRNO::EIO), // Default to "I/O error"
        }
    };
}
#[rustfmt::skip]
impl LinuxError {
    /// Returns the error of a failed system call, from its negative `result`.
    #[must_use]
    pub const fn from_syscall(result: isize) -> LinuxError {
        debug_assert!(result < 0);
        LinuxError::Sys(-result)
    }

    /// Returns what the most usual codes mean, with the words of the C library.
    const fn describe(errno: isize) -> Option<&'static str> {
        Some(match errno {
            ERRNO::EPERM => "Operation not permitted",
            ERRNO::ENOENT => "No such file or directory",
            ERRNO::ESRCH => "No such process",
            ERRNO::EINTR => "Interrupted system call",
            ERRNO::EIO => "Input/output error",
            ERRNO::ENXIO => "No such device or address",
            ERRNO::EBADF => "Bad file descriptor",
            ERRNO::EAGAIN => "Resource temporarily unavailable",
            ERRNO::ENOMEM => "Cannot allocate memory",
            ERRNO::EACCES => "Permission denied",
            ERRNO::EBUSY => "Device or resource busy",
            ERRNO::EEXIST => "File exists",
            ERRNO::EXDEV => "Invalid cross-device link",
            ERRNO::ENODEV => "No such device",
            ERRNO::ENOTDIR => "Not a directory",
            ERRNO::EISDIR => "Is a directory",
            ERRNO::EINVAL => "Invalid argument",
            ERRNO::ENOTTY => "Inappropriate ioctl for device",
            ERRNO::ENOSPC => "No space left on device",
            ERRNO::EROFS => "Read-only file system",
            ERRNO::EPIPE => "Broken pipe",
            ERRNO::ENAMETOOLONG => "File name too long",
            ERRNO::ENOSYS => "Function not implemented",
            ERRNO::ENOTEMPTY => "Directory not empty",
            ERRNO::ETIMEDOUT => "Connection timed out",
            _ => return None,
        })
    }

    /// Converts `LinuxError` to `IoError`.
    ///
    /// This will only be *const* if the `std` feature is **disabled**,
    /// because `std::io::Error::new` is not *const*.
    #[cfg(feature = "std")]
    pub fn to_io(self) -> IoError { _match_linux_to_io!(self) }
    /// Converts `LinuxError` to `IoError`.
    #[cfg(not(feature = "std"))]
    pub const fn to_io(self) -> IoError { _match_linux_to_io!(self) }

    /// Converts `IoError` to `LinuxError`.
    ///
    /// This will only be *const* if the `std` feature is **disabled**,
    /// because `std::io::Error::kind` is not *const*.
    #[cfg(feature = "std")]
    pub fn from_io(err: IoError) -> LinuxError { _match_io_to_linux!(err) }
    /// Converts `IoError` to `LinuxError`.
    #[cfg(not(feature = "std"))]
    pub const fn from_io(err: IoError) -> LinuxError { _match_io_to_linux!(err) }
}
impl From<LinuxError> for IoError {
    fn from(err: LinuxError) -> Self {
        err.to_io()
    }
}
impl From<IoError> for LinuxError {
    fn from(err: IoError) -> Self {
        LinuxError::from_io(err)
    }
}

impl From<Overflow> for LinuxError {
    fn from(_err: Overflow) -> Self {
        LinuxError::Other("Overflow.")
    }
}

impl LinuxError {
    /// Convert the error to [`LINUX_EXIT`][EXIT] with guaranteed valid value (0..=255).
    ///
    /// Invalid values are converted to `INTERNAL_ERROR`.
    pub const fn to_exit_code(self) -> i32 {
        let code = self.to_raw_exit_code();
        is![code >= EXIT::SUCCESS && code <= EXIT::MAX, code, EXIT::INTERNAL_ERROR]
    }

    /// Convert the error to [`LINUX_EXIT`][EXIT] without validation.
    pub const fn to_raw_exit_code(self) -> i32 {
        match self {
            LinuxError::Sys(errno) => {
                match errno {
                    ERRNO::EPERM => EXIT::NOPERM,
                    ERRNO::ENOENT => EXIT::NOINPUT,
                    ERRNO::EACCES => EXIT::NOPERM,
                    ERRNO::EINVAL => EXIT::USAGE,
                    ERRNO::ENOSYS => EXIT::SOFTWARE,
                    ERRNO::ENOMEM => EXIT::OSERR,
                    ERRNO::EIO => EXIT::IOERR,
                    ERRNO::ENFILE | ERRNO::EMFILE => EXIT::OSFILE,
                    ERRNO::EEXIST => EXIT::CANTCREAT,
                    ERRNO::ENOTDIR => EXIT::DATAERR,
                    ERRNO::EISDIR => EXIT::DATAERR,
                    ERRNO::ETIMEDOUT => EXIT::TEMPFAIL,
                    // Add other specific mappings as needed
                    _ => EXIT::OSERR,
                }
            }
            LinuxError::NoInput => EXIT::NOINPUT,
            LinuxError::InvalidUtf8 => EXIT::DATAERR,
            LinuxError::Other(_s) => EXIT::FAILURE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_syscall() {
        let err = LinuxError::from_syscall(-ERRNO::ENOENT);
        assert_eq![err, LinuxError::Sys(ERRNO::ENOENT)];
        assert_eq![err.to_io().kind(), IoErrorKind::NotFound];
        assert_eq![LinuxError::from_io(err.to_io()), err];
        assert_eq![err.to_exit_code(), EXIT::NOINPUT];
    }
    #[test]
    fn described() {
        assert_eq![LinuxError::describe(ERRNO::ENOENT), Some("No such file or directory")];
        assert_eq![LinuxError::describe(0), None];
    }
}
