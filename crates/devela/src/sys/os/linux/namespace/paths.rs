//
//! Initial environment, directory traversal and file replacement without std.
//

use crate::{CStr, LINUX_AT, LINUX_SYS, Linux, LinuxError, LinuxOpenOptions, LinuxResult, is};

const CWD: usize = LINUX_AT::FDCWD as usize;

fn check(n: isize) -> LinuxResult<()> {
    if n < 0 { Err(LinuxError::from_syscall(n)) } else { Ok(()) }
}

impl Linux {
    /// Reads one initial environment variable from Linux procfs, without its trailing NUL.
    ///
    /// An empty value is distinct from a missing variable. Returns an error when the
    /// value does not fit. Later changes to the process environment are not reflected.
    pub fn initial_env<'a>(name: &[u8], out: &'a mut [u8]) -> LinuxResult<Option<&'a [u8]>> {
        if name.is_empty() || name.contains(&0) || name.contains(&b'=') {
            return Err(LinuxError::Other("invalid variable name"));
        }
        let mut file = Self::open_fd(c"/proc/self/environ", LinuxOpenOptions::read_only())?;
        let mut buf = [0; 1024];
        let (mut pos, mut matches) = (0, true);
        loop {
            let n = file.read_raw(&mut buf)?;
            is! { n == 0, return Ok(None) }
            for &b in &buf[..n] {
                if b == 0 {
                    if matches && pos > name.len() {
                        return Ok(Some(&out[..pos - name.len() - 1]));
                    }
                    (pos, matches) = (0, true);
                } else if matches {
                    if pos <= name.len() {
                        matches = b == name.get(pos).copied().unwrap_or(b'=');
                    } else {
                        let dest = out
                            .get_mut(pos - name.len() - 1)
                            .ok_or(LinuxError::Other("environment buffer too small"))?;
                        *dest = b;
                    }
                    pos += 1;
                }
            }
        }
    }

    /// Creates one directory, subject to the process umask.
    pub fn make_dir(path: &CStr, mode: u32) -> LinuxResult<()> {
        // SAFETY: path is terminated and lives through the call.
        check(unsafe {
            Self::syscall3(LINUX_SYS::MKDIRAT, CWD, path.as_ptr() as usize, mode as usize)
        })
    }

    /// Replaces the destination by renaming a file on the same filesystem.
    pub fn rename_path(from: &CStr, to: &CStr) -> LinuxResult<()> {
        // SAFETY: both paths are terminated and live through the call.
        check(unsafe {
            Self::syscall5(
                LINUX_SYS::RENAMEAT2,
                CWD,
                from.as_ptr() as usize,
                CWD,
                to.as_ptr() as usize,
                0,
            )
        })
    }

    /// Removes a directory entry other than a directory.
    pub fn unlink_file(path: &CStr) -> LinuxResult<()> {
        // SAFETY: path is terminated and lives through the call.
        check(unsafe { Self::syscall3(LINUX_SYS::UNLINKAT, CWD, path.as_ptr() as usize, 0) })
    }

    /// Visits the names immediately inside a directory, excluding dot and dot-dot.
    pub fn visit_dir(path: &CStr, mut visit: impl FnMut(&[u8])) -> LinuxResult<()> {
        let dir = Self::open_fd(path, LinuxOpenOptions::read_only().directory())?;
        let mut buf = [0_u8; 4096];
        loop {
            // SAFETY: the live directory descriptor and writable buffer span this call.
            let n = unsafe {
                Self::syscall3(
                    LINUX_SYS::GETDENTS64,
                    dir.as_raw() as usize,
                    buf.as_mut_ptr() as usize,
                    buf.len(),
                )
            };
            check(n)?;
            is! { n == 0, return Ok(()) }
            let bad = LinuxError::Other("invalid directory entry");
            let mut rows = buf.get(..n as usize).ok_or(bad)?;
            while !rows.is_empty() {
                // linux_dirent64 has a fixed 19-byte prefix, including d_type.
                is! { rows.len() < 20, return Err(bad) }
                let len = usize::from(u16::from_ne_bytes([rows[16], rows[17]]));
                let field = rows.get(19..len).ok_or(bad)?;
                let end = field.iter().position(|&b| b == 0).ok_or(bad)?;
                let name = &field[..end];
                if name != b"." && name != b".." {
                    visit(name);
                }
                rows = &rows[len..];
            }
        }
    }
}

#[test]
#[cfg(target_os = "linux")]
fn environment_and_directory_names() {
    let mut buffer = [0; 4096];
    assert!(Linux::initial_env(b"BAD=NAME", &mut buffer).is_err());
    let mut found = false;
    Linux::visit_dir(c"/proc/self", |name| found |= name == b"environ").unwrap();
    assert!(found);
}
