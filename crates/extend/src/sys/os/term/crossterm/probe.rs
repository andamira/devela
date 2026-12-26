//
//! The I/O of a [`TermProbe`], before Crossterm reads the replies.
//

use devela::{Io, IoError, IoErrorKind, IoResult, IoWrite, TermProbe};
use std::io::IsTerminal;

/// Whether the replies to what's written to stdout arrive on stdin.
pub(super) fn is_terminal() -> bool {
    Io::stdin().is_terminal() && Io::stdout().is_terminal()
}

/// Writes the queries and feeds the replies to the `probe`, collecting the `typed` bytes.
///
/// The terminal must be in raw mode.
pub(super) fn exchange(probe: &mut TermProbe, typed: &mut Vec<u8>) -> IoResult<()> {
    const TIMEOUT_MS: libc::c_int = 500;
    let mut out = Io::stdout().lock();
    out.write_all(probe.query())?;
    out.flush()?;

    // Reads one byte at a time, so as to leave for Crossterm what comes after the replies.
    while !probe.is_done() {
        let mut fd = libc::pollfd {
            fd: libc::STDIN_FILENO,
            events: libc::POLLIN,
            revents: 0,
        };
        let mut byte = 0_u8;
        // SAFETY: passes a single valid `pollfd`.
        let mut n = unsafe { libc::poll(&mut fd, 1, TIMEOUT_MS) } as isize;
        if n > 0 {
            // SAFETY: reads at most one byte into a valid `u8`.
            n = unsafe { libc::read(libc::STDIN_FILENO, (&raw mut byte).cast(), 1) };
            if n > 0 {
                typed.extend_from_slice(probe.feed(byte));
                continue;
            }
        }
        if n < 0 {
            let error = IoError::last_os_error();
            if error.kind() == IoErrorKind::Interrupted {
                continue;
            }
            return Err(error);
        }
        break; // timeout or end of input
    }
    if !probe.is_done() {
        typed.extend_from_slice(probe.finish());
    }
    Ok(())
}
