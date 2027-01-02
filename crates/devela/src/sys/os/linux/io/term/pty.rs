//
//! Defines [`LinuxPty`].
//

use crate::{
    CStr, FdRaw, IoRead, IoResult, IoWrite, LINUX_ERRNO, LINUX_IOCTL, Linux, LinuxError, LinuxFd,
    LinuxOpenOptions, LinuxResult, LinuxTermios, LinuxTermiosInputFlags, TermSize, c_int,
};
#[cfg(feature = "process")]
use crate::{LINUX_F_CMD, LINUX_SIGNAL, LINUX_SYS, LinuxArgs, LinuxProcess, c_char, is};

#[doc = crate::_tags!(linux term io)]
/// A pseudoterminal, for running programs that expect a terminal.
#[doc = crate::_doc_meta!{
    location("sys/os/linux/io", struct LinuxPty),
    test_size_of2(LinuxPty = 4 align 4; niche !Option),
}]
/// This is the side of the terminal emulator (the *master*): it reads what the program
/// prints, and writes what the user types. The program runs on the other side.
///
/// Run them with [`spawn`][Self::spawn], which needs the `process` feature,
/// or by giving them the descriptor from [`open_terminal`][Self::open_terminal].
///
/// Dropping it hangs up the terminal, which sends `SIGHUP` to its foreground programs.
#[must_use]
#[derive(Debug)]
pub struct LinuxPty {
    fd: LinuxFd,
}

impl LinuxPty {
    /// Opens a new pseudoterminal with the given window size.
    ///
    /// It starts with the default modes of the kernel, plus UTF-8 line editing.
    pub fn open(size: TermSize) -> LinuxResult<Self> {
        let options = LinuxOpenOptions::read_write().noctty();
        let pty = Self { fd: Linux::open_fd(c"/dev/ptmx", options)? };
        let mut lock: c_int = 0;
        pty.ioctl(LINUX_IOCTL::TIOCSPTLCK, &mut lock)?;
        let mut state = LinuxTermios::read_state_fd(pty.as_raw())?;
        state.insert_input_flags(LinuxTermiosInputFlags::IUTF8);
        state.write_state_fd(pty.as_raw())?;
        pty.set_size(size)?;
        Ok(pty)
    }

    /// Returns the raw file descriptor, for polling it.
    #[must_use]
    pub const fn as_raw(&self) -> FdRaw {
        self.fd.as_raw()
    }
    /// Returns the number of the terminal, which is `/dev/pts/<number>`.
    pub fn number(&self) -> LinuxResult<u32> {
        let mut number: c_int = 0;
        self.ioctl(LINUX_IOCTL::TIOCGPTN, &mut number)?;
        Ok(number as u32)
    }

    /// Returns the window size.
    pub fn size(&self) -> LinuxResult<TermSize> {
        LinuxTermios::read_window_size_fd(self.as_raw())
    }
    /// Sets the window size.
    ///
    /// When it changes, the foreground programs receive `SIGWINCH`.
    pub fn set_size(&self, size: TermSize) -> LinuxResult<()> {
        LinuxTermios::write_window_size_fd(self.as_raw(), size)
    }

    /// Reads what the programs have printed.
    ///
    /// Returns 0 when no program has the terminal open anymore.
    pub fn read_raw(&mut self, buf: &mut [u8]) -> LinuxResult<usize> {
        match self.fd.read_raw(buf) {
            // How Linux reports that the other side is closed.
            Err(LinuxError::Sys(n)) if n == LINUX_ERRNO::EIO => Ok(0),
            result => result,
        }
    }
    /// Writes bytes as if they were typed.
    pub fn write_raw(&mut self, buf: &[u8]) -> LinuxResult<usize> {
        self.fd.write_raw(buf)
    }
    /// Writes all the bytes as if they were typed.
    ///
    /// It can block while the program doesn't read them.
    pub fn write_all_raw(&mut self, buf: &[u8]) -> LinuxResult<()> {
        self.fd.write_all_raw(buf)
    }

    /// Opens the side of the programs (the *slave*).
    ///
    /// [`read_raw`][Self::read_raw] doesn't return 0 while it's open.
    pub fn open_terminal(&self) -> LinuxResult<LinuxFd> {
        const PREFIX: &[u8] = b"/dev/pts/";
        let mut path = [0; PREFIX.len() + 11]; // 10 digits and a NUL
        path[..PREFIX.len()].copy_from_slice(PREFIX);
        let mut number = self.number()?;
        let digits = number.checked_ilog10().unwrap_or(0) as usize + 1;
        for byte in path[PREFIX.len()..][..digits].iter_mut().rev() {
            *byte = b'0' + (number % 10) as u8;
            number /= 10;
        }
        let path = CStr::from_bytes_until_nul(&path)
            .map_err(|_| LinuxError::Other("invalid terminal path"))?;
        Linux::open_fd(path, LinuxOpenOptions::read_write().noctty())
    }

    /// Runs the program at `path` in this terminal.
    ///
    /// The program leads a new session controlled by the terminal, which is also its
    /// standard input, output and error. It doesn't search `path` in `PATH`.
    /// By convention the first of the `args` is the name of the program.
    ///
    /// The program inherits the working directory, the ignored signals except `SIGPIPE`,
    /// and any descriptor that isn't close-on-exec.
    ///
    /// # Errors
    /// Returns an error if the program couldn't be started, like `ENOENT` if it's missing.
    ///
    /// # Examples
    /// ```no_run
    /// use devela::{LinuxArgs, LinuxPty, TermSize};
    ///
    /// let mut pty = LinuxPty::open(TermSize::new((24, 80), (0, 0)))?;
    /// let args = LinuxArgs::<3>::from_slice(&[c"sh", c"-c", c"tty; stty size"])?;
    /// let env = LinuxArgs::<1>::from_slice(&[c"TERM=xterm-256color"])?;
    /// let mut child = pty.spawn(c"/bin/sh", &args, &env)?;
    ///
    /// let mut buf = [0; 1024];
    /// loop {
    ///     match pty.read_raw(&mut buf)? {
    ///         0 => break,
    ///         n => { /* interpret buf[..n] */ }
    ///     }
    /// }
    /// assert![child.wait()?.is_success()];
    /// # Ok::<(), devela::LinuxError>(())
    /// ```
    #[cfg(feature = "process")]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "process")))]
    pub fn spawn<const ARGS: usize, const ENV: usize>(
        &self,
        path: &CStr,
        args: &LinuxArgs<'_, ARGS>,
        env: &LinuxArgs<'_, ENV>,
    ) -> LinuxResult<LinuxProcess> {
        let terminal = above_stdio(self.open_terminal()?)?;
        // The child reports why it failed. If it doesn't, `execve` closes its end.
        let (report, child_report) = Linux::pipe_fd()?.into_inner();
        let child_report = above_stdio(child_report)?;

        // SAFETY: the child only does syscalls, and never returns.
        let pid = unsafe { Linux::sys_fork() };
        if pid == 0 {
            // SAFETY: the descriptors are open, and the pointers are valid.
            unsafe {
                let (path, args, env) = (path.as_ptr(), args.as_ptr(), env.as_ptr());
                run_child(terminal.as_raw(), child_report.as_raw(), path, args, env)
            }
        }
        is! { pid < 0, return Err(LinuxError::from_syscall(pid as isize)) }
        // SAFETY: it's a new child, only known here.
        let mut child = unsafe { LinuxProcess::from_raw(pid) };
        drop((terminal, child_report));

        let mut error = [0; size_of::<c_int>()];
        if Linux::read_fd(report.as_raw(), &mut error)? == error.len() {
            let _ = child.wait()?;
            return Err(LinuxError::from_syscall(c_int::from_ne_bytes(error) as isize));
        }
        Ok(child)
    }

    fn ioctl(&self, request: crate::c_ulong, arg: &mut c_int) -> LinuxResult<()> {
        // SAFETY: only used with requests that read or write one `c_int`.
        let n = unsafe { Linux::sys_ioctl(self.as_raw(), request, (&raw mut *arg).cast()) };
        if n < 0 { Err(LinuxError::from_syscall(n)) } else { Ok(()) }
    }
}

impl IoRead for LinuxPty {
    fn read(&mut self, buf: &mut [u8]) -> IoResult<usize> {
        self.read_raw(buf).map_err(Into::into)
    }
}
impl IoWrite for LinuxPty {
    fn write(&mut self, buf: &[u8]) -> IoResult<usize> {
        self.write_raw(buf).map_err(Into::into)
    }
    fn flush(&mut self) -> IoResult<()> {
        Ok(())
    }
}

/// Moves a descriptor out of 0..=2, which the child replaces.
///
/// It can only be there if this process has closed its standard streams.
#[cfg(feature = "process")]
fn above_stdio(fd: LinuxFd) -> LinuxResult<LinuxFd> {
    is! { fd.as_raw() > 2, return Ok(fd) }
    // SAFETY: the result is a new descriptor.
    unsafe {
        let n = Linux::sys_fcntl(fd.as_raw(), LINUX_F_CMD::DUPFD_CLOEXEC, 3);
        if n < 0 {
            Err(LinuxError::from_syscall(n))
        } else {
            Ok(LinuxFd::from_raw(n as FdRaw))
        }
    }
}

/// Runs a program from a forked child, or else writes the error to `report` and exits.
///
/// It must only do syscalls, since other threads could have held any lock.
///
/// # Safety
/// It must be called in a new child, with open descriptors above 2 and the pointers
/// that `execve` expects.
#[cfg(feature = "process")]
unsafe fn run_child(
    terminal: FdRaw,
    report: FdRaw,
    path: *const c_char,
    args: *const *const c_char,
    env: *const *const c_char,
) -> ! {
    const SIG_SETMASK: usize = 2;
    // Bigger than the kernel's `sigaction` everywhere. All zeros is the default action.
    let zeros = [0_u64; 4];
    let zeros = zeros.as_ptr() as usize;
    let sigpipe = LINUX_SIGNAL::SIGPIPE as usize;
    // SAFETY: ensured by the caller.
    unsafe {
        // Rust programs ignore SIGPIPE, but others don't expect it.
        let _ = Linux::syscall4(LINUX_SYS::RT_SIGACTION, sigpipe, zeros, 0, 8);
        let _ = Linux::syscall4(LINUX_SYS::RT_SIGPROCMASK, SIG_SETMASK, zeros, 0, 8);

        let mut n = Linux::sys_setsid() as isize;
        if n >= 0 {
            n = Linux::sys_ioctl(terminal, LINUX_IOCTL::TIOCSCTTY, ::core::ptr::null_mut());
        }
        for fd in 0..=2 {
            is! { n >= 0, n = Linux::sys_dup2(terminal, fd) as isize }
        }
        is! { n >= 0, n = Linux::sys_execve(path, args, env) }

        let error = (n as c_int).to_ne_bytes();
        let _ = Linux::sys_write(report, error.as_ptr(), error.len());
        Linux::sys_exit(127)
    }
}
