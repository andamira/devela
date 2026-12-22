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
use crate::{LINUX_SYS as SYS, Linux, LinuxSigaction, LinuxStat};
#[cfg(feature = "time")]
use crate::{LinuxClock, LinuxTimespec};
use crate::{c_char, c_int, c_mode_t, c_uchar, c_uint, c_ulong};

#[cfg(any(target_arch = "aarch64", any_target_arch_riscv))]
use crate::{LINUX_AT, LINUX_F_CMD};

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
    #[must_use]
    #[doc = _DOC_SYS_GETPID!()]
    pub unsafe fn sys_getpid() -> c_int {
        unsafe { Self::syscall0(SYS::GETPID) as c_int }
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
        unsafe { Self::syscall2(nr, clock_id.as_raw() as usize, res as usize) }
    }
    #[must_use]
    #[doc = _DOC_SYS_CLOCK_GETTIME!()]
    pub unsafe fn sys_clock_gettime(clock_id: LinuxClock, tp: *mut LinuxTimespec) -> isize {
        #[cfg(target_pointer_width = "64")]
        let nr = SYS::CLOCK_GETTIME;
        #[cfg(target_pointer_width = "32")]
        let nr = SYS::CLOCK_GETTIME64;
        unsafe { Self::syscall2(nr, clock_id.as_raw() as usize, tp as usize) }
    }
    #[must_use]
    #[doc = _DOC_SYS_NANOSLEEP!()]
    pub unsafe fn sys_nanosleep(req: *const LinuxTimespec, rem: *mut LinuxTimespec) -> isize {
        #[cfg(target_pointer_width = "64")]
        return unsafe { Self::syscall2(SYS::NANOSLEEP, req as usize, rem as usize) };
        // There's no 64-bit `nanosleep`: a relative sleep on the monotonic clock is the same.
        #[cfg(target_pointer_width = "32")]
        return unsafe {
            let clock = LinuxClock::Monotonic.as_raw() as usize;
            Self::syscall4(SYS::CLOCK_NANOSLEEP_TIME64, clock, 0, req as usize, rem as usize)
        };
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
