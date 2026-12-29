//
//! Implements the named syscalls over the raw entry points.
//
// - https://man7.org/linux/man-pages/man2/syscalls.2.html
// - https://syscalls.mebeim.net/
// - https://syscall.sh/
//
// Architectures that use the kernel's generic syscall table (aarch64, riscv)
// lack the older syscalls, which are emulated through their successors.

use super::{LinuxOffset, shared_docs::*};
use crate::{LINUX_SIGNAL, LINUX_SYS as SYS, Linux, LinuxSigaction, LinuxStat};
#[cfg(feature = "time")]
use crate::{LinuxClock, LinuxTimespec};
use crate::{c_char, c_int, c_mode_t, c_uchar, c_uint, c_ulong};

// for the fallbacks before Linux 5.1
#[cfg(any(feature = "time", all(feature = "term", feature = "event")))]
#[cfg(any(target_arch = "x86", target_arch = "arm"))]
use crate::LINUX_ERRNO;
#[cfg(any(target_arch = "aarch64", any_target_arch_riscv))]
use crate::{LINUX_AT, LINUX_F_CMD};
#[cfg(any(feature = "time", all(feature = "term", feature = "event")))]
use crate::{LinuxPollFd, LinuxSigset};

/// # Syscalls: File descriptors.
impl Linux {
    #[must_use]
    #[doc = _DOC_SYS_READ!()]
    pub unsafe fn sys_read(fd: c_int, buf: *mut c_uchar, count: usize) -> isize {
        unsafe { Self::syscall3(SYS::READ, fd as usize, buf as usize, count) }
    }
    #[must_use]
    #[doc = _DOC_SYS_WRITE!()]
    pub unsafe fn sys_write(fd: c_int, buf: *const c_uchar, count: usize) -> isize {
        unsafe { Self::syscall3(SYS::WRITE, fd as usize, buf as usize, count) }
    }
    #[must_use]
    #[doc = _DOC_SYS_OPEN!()]
    pub unsafe fn sys_open(path: *const c_char, flags: c_int, mode: c_mode_t) -> c_int {
        #[cfg(not(any(target_arch = "aarch64", any_target_arch_riscv)))]
        return unsafe {
            Self::syscall3(SYS::OPEN, path as usize, flags as usize, mode as usize) as c_int
        };
        #[cfg(any(target_arch = "aarch64", any_target_arch_riscv))]
        return unsafe { Self::sys_openat(LINUX_AT::FDCWD, path, flags, mode) };
    }
    #[must_use]
    #[doc = _DOC_SYS_OPENAT!()]
    #[rustfmt::skip]
    pub unsafe fn sys_openat(dirfd: c_int, path: *const c_char, flags: c_int, mode: c_mode_t)
        -> c_int {
        unsafe {
            Self::syscall4(SYS::OPENAT,
                dirfd as usize, path as usize, flags as usize, mode as usize) as c_int
        }
    }
    #[must_use]
    #[doc = _DOC_SYS_CLOSE!()]
    pub unsafe fn sys_close(fd: c_int) -> isize {
        unsafe { Self::syscall1(SYS::CLOSE, fd as usize) }
    }
    #[must_use]
    #[doc = _DOC_SYS_LSEEK!()]
    #[cfg(target_pointer_width = "64")]
    pub unsafe fn sys_lseek(fd: c_int, offset: LinuxOffset, whence: c_int) -> LinuxOffset {
        unsafe {
            Self::syscall3(SYS::LSEEK, fd as usize, offset as usize, whence as usize) as LinuxOffset
        }
    }
    #[must_use]
    #[doc = _DOC_SYS_LSEEK!()]
    #[cfg(target_pointer_width = "32")]
    pub unsafe fn sys_lseek(fd: c_int, offset: LinuxOffset, whence: c_int) -> LinuxOffset {
        #[cfg(not(target_arch = "riscv32"))]
        const LLSEEK: isize = SYS::_LLSEEK;
        #[cfg(target_arch = "riscv32")]
        const LLSEEK: isize = SYS::LSEEK; // the only one, with the same number
        // `lseek` has a 32-bit offset here. `_llseek` takes both halves,
        // and writes the position apart from the result.
        let mut position: LinuxOffset = 0;
        let (high, low) = ((offset >> 32) as usize, offset as usize);
        let result = unsafe {
            let position = &raw mut position as usize;
            Self::syscall5(LLSEEK, fd as usize, high, low, position, whence as usize)
        };
        if result < 0 { result as LinuxOffset } else { position }
    }
    #[must_use]
    #[doc = _DOC_SYS_DUP!()]
    pub unsafe fn sys_dup(oldfd: c_int) -> c_int {
        unsafe { Self::syscall1(SYS::DUP, oldfd as usize) as c_int }
    }
    #[must_use]
    #[doc = _DOC_SYS_DUP2!()]
    pub unsafe fn sys_dup2(oldfd: c_int, newfd: c_int) -> c_int {
        #[cfg(not(any(target_arch = "aarch64", any_target_arch_riscv)))]
        return unsafe { Self::syscall2(SYS::DUP2, oldfd as usize, newfd as usize) as c_int };
        // `dup3` rejects the same descriptor twice, while `dup2` only checks it's open.
        #[cfg(any(target_arch = "aarch64", any_target_arch_riscv))]
        if oldfd == newfd {
            let getfd = LINUX_F_CMD::GETFD as usize;
            let r = unsafe { Self::syscall2(SYS::FCNTL, oldfd as usize, getfd) };
            return if r < 0 { r as c_int } else { newfd };
        }
        #[cfg(any(target_arch = "aarch64", any_target_arch_riscv))]
        return unsafe { Self::syscall3(SYS::DUP3, oldfd as usize, newfd as usize, 0) as c_int };
    }
    #[must_use]
    #[doc = _DOC_SYS_FCNTL!()]
    pub unsafe fn sys_fcntl(fd: c_int, cmd: c_int, arg: c_ulong) -> isize {
        unsafe { Self::syscall3(SYS::FCNTL, fd as usize, cmd as usize, arg as usize) }
    }
    #[must_use]
    #[doc = _DOC_SYS_PPOLL!()]
    #[cfg(feature = "time")]
    #[rustfmt::skip]
    pub unsafe fn sys_ppoll(fds: *mut LinuxPollFd, nfds: usize, timeout: *mut LinuxTimespec,
        sigmask: *const LinuxSigset, sigsetsize: usize) -> isize {
        unsafe { Self::ppoll_time64(fds, nfds, timeout.cast(), sigmask, sigsetsize) }
    }
    /// The implementation of `sys_ppoll`, with the fields of a `LinuxTimespec`,
    /// for using it without the `time` feature.
    #[cfg(any(feature = "time", all(feature = "term", feature = "event")))]
    #[rustfmt::skip]
    pub(crate) unsafe fn ppoll_time64(fds: *mut LinuxPollFd, nfds: usize, timeout: *mut [i64; 2],
        sigmask: *const LinuxSigset, sigsetsize: usize) -> isize {
        #[cfg(target_pointer_width = "64")]
        let nr = SYS::PPOLL;
        #[cfg(target_pointer_width = "32")]
        let nr = SYS::PPOLL_TIME64;
        let (fds, sigmask) = (fds as usize, sigmask as usize);
        let r = unsafe {
            Self::syscall5(nr, fds, nfds, timeout as usize, sigmask, sigsetsize)
        };
        // Linux before 5.1 only has the 32-bit one.
        #[cfg(any(target_arch = "x86", target_arch = "arm"))]
        if r == -LINUX_ERRNO::ENOSYS {
            if timeout.is_null() {
                return unsafe { Self::syscall5(SYS::PPOLL, fds, nfds, 0, sigmask, sigsetsize) };
            }
            // SAFETY: the caller guarantees a non-null `timeout` is valid.
            let [secs, nanos] = unsafe { timeout.read() };
            // A longer wait than it can represent (68 years) ends early.
            let secs32 = secs.clamp(i32::MIN as i64, i32::MAX as i64);
            let mut ts32 = [secs32 as i32, nanos as i32];
            let r = unsafe {
                let ts32 = ts32.as_mut_ptr() as usize;
                Self::syscall5(SYS::PPOLL, fds, nfds, ts32, sigmask, sigsetsize)
            };
            // The kernel writes back the remaining time.
            // SAFETY: as above.
            unsafe { timeout.write([ts32[0] as i64 + (secs - secs32), ts32[1] as i64]) };
            return r;
        }
        r
    }
}

/// # Syscalls: Filesystem.
impl Linux {
    #[must_use]
    #[doc = _DOC_SYS_STAT!()]
    pub unsafe fn sys_stat(path: *const c_char, statbuf: *mut LinuxStat) -> isize {
        #[cfg(target_arch = "x86_64")]
        return unsafe { Self::syscall2(SYS::STAT, path as usize, statbuf as usize) };
        #[cfg(any(target_arch = "x86", target_arch = "arm"))]
        return unsafe { Self::syscall2(SYS::STAT64, path as usize, statbuf as usize) };
        #[cfg(any(target_arch = "aarch64", target_arch = "riscv64"))]
        return unsafe {
            let cwd = LINUX_AT::FDCWD as usize;
            Self::syscall4(SYS::NEWFSTATAT, cwd, path as usize, statbuf as usize, 0)
        };
        #[cfg(target_arch = "riscv32")]
        return unsafe { Self::statx_stat(LINUX_AT::FDCWD, path, 0, statbuf) };
    }
    #[must_use]
    #[doc = _DOC_SYS_FSTAT!()]
    pub unsafe fn sys_fstat(fd: c_int, statbuf: *mut LinuxStat) -> isize {
        #[cfg(not(any(target_arch = "x86", target_arch = "arm", target_arch = "riscv32")))]
        return unsafe { Self::syscall2(SYS::FSTAT, fd as usize, statbuf as usize) };
        #[cfg(any(target_arch = "x86", target_arch = "arm"))]
        return unsafe { Self::syscall2(SYS::FSTAT64, fd as usize, statbuf as usize) };
        #[cfg(target_arch = "riscv32")]
        return unsafe { Self::statx_stat(fd, c"".as_ptr(), LINUX_AT::EMPTY_PATH, statbuf) };
    }
    #[must_use]
    #[doc = _DOC_SYS_GETDENTS!()]
    pub unsafe fn sys_getdents(fd: c_int, dirp: *mut c_uchar, count: usize) -> isize {
        unsafe { Self::syscall3(SYS::GETDENTS64, fd as usize, dirp as usize, count) }
    }
}

/// # Syscalls: Device and special I/O.
impl Linux {
    #[must_use]
    #[doc = _DOC_SYS_IOCTL!()]
    pub unsafe fn sys_ioctl(fd: c_int, request: c_ulong, argp: *mut c_uchar) -> isize {
        unsafe { Self::syscall3(SYS::IOCTL, fd as usize, request as usize, argp as usize) }
    }
}

/// # Syscalls: Sockets.
impl Linux {
    #[must_use]
    #[doc = _DOC_SYS_SOCKET!()]
    pub unsafe fn sys_socket(domain: c_int, kind: c_int, protocol: c_int) -> c_int {
        unsafe {
            Self::syscall3(SYS::SOCKET, domain as usize, kind as usize, protocol as usize) as c_int
        }
    }
    #[must_use]
    #[doc = _DOC_SYS_CONNECT!()]
    pub unsafe fn sys_connect(fd: c_int, address: *const c_uchar, len: usize) -> isize {
        unsafe { Self::syscall3(SYS::CONNECT, fd as usize, address as usize, len) }
    }
    #[must_use]
    #[doc = _DOC_SYS_SENDTO!()]
    #[rustfmt::skip]
    pub unsafe fn sys_sendto(fd: c_int, buf: *const c_uchar, count: usize, flags: c_int,
        address: *const c_uchar, len: usize) -> isize {
        unsafe {
            Self::syscall6(SYS::SENDTO,
                fd as usize, buf as usize, count, flags as usize, address as usize, len)
        }
    }
    #[must_use]
    #[doc = _DOC_SYS_RECVFROM!()]
    #[rustfmt::skip]
    pub unsafe fn sys_recvfrom(fd: c_int, buf: *mut c_uchar, count: usize, flags: c_int,
        address: *mut c_uchar, len: *mut u32) -> isize {
        unsafe {
            Self::syscall6(SYS::RECVFROM,
                fd as usize, buf as usize, count, flags as usize, address as usize, len as usize)
        }
    }
}

/// # Syscalls: IPC.
impl Linux {
    #[must_use]
    #[doc = _DOC_SYS_PIPE!()]
    #[cfg(not(any(target_arch = "aarch64", any_target_arch_riscv)))]
    pub unsafe fn sys_pipe(pipefd: *mut c_int) -> isize {
        unsafe { Self::syscall1(SYS::PIPE, pipefd as usize) }
    }
    #[must_use]
    #[doc = _DOC_SYS_PIPE2!()]
    pub unsafe fn sys_pipe2(pipefd: *mut c_int, flags: c_int) -> isize {
        unsafe { Self::syscall2(SYS::PIPE2, pipefd as usize, flags as usize) }
    }
}

/// # Syscalls: Process control.
impl Linux {
    #[doc = _DOC_SYS_EXIT!()]
    pub unsafe fn sys_exit(status: c_int) -> ! {
        unsafe {
            let _ = Self::syscall1(SYS::EXIT, status as usize);
            // SAFETY: the kernel ends the thread and never returns.
            ::core::hint::unreachable_unchecked()
        }
    }
    #[doc = _DOC_SYS_EXIT_GROUP!()]
    pub unsafe fn sys_exit_group(status: c_int) -> ! {
        unsafe {
            let _ = Self::syscall1(SYS::EXIT_GROUP, status as usize);
            // SAFETY: the kernel ends the process and never returns.
            ::core::hint::unreachable_unchecked()
        }
    }
    #[must_use]
    #[doc = _DOC_SYS_GETPID!()]
    pub unsafe fn sys_getpid() -> c_int {
        unsafe { Self::syscall0(SYS::GETPID) as c_int }
    }
    #[must_use]
    #[doc = _DOC_SYS_FORK!()]
    pub unsafe fn sys_fork() -> c_int {
        const SIGCHLD: usize = LINUX_SIGNAL::SIGCHLD as usize;
        // `clone` exists everywhere, unlike `fork`. The order of the last arguments
        // depends on the architecture, but they are all unused here.
        unsafe { Self::syscall5(SYS::CLONE, SIGCHLD, 0, 0, 0, 0) as c_int }
    }
    #[must_use]
    #[doc = _DOC_SYS_EXECVE!()]
    #[rustfmt::skip]
    pub unsafe fn sys_execve(path: *const c_char, argv: *const *const c_char,
        envp: *const *const c_char) -> isize {
        unsafe { Self::syscall3(SYS::EXECVE, path as usize, argv as usize, envp as usize) }
    }
    #[must_use]
    #[doc = _DOC_SYS_WAIT4!()]
    #[rustfmt::skip]
    pub unsafe fn sys_wait4(pid: c_int, status: *mut c_int, options: c_int, rusage: *mut c_uchar)
        -> c_int {
        #[cfg(not(target_arch = "riscv32"))]
        return unsafe {
            Self::syscall4(SYS::WAIT4,
                pid as usize, status as usize, options as usize, rusage as usize) as c_int
        };
        #[cfg(target_arch = "riscv32")]
        return unsafe { Self::waitid_wait4(pid, status, options, rusage) };
    }
    #[must_use]
    #[doc = _DOC_SYS_KILL!()]
    pub unsafe fn sys_kill(pid: c_int, sig: c_int) -> isize {
        unsafe { Self::syscall2(SYS::KILL, pid as usize, sig as usize) }
    }
    #[must_use]
    #[doc = _DOC_SYS_SETSID!()]
    pub unsafe fn sys_setsid() -> c_int {
        unsafe { Self::syscall0(SYS::SETSID) as c_int }
    }
    #[must_use]
    #[doc = _DOC_SYS_GETRANDOM!()]
    pub unsafe fn sys_getrandom(buffer: *mut c_uchar, size: usize, flags: c_uint) -> isize {
        unsafe { Self::syscall3(SYS::GETRANDOM, buffer as usize, size, flags as usize) }
    }
}

/// # Syscalls: Time handling.
#[cfg(feature = "time")]
impl Linux {
    #[must_use]
    #[doc = _DOC_SYS_CLOCK_GETRES!()]
    pub unsafe fn sys_clock_getres(clock_id: LinuxClock, res: *mut LinuxTimespec) -> isize {
        #[cfg(target_pointer_width = "64")]
        let nr = SYS::CLOCK_GETRES;
        #[cfg(target_pointer_width = "32")]
        let nr = SYS::CLOCK_GETRES_TIME64;
        let r = unsafe { Self::syscall2(nr, clock_id.as_raw() as usize, res as usize) };
        #[cfg(any(target_arch = "x86", target_arch = "arm"))]
        if r == -LINUX_ERRNO::ENOSYS {
            return unsafe { Self::clock_time32(SYS::CLOCK_GETRES, clock_id, res) };
        }
        r
    }
    #[must_use]
    #[doc = _DOC_SYS_CLOCK_GETTIME!()]
    pub unsafe fn sys_clock_gettime(clock_id: LinuxClock, tp: *mut LinuxTimespec) -> isize {
        #[cfg(target_pointer_width = "64")]
        let nr = SYS::CLOCK_GETTIME;
        #[cfg(target_pointer_width = "32")]
        let nr = SYS::CLOCK_GETTIME64;
        let r = unsafe { Self::syscall2(nr, clock_id.as_raw() as usize, tp as usize) };
        #[cfg(any(target_arch = "x86", target_arch = "arm"))]
        if r == -LINUX_ERRNO::ENOSYS {
            return unsafe { Self::clock_time32(SYS::CLOCK_GETTIME, clock_id, tp) };
        }
        r
    }
    #[must_use]
    #[doc = _DOC_SYS_NANOSLEEP!()]
    pub unsafe fn sys_nanosleep(req: *const LinuxTimespec, rem: *mut LinuxTimespec) -> isize {
        #[cfg(target_pointer_width = "64")]
        return unsafe { Self::syscall2(SYS::NANOSLEEP, req as usize, rem as usize) };
        // There's no 64-bit `nanosleep`: a relative sleep on the monotonic clock is the same.
        #[cfg(target_pointer_width = "32")]
        {
            let clock = LinuxClock::Monotonic.as_raw() as usize;
            let nr = SYS::CLOCK_NANOSLEEP_TIME64;
            let r = unsafe { Self::syscall4(nr, clock, 0, req as usize, rem as usize) };
            #[cfg(any(target_arch = "x86", target_arch = "arm"))]
            if r == -LINUX_ERRNO::ENOSYS {
                return unsafe { Self::nanosleep_time32(req, rem) };
            }
            r
        }
    }
}

/// Fallbacks for Linux before 5.1, which lacks the 64-bit time syscalls on 32-bit targets.
///
/// (riscv32 doesn't need them: it has only ever had the 64-bit ones.)
#[cfg(all(feature = "time", any(target_arch = "x86", target_arch = "arm")))]
impl Linux {
    /// Calls the 32-bit clock syscall `nr`, and widens its result into `ts`, unless it's null.
    #[cold]
    unsafe fn clock_time32(nr: isize, clock_id: LinuxClock, ts: *mut LinuxTimespec) -> isize {
        let mut ts32 = [0_i32; 2];
        let ptr = ts32.as_mut_ptr() as usize;
        let r = unsafe { Self::syscall2(nr, clock_id.as_raw() as usize, ptr) };
        if r == 0 && !ts.is_null() {
            // SAFETY: the caller guarantees a non-null `ts` is valid for writes.
            unsafe { ts.write(LinuxTimespec::new(ts32[0] as i64, ts32[1] as i64)) };
        }
        r
    }
    /// Calls the 32-bit `nanosleep`.
    ///
    /// Longer sleeps than it can represent (68 years) end early.
    #[cold]
    unsafe fn nanosleep_time32(req: *const LinuxTimespec, rem: *mut LinuxTimespec) -> isize {
        // SAFETY: the caller guarantees `req` is valid for reads.
        let req = unsafe { req.read() };
        let secs = req.tv_sec.clamp(i32::MIN as i64, i32::MAX as i64);
        let mut ts32 = [secs as i32, req.tv_nsec as i32];
        let ptr = ts32.as_mut_ptr() as usize;
        // The kernel reads the request before it writes the remaining time.
        let r = unsafe { Self::syscall2(SYS::NANOSLEEP, ptr, ptr) };
        if r == -LINUX_ERRNO::EINTR && !rem.is_null() {
            let secs = ts32[0] as i64 + (req.tv_sec - secs);
            // SAFETY: the caller guarantees a non-null `rem` is valid for writes.
            unsafe { rem.write(LinuxTimespec::new(secs, ts32[1] as i64)) };
        }
        r
    }
}

/// # Syscalls: signal handling.
impl Linux {
    #[must_use]
    #[doc = _DOC_SYS_RT_SIGACTION!()]
    #[rustfmt::skip]
    pub unsafe fn sys_rt_sigaction(sig: c_int, act: *const LinuxSigaction,
        oact: *mut LinuxSigaction, sigsetsize: usize) -> isize {
        unsafe {
            Self::syscall4(SYS::RT_SIGACTION,
                sig as usize, act as usize, oact as usize, sigsetsize)
        }
    }
}

#[cfg(target_arch = "riscv32")]
impl Linux {
    /// Does what `wait4` does through `waitid`, the only wait syscall of riscv32.
    #[rustfmt::skip]
    unsafe fn waitid_wait4(pid: c_int, status: *mut c_int, options: c_int, rusage: *mut c_uchar)
        -> c_int {
        const P_ALL: usize = 0;
        const P_PID: usize = 1;
        const P_PGID: usize = 2;
        const WEXITED: c_int = 4;
        let (idtype, id) = match pid {
            -1 => (P_ALL, 0),
            0 => (P_PGID, 0), // the caller's group, since Linux 5.4
            ..-1 => (P_PGID, pid.unsigned_abs() as usize),
            _ => (P_PID, pid as usize),
        };
        // `siginfo_t`: signo, errno, code, pid, uid, status, …
        let mut info = [0 as c_int; 32];
        let r = unsafe {
            Self::syscall5(SYS::WAITID, idtype, id, info.as_mut_ptr() as usize,
                (options | WEXITED) as usize, rusage as usize)
        };
        if r < 0 {
            return r as c_int;
        }
        let (code, child, value) = (info[2], info[3], info[5]);
        if child != 0 && !status.is_null() {
            let encoded = match code {
                1 => (value & 0xff) << 8,  // CLD_EXITED
                2 => value & 0x7f,         // CLD_KILLED
                3 => value & 0x7f | 0x80,  // CLD_DUMPED
                6 => 0xffff,               // CLD_CONTINUED
                _ => value << 8 | 0x7f,    // CLD_TRAPPED, CLD_STOPPED
            };
            // SAFETY: the caller guarantees a non-null `status` is valid for writes.
            unsafe { status.write(encoded) };
        }
        child
    }
}

/// The kernel's `struct statx`, as far as `LinuxStat` needs it.
#[cfg(target_arch = "riscv32")]
#[repr(C)]
struct Statx {
    _mask: u32,
    blksize: u32,
    _attributes: u64,
    nlink: u32,
    uid: u32,
    gid: u32,
    mode: u16,
    _spare0: u16,
    ino: u64,
    size: u64,
    blocks: u64,
    _attributes_mask: u64,
    atime: StatxTime,
    _btime: StatxTime,
    ctime: StatxTime,
    mtime: StatxTime,
    rdev_major: u32,
    rdev_minor: u32,
    dev_major: u32,
    dev_minor: u32,
    _spare: [u64; 14],
}
#[cfg(target_arch = "riscv32")]
#[repr(C)]
struct StatxTime {
    sec: i64,
    nsec: u32,
    _reserved: i32,
}

#[cfg(target_arch = "riscv32")]
impl Linux {
    /// Fills a `LinuxStat` through `statx`, the only stat syscall of riscv32.
    #[rustfmt::skip]
    unsafe fn statx_stat(dirfd: c_int, path: *const c_char, flags: c_int, statbuf: *mut LinuxStat)
        -> isize {
        const BASIC_STATS: usize = 0x7ff;
        // Like the kernel's `new_encode_dev`, used for `struct stat`.
        const fn dev(major: u32, minor: u32) -> u64 {
            ((minor & 0xff) | (major << 8) | ((minor & !0xff) << 12)) as u64
        }
        let mut sx = ::core::mem::MaybeUninit::<Statx>::uninit();
        let r = unsafe {
            Self::syscall5(SYS::STATX, dirfd as usize, path as usize, flags as usize,
                BASIC_STATS, sx.as_mut_ptr() as usize)
        };
        if r < 0 {
            return r;
        }
        // SAFETY: the kernel filled it.
        let sx = unsafe { sx.assume_init() };
        let mut st = LinuxStat::default();
        st.st_dev = dev(sx.dev_major, sx.dev_minor);
        st.st_ino = sx.ino;
        st.st_mode = sx.mode as u32;
        st.st_nlink = sx.nlink;
        st.st_uid = sx.uid;
        st.st_gid = sx.gid;
        st.st_rdev = dev(sx.rdev_major, sx.rdev_minor);
        st.st_size = sx.size as i64;
        st.st_blksize = sx.blksize as i32;
        st.st_blocks = sx.blocks as i64;
        (st.st_atime, st.st_atime_nsec) = (sx.atime.sec, sx.atime.nsec as i64);
        (st.st_mtime, st.st_mtime_nsec) = (sx.mtime.sec, sx.mtime.nsec as i64);
        (st.st_ctime, st.st_ctime_nsec) = (sx.ctime.sec, sx.ctime.nsec as i64);
        // SAFETY: the caller guarantees `statbuf` is valid for writes.
        unsafe { statbuf.write(st) };
        0
    }
}
