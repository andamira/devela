// devela::sys::os::linux::namespace::socket
//
//! Safe methods for sockets.
//

use crate::{CStr, LINUX_ERRNO as ERRNO, Linux, LinuxError, LinuxFd, LinuxResult, is};

const AF_UNIX: u16 = 1;
const SOCK_STREAM: i32 = 1;
const SOCK_CLOEXEC: i32 = 0o2_000_000;
const MSG_DONTWAIT: i32 = 0x40;
const MSG_NOSIGNAL: i32 = 0x4000;

/// The address of a Unix socket.
#[repr(C)]
struct SockaddrUn {
    family: u16,
    path: [u8; 108],
}

/// # Socket-related methods.
impl Linux {
    /// Connects a close-on-exec stream socket to the Unix socket in `path`.
    ///
    /// # Errors
    /// Returns [`LinuxError`] if the path is empty or too long, or if it can't connect.
    pub fn connect_unix(path: &CStr) -> LinuxResult<LinuxFd> {
        let bytes = path.to_bytes_with_nul();
        let mut address = SockaddrUn { family: AF_UNIX, path: [0; 108] };
        is! { bytes.len() < 2 || bytes.len() > address.path.len(),
        return Err(LinuxError::Other("invalid socket path")) }
        address.path[..bytes.len()].copy_from_slice(bytes);
        // SAFETY: there are no pointers.
        let fd = unsafe { Self::sys_socket(AF_UNIX.into(), SOCK_STREAM | SOCK_CLOEXEC, 0) };
        is! { fd < 0, return Err(LinuxError::from_syscall(fd as isize)) }
        // SAFETY: a new descriptor, owned by nothing else.
        let fd = unsafe { LinuxFd::from_raw(fd) };
        let len = size_of::<u16>() + bytes.len();
        // SAFETY: the address is initialized, and `len` doesn't exceed it.
        let n = unsafe { Self::sys_connect(fd.as_raw(), (&raw const address).cast(), len) };
        is! { n < 0, return Err(LinuxError::from_syscall(n)) }
        Ok(fd)
    }

    /// Sends all the bytes through a connected socket.
    ///
    /// Unlike writing, it doesn't raise `SIGPIPE` if the other end has closed.
    ///
    /// # Errors
    /// Returns [`LinuxError`] if it can't send them.
    pub fn send_socket_all(fd: i32, mut buf: &[u8]) -> LinuxResult<()> {
        while !buf.is_empty() {
            // SAFETY: the buffer is valid for its length, and there's no address.
            let n = unsafe {
                Self::sys_sendto(fd, buf.as_ptr(), buf.len(), MSG_NOSIGNAL, core::ptr::null(), 0)
            };
            is! { n == -ERRNO::EINTR, continue }
            is! { n < 0, return Err(LinuxError::from_syscall(n)) }
            is! { n == 0, return Err(LinuxError::Other("send returned zero")) }
            buf = &buf[n as usize..];
        }
        Ok(())
    }

    /// Receives bytes from a connected socket, waiting for them when `wait` is true.
    ///
    /// Returns `None` if there aren't any yet, and `Some(0)` if the other end has closed.
    ///
    /// # Errors
    /// Returns [`LinuxError`] if it can't receive.
    pub fn recv_socket(fd: i32, buf: &mut [u8], wait: bool) -> LinuxResult<Option<usize>> {
        let flags = is! { wait, 0, MSG_DONTWAIT };
        loop {
            // SAFETY: the buffer is valid for its length, and the address isn't asked for.
            let n = unsafe {
                let none = core::ptr::null_mut();
                Self::sys_recvfrom(fd, buf.as_mut_ptr(), buf.len(), flags, none, none.cast())
            };
            is! { n >= 0, return Ok(Some(n as usize)) }
            is! { n == -ERRNO::EAGAIN, return Ok(None) }
            is! { n != -ERRNO::EINTR, return Err(LinuxError::from_syscall(n)) }
        }
    }
}
