//
//! Checks of the `Linux::sys_*` wrappers.
//!
//! Each check calls a wrapper the way a program would and compares the
//! outcome with what the kernel documents. Flags, errnos and layouts come
//! from the kernel ABI as literals, not from devela's constants, so the
//! checks don't depend on how those are named or grouped.
//!
//! Known issues are listed below as `cfg!` expressions that are true on the
//! targets where they apply. A fix removes its targets from the list.
//

use crate::report::Report;
use core::{
    ffi::{CStr, c_int, c_ulong},
    mem::{MaybeUninit, size_of},
    ptr::{null, null_mut},
    slice::from_raw_parts,
};
use devela::{
    LINUX_SYS as SYS, Linux, LinuxClock, LinuxPollFd, LinuxSigaction, LinuxSigactionFlags,
    LinuxSigset, LinuxStat, LinuxTimespec,
};

/* known issues: true on the targets where they apply */

/// qemu-user 8.2 keeps an `sa_restorer` in its riscv `sigaction`, which the
/// kernel doesn't have, so it writes one word past `LinuxSigaction`.
const SIGACTION_QEMU: bool = cfg!(any(target_arch = "riscv32", target_arch = "riscv64"));

/// qemu-user 8.2 doesn't return the `rusage` of `waitid`, which riscv32 uses for `sys_wait4`.
const WAITID_QEMU: bool = cfg!(target_arch = "riscv32");

/* kernel ABI values (the same on every supported architecture) */

const EPERM: i64 = 1;
const ENOENT: i64 = 2;
const EBADF: i64 = 9;
const ECHILD: i64 = 10;
const EINVAL: i64 = 22;
const ESPIPE: i64 = 29;

const O_RDONLY: c_int = 0;
const O_CLOEXEC: c_int = 0o2_000_000;
const O_ACCMODE: isize = 3;
const O_WRONLY: isize = 1;
const F_GETFD: c_int = 1;
const F_GETFL: c_int = 3;
const FD_CLOEXEC: isize = 1;
const AT_FDCWD: c_int = -100;
const SEEK_SET: c_int = 0;
const SEEK_CUR: c_int = 1;
const SEEK_END: c_int = 2;
const FIONREAD: c_ulong = 0x541b;
const GRND_INVALID_FLAG: u32 = 0x100;

const S_IFMT: u32 = 0o170_000;
const S_IFIFO: u32 = 0o010_000;
const S_IFREG: u32 = 0o100_000;

/// `geteuid`, with 32-bit IDs (x86 and arm also have an older 16-bit one).
#[cfg(any(target_arch = "x86", target_arch = "arm"))]
const GETEUID: isize = SYS::GETEUID32;
#[cfg(not(any(target_arch = "x86", target_arch = "arm")))]
const GETEUID: isize = SYS::GETEUID;

const POLLIN: i16 = 1;
const POLLOUT: i16 = 4;

const WNOHANG: c_int = 1;
const WUNTRACED: c_int = 2;
const WCONTINUED: c_int = 8;

const SIGKILL: c_int = 9;
const SIGCONT: c_int = 18;
const SIGSTOP: c_int = 19;
const SIGUSR1: c_int = 10;
const SIGUSR2: c_int = 12;
const KERNEL_SIGSET_SIZE: usize = 8;
/// Index of `sa_mask` in the kernel's `sigaction`, in machine words.
const KERNEL_SA_MASK_WORD: usize = if cfg!(any(target_arch = "riscv32", target_arch = "riscv64")) {
    2 // handler, flags, mask
} else {
    3 // handler, flags, restorer, mask
};

const EXE: &CStr = c"/proc/self/exe";
const MISSING: &CStr = c"/nonexistent/devela";

/// Runs every check, recording the results in `s`.
pub fn run(s: &mut Report) {
    s.section(b"sys_* wrappers: descriptors");
    descriptors(s);
    s.section(b"sys_* wrappers: files");
    files(s);
    s.section(b"sys_* wrappers: process, time, random");
    process_time_random(s);
    s.section(b"sys_* wrappers: child processes");
    children(s);
    s.section(b"sys_* wrappers: signals");
    signals(s);
    #[cfg(any(target_arch = "x86", target_arch = "arm"))]
    {
        s.section(b"sys_* wrappers: time, before Linux 5.1");
        time_before_5_1(s);
    }
}

// SAFETY (all sections): every call passes valid pointers sized for what the
// kernel writes, or deliberately invalid values the kernel rejects first.

fn descriptors(s: &mut Report) {
    unsafe {
        let mut fds: [c_int; 2] = [-1, -1];
        let r = Linux::sys_pipe2(fds.as_mut_ptr(), O_CLOEXEC);
        s.check(b"pipe2", r, r == 0 && fds[0] >= 0 && fds[1] >= 0);
        let (rfd, wfd) = (fds[0], fds[1]);

        #[cfg(any(target_arch = "x86_64", target_arch = "x86", target_arch = "arm"))]
        {
            let mut p: [c_int; 2] = [-1, -1];
            let r = Linux::sys_pipe(p.as_mut_ptr());
            s.check(b"pipe", r, r == 0 && p[0] >= 0 && p[1] >= 0);
            let _ = (Linux::sys_close(p[0]), Linux::sys_close(p[1]));
        }

        let msg = b"devela";
        let r = Linux::sys_write(wfd, msg.as_ptr(), msg.len());
        s.check(b"write", r, r == msg.len() as isize);
        let mut n: c_int = -1;
        let r = Linux::sys_ioctl(rfd, FIONREAD, (&raw mut n).cast());
        s.check(b"ioctl FIONREAD", r, r == 0 && n == msg.len() as c_int);
        let mut buf = [0u8; 16];
        let r = Linux::sys_read(rfd, buf.as_mut_ptr(), buf.len());
        let pass = r == msg.len() as isize && buf[..msg.len()] == msg[..];
        s.check(b"read", r, pass);
        let r = Linux::sys_write(-1, msg.as_ptr(), msg.len());
        s.check(b"write(-1)", r, r as i64 == -EBADF);
        let r = Linux::sys_read(-1, buf.as_mut_ptr(), buf.len());
        s.check(b"read(-1)", r, r as i64 == -EBADF);

        let r = Linux::sys_fcntl(rfd, F_GETFD, 0);
        s.check(b"fcntl F_GETFD (cloexec)", r, r == FD_CLOEXEC);
        let r = Linux::sys_fcntl(rfd, F_GETFL, 0);
        s.check(b"fcntl F_GETFL read end", r, r >= 0 && r & O_ACCMODE == 0);
        let r = Linux::sys_fcntl(wfd, F_GETFL, 0);
        s.check(b"fcntl F_GETFL write end", r, r >= 0 && r & O_ACCMODE == O_WRONLY);
        let r = Linux::sys_fcntl(-1, F_GETFD, 0);
        s.check(b"fcntl(-1)", r, r as i64 == -EBADF);

        let d = Linux::sys_dup(rfd);
        s.check(b"dup", d as isize, d >= 0 && d != rfd);
        let r = Linux::sys_close(d);
        s.check(b"close(dup)", r, r == 0);
        let r = Linux::sys_close(d);
        s.check(b"close(closed)", r, r as i64 == -EBADF);

        let r = Linux::sys_dup2(rfd, 100);
        s.check(b"dup2(fd, 100)", r as isize, r == 100);
        let _ = Linux::sys_close(100);
        let r = Linux::sys_dup2(rfd, rfd);
        s.check(b"dup2(fd, fd)", r as isize, r == rfd);
        let r = Linux::sys_dup2(100, 100);
        s.check(b"dup2(closed, same)", r as isize, r as i64 == -EBADF);

        let mut st = LinuxStat::default();
        let r = Linux::sys_fstat(rfd, &raw mut st);
        s.check(b"fstat(pipe) st_mode is FIFO", r, r == 0 && st.st_mode & S_IFMT == S_IFIFO);
        // Fields that a wrong layout misplaces: the link count, the owner and the size.
        s.check(b"fstat(pipe) st_nlink", st.st_nlink as isize, st.st_nlink == 1);
        let euid = Linux::syscall0(GETEUID);
        s.check(b"fstat(pipe) st_uid", st.st_uid as isize, st.st_uid as isize == euid);
        s.check(b"fstat(pipe) st_size", st.st_size as isize, st.st_size == 0);

        let r = Linux::sys_lseek(rfd, 0, SEEK_CUR);
        s.check(b"lseek(pipe)", r as isize, r == -ESPIPE);

        let _ = (Linux::sys_close(rfd), Linux::sys_close(wfd));
    }
}

fn files(s: &mut Report) {
    unsafe {
        let r = Linux::sys_open(MISSING.as_ptr(), O_RDONLY, 0);
        s.check(b"open(missing)", r as isize, r as i64 == -ENOENT);
        let r = Linux::sys_openat(-1, c"relative".as_ptr(), O_RDONLY, 0);
        s.check(b"openat(bad dirfd)", r as isize, r as i64 == -EBADF);
        let r = Linux::sys_openat(AT_FDCWD, EXE.as_ptr(), O_RDONLY | O_CLOEXEC, 0);
        s.check(b"openat(AT_FDCWD, exe)", r as isize, r >= 0);
        let _ = Linux::sys_close(r);

        let fd = Linux::sys_open(EXE.as_ptr(), O_RDONLY | O_CLOEXEC, 0);
        s.check(b"open(exe)", fd as isize, fd >= 0);
        if fd < 0 {
            return;
        }
        // The file size, counted by reading it all through the raw entry, so it
        // doesn't depend on `sys_read` (checked above). Bounded, so a broken
        // read can't hang the run.
        const MAX_ROUNDS: u32 = 1 << 16;
        let (mut size, mut rounds): (i64, u32) = (0, 0);
        let mut buf = [0u8; 4096];
        while rounds < MAX_ROUNDS {
            rounds += 1;
            let n = Linux::syscall3(SYS::READ, fd as usize, buf.as_mut_ptr() as usize, buf.len());
            if n <= 0 {
                break;
            }
            size += n as i64;
        }
        s.check(b"read(exe) to the end, raw", size as isize, size > 0 && rounds < MAX_ROUNDS);

        let r = Linux::sys_lseek(fd, 100, SEEK_SET);
        s.check(b"lseek SEEK_SET 100", r as isize, r == 100);
        let r = Linux::sys_lseek(fd, 10, SEEK_CUR);
        s.check(b"lseek SEEK_CUR +10", r as isize, r == 110);
        let r = Linux::sys_lseek(fd, 0, SEEK_END);
        s.check(b"lseek SEEK_END", r as isize, r == size);
        let r = Linux::sys_lseek(fd, 0, 99);
        s.check(b"lseek(bad whence)", r as isize, r == -EINVAL);

        let mut st = LinuxStat::default();
        let r = Linux::sys_fstat(fd, &raw mut st);
        s.check(b"fstat(exe) st_mode is regular", r, r == 0 && st.st_mode & S_IFMT == S_IFREG);
        s.check(b"fstat(exe) st_size", st.st_size as isize, r == 0 && st.st_size == size);
        s.check(b"fstat(exe) st_ino", st.ino() as isize, r == 0 && st.ino() != 0);
        let _ = Linux::sys_close(fd);

        // Under qemu-user this stats the emulator's binary: only the type is checked.
        let mut st = LinuxStat::default();
        let r = Linux::sys_stat(EXE.as_ptr(), &raw mut st);
        s.check(b"stat(exe) st_mode is regular", r, r == 0 && st.st_mode & S_IFMT == S_IFREG);
        let r = Linux::sys_stat(MISSING.as_ptr(), &raw mut st);
        s.check(b"stat(missing)", r, r as i64 == -ENOENT);

        // Directory entries in getdents64 format: d_ino u64, d_off i64,
        // d_reclen u16 at 16, d_type u8 at 18, name at 19; records 8-aligned.
        let dir = Linux::sys_open(c"/".as_ptr(), O_RDONLY | O_CLOEXEC, 0);
        s.check(b"open(/)", dir as isize, dir >= 0);
        let mut ents = [0u64; 128];
        let n = Linux::sys_getdents(dir, ents.as_mut_ptr().cast(), size_of::<[u64; 128]>());
        let pass = n >= 24 && {
            let b = from_raw_parts(ents.as_ptr().cast::<u8>(), n as usize);
            let reclen = u16::from_ne_bytes([b[16], b[17]]) as usize;
            reclen >= 20
                && reclen.is_multiple_of(8)
                && reclen <= b.len()
                && b[19] != 0
                && b[19..reclen].contains(&0)
        };
        s.check(b"getdents: dirent64 records", n, pass);
        let _ = Linux::sys_close(dir);
    }
}

fn process_time_random(s: &mut Report) {
    unsafe {
        let pid = Linux::sys_getpid();
        let raw = Linux::syscall0(SYS::GETPID);
        s.check(b"getpid", pid as isize, pid > 0 && pid as isize == raw);

        let mut buf = [0u8; 16];
        let r = Linux::sys_getrandom(buf.as_mut_ptr(), buf.len(), 0);
        s.check(b"getrandom", r, r == buf.len() as isize);
        let r = Linux::sys_getrandom(buf.as_mut_ptr(), buf.len(), GRND_INVALID_FLAG);
        s.check(b"getrandom(bad flags)", r, r as i64 == -EINVAL);
    }
    time(s);
}

fn time(s: &mut Report) {
    unsafe {
        // The kernel's 64-bit timespec, on every target.
        let size = size_of::<LinuxTimespec>();
        s.check(b"LinuxTimespec is 16 bytes", size as isize, size == 16);
        let mut ts = LinuxTimespec::new(-1, -1);
        let r = Linux::sys_clock_gettime(LinuxClock::Monotonic, &raw mut ts);
        let pass = r == 0 && ts.tv_sec >= 0 && (0..1_000_000_000).contains(&ts.tv_nsec);
        s.check(b"clock_gettime(monotonic)", r, pass);
        // A wrong layout would read the seconds from the nanoseconds or the other way around.
        let mut ts = LinuxTimespec::new(-1, -1);
        let r = Linux::sys_clock_gettime(LinuxClock::Realtime, &raw mut ts);
        let pass = r == 0 && ts.tv_sec > 1_700_000_000 && (0..1_000_000_000).contains(&ts.tv_nsec);
        s.check(b"clock_gettime(realtime) after 2023", ts.tv_sec as isize, pass);
        let mut ts = LinuxTimespec::new(-1, -1);
        let r = Linux::sys_clock_getres(LinuxClock::Monotonic, &raw mut ts);
        s.check(b"clock_getres(monotonic)", r, r == 0 && ts.tv_sec == 0 && ts.tv_nsec > 0);
        let req = LinuxTimespec::new(0, 1000);
        let r = Linux::sys_nanosleep(&raw const req, null_mut());
        s.check(b"nanosleep(1us)", r, r == 0);
        let req = LinuxTimespec::new(0, 2_000_000_000);
        let r = Linux::sys_nanosleep(&raw const req, null_mut());
        s.check(b"nanosleep(bad nsec)", r, r as i64 == -EINVAL);
    }
    ppoll(s);
}

/// Repeats the time checks without the 64-bit time syscalls, as before Linux 5.1.
///
/// A seccomp filter makes them fail with `ENOSYS`. It can't be removed, so this runs last.
#[cfg(any(target_arch = "x86", target_arch = "arm"))]
fn time_before_5_1(s: &mut Report) {
    const ENOSYS: i64 = 38;
    const PR_SET_SECCOMP: usize = 22;
    const PR_SET_NO_NEW_PRIVS: usize = 38;
    const SECCOMP_MODE_FILTER: usize = 2;

    #[repr(C)]
    struct Filter {
        code: u16,
        jt: u8,
        jf: u8,
        k: u32,
    }
    #[repr(C)]
    struct Program {
        len: u16,
        filter: *const Filter,
    }
    let filter = [
        Filter { code: 0x20, jt: 0, jf: 0, k: 0 }, // load the syscall number
        Filter { code: 0x35, jt: 0, jf: 2, k: 403 }, // below clock_gettime64: allow
        Filter { code: 0x25, jt: 1, jf: 0, k: 423 }, // above sched_rr_get_interval_time64: allow
        Filter {
            code: 0x06,
            jt: 0,
            jf: 0,
            k: 0x0005_0000 | ENOSYS as u32,
        }, // fail
        Filter { code: 0x06, jt: 0, jf: 0, k: 0x7fff_0000 }, // allow
    ];
    let program = Program { len: filter.len() as u16, filter: filter.as_ptr() };
    unsafe {
        let r = Linux::syscall5(SYS::PRCTL, PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0);
        s.check(b"prctl(no_new_privs)", r, r == 0);
        let ptr = &raw const program as usize;
        let r = Linux::syscall5(SYS::PRCTL, PR_SET_SECCOMP, SECCOMP_MODE_FILTER, ptr, 0, 0);
        if r != 0 {
            s.log(b"skip  no seccomp filters here (qemu-user doesn't emulate them)\n");
            return;
        }
        let mut ts = LinuxTimespec::new(-1, -1);
        let r = Linux::syscall2(SYS::CLOCK_GETTIME64, 1, &raw mut ts as usize);
        s.check(b"clock_gettime64 is missing", r, r as i64 == -ENOSYS);
    }
    time(s);
}

fn ppoll(s: &mut Report) {
    unsafe {
        let mut p: [c_int; 2] = [-1, -1];
        let _ = Linux::sys_pipe2(p.as_mut_ptr(), O_CLOEXEC);
        let size = LinuxSigset::size();
        let mask = LinuxSigset::default();

        let mut fds = [LinuxPollFd::new(p[0], POLLIN), LinuxPollFd::new(p[1], POLLOUT)];
        let mut ts = LinuxTimespec::new(0, 1_000_000);
        let r = Linux::sys_ppoll(fds.as_mut_ptr(), 1, &raw mut ts, null(), 0);
        s.check(b"ppoll(empty pipe, 1ms) times out", r, r == 0 && fds[0].revents == 0);
        let left = ts.tv_sec == 0 && ts.tv_nsec == 0;
        s.check(b"ppoll leaves no time", ts.tv_nsec as isize, left);
        let r = Linux::sys_ppoll(fds.as_mut_ptr(), 2, null_mut(), null(), 0);
        let pass = r == 1 && fds[0].revents == 0 && fds[1].revents == POLLOUT;
        s.check(b"ppoll(pipe) is writable", r, pass);
        let _ = Linux::sys_write(p[1], b"x".as_ptr(), 1);
        let mut ts = LinuxTimespec::new(5, 0);
        let r = Linux::sys_ppoll(fds.as_mut_ptr(), 1, &raw mut ts, &raw const mask, size);
        s.check(b"ppoll(pipe) is readable", r, r == 1 && fds[0].revents == POLLIN);
        let pass = (4..=5).contains(&ts.tv_sec) && (0..1_000_000_000).contains(&ts.tv_nsec);
        s.check(b"ppoll leaves most of 5s", ts.tv_sec as isize, pass);
        let mut ts = LinuxTimespec::new(0, 2_000_000_000);
        let r = Linux::sys_ppoll(fds.as_mut_ptr(), 1, &raw mut ts, null(), 0);
        s.check(b"ppoll(bad nsec)", r, r as i64 == -EINVAL);
        let r = Linux::sys_ppoll(fds.as_mut_ptr(), 1, null_mut(), &raw const mask, size + 1);
        s.check(b"ppoll(bad sigsetsize)", r, r as i64 == -EINVAL);
        let _ = (Linux::sys_close(p[0]), Linux::sys_close(p[1]));
    }
}

/// Runs `child` in a forked process, and returns its identifier.
///
/// The process exits with the returned value.
unsafe fn fork(child: impl FnOnce() -> c_int) -> c_int {
    unsafe {
        let pid = Linux::sys_fork();
        if pid == 0 {
            Linux::sys_exit(child());
        }
        pid
    }
}

fn children(s: &mut Report) {
    unsafe {
        let pid = Linux::sys_getpid();
        let r = Linux::sys_kill(pid, 0);
        s.check(b"kill(self, 0)", r, r == 0);
        let r = Linux::sys_kill(pid, 65);
        s.check(b"kill(bad signal)", r, r as i64 == -EINVAL);
        let r = Linux::sys_wait4(-1, null_mut(), 0, null_mut());
        s.check(b"wait4 without children", r as isize, r as i64 == -ECHILD);

        // A child that exits, with its resource usage.
        let mut status = -1;
        let mut rusage = [usize::MAX; 18];
        let child = fork(|| if Linux::sys_getpid() == pid { 1 } else { 42 });
        s.check(b"fork", child as isize, child > 0 && child != pid);
        let r = Linux::sys_wait4(child, &raw mut status, 0, rusage.as_mut_ptr().cast());
        s.check(b"wait4(child)", r as isize, r == child);
        s.check(b"wait4: exited with 42", status as isize, status == 42 << 8);
        let pass = rusage.iter().all(|n| *n != usize::MAX);
        let (k, i) = (WAITID_QEMU, b"qemu waitid ignores rusage");
        s.known(b"wait4: rusage is written", rusage[4] as i64, pass, k, i);

        // A child that waits forever: polled, stopped, continued and killed.
        let child = fork(|| {
            loop {
                let _ = Linux::sys_nanosleep(&LinuxTimespec::new(1000, 0), null_mut());
            }
        });
        status = -1;
        let r = Linux::sys_wait4(-1, &raw mut status, WNOHANG, null_mut());
        s.check(b"wait4(WNOHANG) with a running child", r as isize, r == 0 && status == -1);
        let _ = Linux::sys_kill(child, SIGSTOP);
        let r = Linux::sys_wait4(child, &raw mut status, WUNTRACED, null_mut());
        let pass = r == child && status == SIGSTOP << 8 | 0x7f;
        s.check(b"wait4: stopped", status as isize, pass);
        let _ = Linux::sys_kill(child, SIGCONT);
        let r = Linux::sys_wait4(child, &raw mut status, WCONTINUED, null_mut());
        s.check(b"wait4: continued", status as isize, r == child && status == 0xffff);
        let r = Linux::sys_kill(child, SIGKILL);
        s.check(b"kill(child)", r, r == 0);
        let r = Linux::sys_wait4(0, &raw mut status, 0, null_mut());
        s.check(b"wait4(group): killed", status as isize, r == child && status == SIGKILL);

        // A child leads its own session, but only once.
        let child = fork(|| {
            let pid = Linux::sys_getpid();
            if Linux::sys_setsid() != pid {
                return 1;
            }
            if Linux::sys_setsid() as i64 != -EPERM { 2 } else { 0 }
        });
        let _ = Linux::sys_wait4(child, &raw mut status, 0, null_mut());
        s.check(b"setsid", status as isize, status == 0);

        // The arguments and the environment reach the new program.
        let r = Linux::sys_execve(MISSING.as_ptr(), [null()].as_ptr(), [null()].as_ptr());
        s.check(b"execve(missing)", r, r as i64 == -ENOENT);
        let child = fork(|| {
            let argv = [c"sh".as_ptr(), c"-c".as_ptr(), c"exit $DEVELA".as_ptr(), null()];
            let envp = [c"DEVELA=7".as_ptr(), null()];
            let _ = Linux::sys_execve(c"/bin/sh".as_ptr(), argv.as_ptr(), envp.as_ptr());
            100
        });
        let _ = Linux::sys_wait4(child, &raw mut status, 0, null_mut());
        s.check(b"execve(sh) exited with $DEVELA", status as isize, status == 7 << 8);
    }
}

extern "C" fn ignore(_: i32) {}

/// A `LinuxSigaction` followed by guard bytes, to catch kernel writes past it.
#[repr(C)]
struct Guarded {
    action: MaybeUninit<LinuxSigaction>,
    guard: [u8; 16],
}

fn signals(s: &mut Report) {
    unsafe {
        let r = Linux::sys_rt_sigaction(SIGUSR2, null(), null_mut(), LinuxSigset::size());
        s.check(b"rt_sigaction with LinuxSigset::size()", r, r == 0);

        // Save the current action in the kernel's own layout, to restore it.
        let mut saved = [0usize; 8];
        let r =
            Linux::syscall4(SYS::RT_SIGACTION, SIGUSR2 as usize, 0, (&raw mut saved) as usize, 8);
        s.check(b"rt_sigaction(query, raw)", r, r == 0);

        // Install an action through LinuxSigaction, with the kernel's sigset size.
        let mask = LinuxSigset::empty().with_signal_number(SIGUSR1);
        let flags = LinuxSigactionFlags::from_c_size_t(0);
        let act = Guarded {
            action: MaybeUninit::new(LinuxSigaction::new(ignore, flags, mask, None)),
            guard: [0; 16],
        };
        let act_ptr = act.action.as_ptr();
        let r = Linux::sys_rt_sigaction(SIGUSR2, act_ptr, null_mut(), KERNEL_SIGSET_SIZE);
        s.check(b"rt_sigaction(install)", r, r == 0);

        // Read it back in the kernel's own layout: handler and mask must match.
        let mut k = [0usize; 8];
        let r = Linux::syscall4(SYS::RT_SIGACTION, SIGUSR2 as usize, 0, (&raw mut k) as usize, 8);
        let mask_bits = if cfg!(target_pointer_width = "64") {
            k[KERNEL_SA_MASK_WORD] as u64
        } else {
            k[KERNEL_SA_MASK_WORD] as u64 | ((k[KERNEL_SA_MASK_WORD + 1] as u64) << 32)
        };
        let handler = ignore as extern "C" fn(i32) as usize;
        let pass = r == 0 && k[0] == handler && mask_bits == 1 << (SIGUSR1 - 1);
        s.check(b"kernel sees LinuxSigaction's handler and mask", mask_bits as isize, pass);

        // Query into a guarded LinuxSigaction: the kernel must write within it.
        let mut out = Guarded { action: MaybeUninit::zeroed(), guard: [0x55; 16] };
        let r =
            Linux::sys_rt_sigaction(SIGUSR2, null(), out.action.as_mut_ptr(), KERNEL_SIGSET_SIZE);
        let pass = r == 0 && out.guard == [0x55; 16];
        let (k, i) = (SIGACTION_QEMU, b"qemu sigaction has sa_restorer");
        s.known(b"rt_sigaction writes within LinuxSigaction", r as i64, pass, k, i);

        let r =
            Linux::syscall4(SYS::RT_SIGACTION, SIGUSR2 as usize, (&raw const saved) as usize, 0, 8);
        s.check(b"rt_sigaction(restore, raw)", r, r == 0);

        let r = Linux::sys_rt_sigaction(SIGUSR2, null(), null_mut(), KERNEL_SIGSET_SIZE - 1);
        s.check(b"rt_sigaction(bad sigsetsize)", r, r as i64 == -EINVAL);
    }
}
