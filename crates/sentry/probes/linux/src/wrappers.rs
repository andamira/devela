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
    LINUX_SYS as SYS, Linux, LinuxClock, LinuxSigaction, LinuxSigactionFlags, LinuxSigset,
    LinuxStat, LinuxTimespec,
};

/* known issues: true on the targets where they apply */

/// arm wrappers load the syscall number into r7 without saving it or declaring
/// it clobbered: undefined behavior that destroys whatever the caller kept in
/// r7 (in Thumb, the frame pointer)). Results can't be trusted and the probe's
/// own state gets corrupted, so the wrapper checks are skipped there.
const ARM_R7: bool = cfg!(target_arch = "arm");
/// aarch64 and riscv `sys_read`, `sys_write`, `sys_ioctl`, `sys_getpid`,
/// `sys_getrandom`, `sys_nanosleep` and `sys_rt_sigaction` take the result
/// from the syscall-number register (x8, a7), so they return their own
/// syscall number. They also declare x0/a0 as input-only, though the kernel
/// overwrites it.
const RESULT_REG: bool =
    cfg!(any(target_arch = "aarch64", target_arch = "riscv32", target_arch = "riscv64"));
/// riscv `sys_stat` writes a0..a3 and a7 without declaring them, so it can
/// overwrite its own `path` or `statbuf` operands before using them (EFAULT).
const STAT_REGS: bool = cfg!(any(target_arch = "riscv32", target_arch = "riscv64"));
/// x86 `sys_rt_sigaction` passes `sigsetsize` in edi, but the kernel reads the
/// 4th argument from esi, so the call fails with EINVAL whatever the size.
const SIGSETSIZE_REG: bool = cfg!(target_arch = "x86");

/// 32-bit `sys_lseek` splits the 64-bit offset over two registers for the
/// `lseek` syscall, which takes one, so its high half lands in `whence`.
/// riscv32 uses the `llseek` number with the `lseek` argument layout.
const LSEEK_SPLIT: bool =
    cfg!(any(target_arch = "x86", target_arch = "arm", target_arch = "riscv32"));
/// On arm the result's high half is read from r1, which still holds the
/// offset, so even `SEEK_SET` returns garbage. riscv32: see above.
const LSEEK_ANY: bool = cfg!(any(target_arch = "arm", target_arch = "riscv32"));
/// `LinuxStat` matches no kernel layout exactly. On x86_64 the kernel puts
/// `st_nlink` before `st_mode`, so `st_mode` reads the link count.
const STAT_MODE: bool = cfg!(target_arch = "x86_64");
/// x86 and arm use the old `stat` syscalls, whose struct has 16-bit fields,
/// so `st_size` reads another field.
const STAT_SIZE: bool = cfg!(any(target_arch = "x86", target_arch = "arm"));
/// riscv32 has no time32 syscalls (`clock_gettime`, `clock_getres`,
/// `nanosleep`) and no `fstat`/`newfstatat`: only the `*_time64` and `statx`
/// variants. devela's riscv constants are shared with riscv64.
/// (qemu-user may still accept some of them.)
const RV32_MISSING: bool = cfg!(target_arch = "riscv32");
/// `sys_dup2` uses `dup3`, which rejects `oldfd == newfd` with `EINVAL`.
const DUP2_SAME: bool =
    cfg!(any(target_arch = "aarch64", target_arch = "riscv32", target_arch = "riscv64"));
/// x86 uses `getdents`, with old `linux_dirent` records; the other targets
/// use `getdents64`.
const GETDENTS_FORMAT: bool = cfg!(target_arch = "x86");
/// `LinuxSigset` has one machine word per 31 signals: 4 bytes on 32-bit
/// targets, while the kernel's sigset is 8 bytes everywhere.
const SIGSET_SIZE: bool = cfg!(target_pointer_width = "32");
/// So on x86 and arm the kernel's `sigaction` is 4 bytes longer than
/// `LinuxSigaction`, and writes past its end.
const SIGACTION_SIZE: bool = cfg!(any(target_arch = "x86", target_arch = "arm"));
/// `LinuxSigaction` always has `sa_restorer`; riscv's kernel struct doesn't,
/// so the kernel reads the mask where devela puts the restorer.
const SIGACTION_LAYOUT: bool = cfg!(any(target_arch = "riscv32", target_arch = "riscv64"));

const RESULT_REG_ISSUE: &[u8] = b"result read from the syscall-number register";
const SIGSETSIZE_REG_ISSUE: &[u8] = b"sigsetsize passed in edi, not esi";
const STAT_REGS_ISSUE: &[u8] = b"undeclared registers overwrite operands";

/// Returns whether any of `issues` applies on this target, and the first one's name.
fn why(issues: &[(bool, &'static [u8])]) -> (bool, &'static [u8]) {
    for &(applies, name) in issues {
        if applies {
            return (true, name);
        }
    }
    (false, b"")
}

/// Runs `f` in a function of its own that is never inlined.
///
/// Every `sys_*` call goes through here. Several wrappers overwrite registers
/// without declaring them (x8 on aarch64, a7 and a0..a3 on riscv, rcx and r11
/// on x86_64), which is undefined behavior that can corrupt the caller's
/// values. Those registers are all caller-saved, so behind a call boundary the
/// damage can't reach the checks. (arm's r7 is callee-saved: see `ARM_R7`.)
#[inline(never)]
fn isolated<R>(f: impl FnOnce() -> R) -> R {
    f()
}

/* kernel ABI values (the same on every supported architecture) */

const ENOENT: i64 = 2;
const EBADF: i64 = 9;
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
    if ARM_R7 {
        s.section(b"sys_* wrappers");
        s.known(b"sys_* wrapper checks skipped", 0, false, true, b"arm wrappers overwrite r7 (UB)");
        return;
    }
    s.section(b"sys_* wrappers: descriptors");
    descriptors(s);
    s.section(b"sys_* wrappers: files");
    files(s);
    s.section(b"sys_* wrappers: process, time, random");
    process_time_random(s);
    s.section(b"sys_* wrappers: signals");
    signals(s);
}

// SAFETY (all sections): every call passes valid pointers sized for what the
// kernel writes, or deliberately invalid values the kernel rejects first.

fn descriptors(s: &mut Report) {
    unsafe {
        let mut fds: [c_int; 2] = [-1, -1];
        let r = isolated(|| Linux::sys_pipe2(fds.as_mut_ptr(), O_CLOEXEC));
        s.check(b"pipe2", r, r == 0 && fds[0] >= 0 && fds[1] >= 0);
        let (rfd, wfd) = (fds[0], fds[1]);

        #[cfg(any(target_arch = "x86_64", target_arch = "x86", target_arch = "arm"))]
        {
            let mut p: [c_int; 2] = [-1, -1];
            let r = isolated(|| Linux::sys_pipe(p.as_mut_ptr()));
            s.check(b"pipe", r, r == 0 && p[0] >= 0 && p[1] >= 0);
            let _ = (isolated(|| Linux::sys_close(p[0])), isolated(|| Linux::sys_close(p[1])));
        }

        let msg = b"devela";
        let (k, i) = (RESULT_REG, RESULT_REG_ISSUE);
        let r = isolated(|| Linux::sys_write(wfd, msg.as_ptr(), msg.len()));
        s.known(b"write", r as i64, r == msg.len() as isize, k, i);
        let mut n: c_int = -1;
        let r = isolated(|| Linux::sys_ioctl(rfd, FIONREAD, (&raw mut n).cast()));
        s.known(b"ioctl FIONREAD", r as i64, r == 0 && n == msg.len() as c_int, k, i);
        let mut buf = [0u8; 16];
        let r = isolated(|| Linux::sys_read(rfd, buf.as_mut_ptr(), buf.len()));
        let pass = r == msg.len() as isize && buf[..msg.len()] == msg[..];
        s.known(b"read", r as i64, pass, k, i);
        let r = isolated(|| Linux::sys_write(-1, msg.as_ptr(), msg.len()));
        s.known(b"write(-1)", r as i64, r as i64 == -EBADF, k, i);
        let r = isolated(|| Linux::sys_read(-1, buf.as_mut_ptr(), buf.len()));
        s.known(b"read(-1)", r as i64, r as i64 == -EBADF, k, i);

        let r = isolated(|| Linux::sys_fcntl(rfd, F_GETFD, 0));
        s.check(b"fcntl F_GETFD (cloexec)", r, r == FD_CLOEXEC);
        let r = isolated(|| Linux::sys_fcntl(rfd, F_GETFL, 0));
        s.check(b"fcntl F_GETFL read end", r, r >= 0 && r & O_ACCMODE == 0);
        let r = isolated(|| Linux::sys_fcntl(wfd, F_GETFL, 0));
        s.check(b"fcntl F_GETFL write end", r, r >= 0 && r & O_ACCMODE == O_WRONLY);
        let r = isolated(|| Linux::sys_fcntl(-1, F_GETFD, 0));
        s.check(b"fcntl(-1)", r, r as i64 == -EBADF);

        let d = isolated(|| Linux::sys_dup(rfd));
        s.check(b"dup", d as isize, d >= 0 && d != rfd);
        let r = isolated(|| Linux::sys_close(d));
        s.check(b"close(dup)", r, r == 0);
        let r = isolated(|| Linux::sys_close(d));
        s.check(b"close(closed)", r, r as i64 == -EBADF);

        let r = isolated(|| Linux::sys_dup2(rfd, 100));
        s.check(b"dup2(fd, 100)", r as isize, r == 100);
        let _ = isolated(|| Linux::sys_close(100));
        let r = isolated(|| Linux::sys_dup2(rfd, rfd));
        s.known(b"dup2(fd, fd)", r.into(), r == rfd, DUP2_SAME, b"dup3 rejects same fd");

        let mut st = LinuxStat::default();
        let r = isolated(|| Linux::sys_fstat(rfd, &raw mut st));
        let pass = r == 0 && st.st_mode & S_IFMT == S_IFIFO;
        let known = STAT_MODE || RV32_MISSING;
        s.known(b"fstat(pipe) st_mode is FIFO", r as i64, pass, known, b"LinuxStat layout");

        let r = isolated(|| Linux::sys_lseek(rfd, 0, SEEK_CUR));
        s.known(b"lseek(pipe)", r, r == -ESPIPE, LSEEK_SPLIT, b"32-bit lseek");

        let _ = (isolated(|| Linux::sys_close(rfd)), isolated(|| Linux::sys_close(wfd)));
    }
}

fn files(s: &mut Report) {
    unsafe {
        let r = isolated(|| Linux::sys_open(MISSING.as_ptr(), O_RDONLY, 0));
        s.check(b"open(missing)", r as isize, r as i64 == -ENOENT);
        let r = isolated(|| Linux::sys_openat(-1, c"relative".as_ptr(), O_RDONLY, 0));
        s.check(b"openat(bad dirfd)", r as isize, r as i64 == -EBADF);
        let r = isolated(|| Linux::sys_openat(AT_FDCWD, EXE.as_ptr(), O_RDONLY | O_CLOEXEC, 0));
        s.check(b"openat(AT_FDCWD, exe)", r as isize, r >= 0);
        let _ = isolated(|| Linux::sys_close(r));

        let fd = isolated(|| Linux::sys_open(EXE.as_ptr(), O_RDONLY | O_CLOEXEC, 0));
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

        let r = isolated(|| Linux::sys_lseek(fd, 100, SEEK_SET));
        s.known(b"lseek SEEK_SET 100", r, r == 100, LSEEK_ANY, b"32-bit lseek");
        let r = isolated(|| Linux::sys_lseek(fd, 10, SEEK_CUR));
        s.known(b"lseek SEEK_CUR +10", r, r == 110, LSEEK_SPLIT, b"32-bit lseek");
        let r = isolated(|| Linux::sys_lseek(fd, 0, SEEK_END));
        s.known(b"lseek SEEK_END", r, r == size, LSEEK_SPLIT, b"32-bit lseek");
        let r = isolated(|| Linux::sys_lseek(fd, 0, 99));
        s.known(b"lseek(bad whence)", r, r == -EINVAL, LSEEK_SPLIT, b"32-bit lseek");

        let mut st = LinuxStat::default();
        let r = isolated(|| Linux::sys_fstat(fd, &raw mut st)) as i64;
        let (k, i) = (STAT_MODE || RV32_MISSING, b"LinuxStat layout");
        s.known(
            b"fstat(exe) st_mode is regular",
            r,
            r == 0 && st.st_mode & S_IFMT == S_IFREG,
            k,
            i,
        );
        #[allow(clippy::useless_conversion, reason = "c_long is i32 on 32-bit targets")]
        let st_size = i64::from(st.st_size);
        let (k, i) = (STAT_SIZE || RV32_MISSING, b"LinuxStat layout");
        s.known(b"fstat(exe) st_size", st_size, r == 0 && st_size == size, k, i);
        let _ = isolated(|| Linux::sys_close(fd));

        // Under qemu-user this stats the emulator's binary: only the type is checked.
        let mut st = LinuxStat::default();
        let r = isolated(|| Linux::sys_stat(EXE.as_ptr(), &raw mut st)) as i64;
        let (k, i) =
            why(&[(STAT_REGS, STAT_REGS_ISSUE), (STAT_MODE || RV32_MISSING, b"LinuxStat layout")]);
        s.known(b"stat(exe) st_mode is regular", r, r == 0 && st.st_mode & S_IFMT == S_IFREG, k, i);
        let r = isolated(|| Linux::sys_stat(MISSING.as_ptr(), &raw mut st)) as i64;
        let (k, i) = why(&[(STAT_REGS, STAT_REGS_ISSUE), (RV32_MISSING, b"no stat on rv32")]);
        s.known(b"stat(missing)", r, r == -ENOENT, k, i);

        // Directory entries in getdents64 format: d_ino u64, d_off i64,
        // d_reclen u16 at 16, d_type u8 at 18, name at 19; records 8-aligned.
        let dir = isolated(|| Linux::sys_open(c"/".as_ptr(), O_RDONLY | O_CLOEXEC, 0));
        s.check(b"open(/)", dir as isize, dir >= 0);
        let mut ents = [0u64; 128];
        let n = isolated(|| {
            Linux::sys_getdents(dir, ents.as_mut_ptr().cast(), size_of::<[u64; 128]>())
        });
        let pass = n >= 24 && {
            let b = from_raw_parts(ents.as_ptr().cast::<u8>(), n as usize);
            let reclen = u16::from_ne_bytes([b[16], b[17]]) as usize;
            reclen >= 20
                && reclen.is_multiple_of(8)
                && reclen <= b.len()
                && b[19] != 0
                && b[19..reclen].contains(&0)
        };
        s.known(b"getdents: dirent64 records", n as i64, pass, GETDENTS_FORMAT, b"old getdents");
        let _ = isolated(|| Linux::sys_close(dir));
    }
}

fn process_time_random(s: &mut Report) {
    unsafe {
        let pid = isolated(|| Linux::sys_getpid());
        let raw = Linux::syscall0(SYS::GETPID);
        let (k, i) = (RESULT_REG, RESULT_REG_ISSUE);
        s.known(b"getpid", pid.into(), pid > 0 && pid as isize == raw, k, i);

        let mut buf = [0u8; 16];
        let r = isolated(|| Linux::sys_getrandom(buf.as_mut_ptr(), buf.len(), 0));
        s.known(b"getrandom", r as i64, r == buf.len() as isize, k, i);
        let r = isolated(|| Linux::sys_getrandom(buf.as_mut_ptr(), buf.len(), GRND_INVALID_FLAG));
        s.known(b"getrandom(bad flags)", r as i64, r as i64 == -EINVAL, k, i);

        let (k, i) = (RV32_MISSING, b"no time32 syscalls on rv32");
        let mut ts = LinuxTimespec::new(-1, -1);
        let r = isolated(|| Linux::sys_clock_gettime(LinuxClock::Monotonic, &raw mut ts));
        let pass = r == 0 && ts.tv_sec >= 0 && (0..1_000_000_000).contains(&ts.tv_nsec);
        s.known(b"clock_gettime(monotonic)", r as i64, pass, k, i);
        let mut ts = LinuxTimespec::new(-1, -1);
        let r = isolated(|| Linux::sys_clock_getres(LinuxClock::Monotonic, &raw mut ts));
        let pass = r == 0 && ts.tv_sec == 0 && ts.tv_nsec > 0;
        s.known(b"clock_getres(monotonic)", r as i64, pass, k, i);
        let (k, i) = why(&[(RV32_MISSING, i), (RESULT_REG, RESULT_REG_ISSUE)]);
        let req = LinuxTimespec::new(0, 1000);
        let r = isolated(|| Linux::sys_nanosleep(&raw const req, null_mut()));
        s.known(b"nanosleep(1us)", r as i64, r == 0, k, i);
        let req = LinuxTimespec::new(0, 2_000_000_000);
        let r = isolated(|| Linux::sys_nanosleep(&raw const req, null_mut()));
        s.known(b"nanosleep(bad nsec)", r as i64, r as i64 == -EINVAL, k, i);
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
        let r =
            isolated(|| Linux::sys_rt_sigaction(SIGUSR2, null(), null_mut(), LinuxSigset::size()));
        let (k, i) = why(&[
            (SIGSET_SIZE, b"LinuxSigset is 4 bytes on 32-bit"),
            (RESULT_REG, RESULT_REG_ISSUE),
        ]);
        s.known(b"rt_sigaction with LinuxSigset::size()", r as i64, r == 0, k, i);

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
        let r =
            isolated(|| Linux::sys_rt_sigaction(SIGUSR2, act_ptr, null_mut(), KERNEL_SIGSET_SIZE));
        let (k, i) = why(&[(RESULT_REG, RESULT_REG_ISSUE), (SIGSETSIZE_REG, SIGSETSIZE_REG_ISSUE)]);
        s.known(b"rt_sigaction(install)", r as i64, r == 0, k, i);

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
        let (k, i) = why(&[
            (SIGACTION_LAYOUT, b"riscv has no sa_restorer"),
            (SIGSETSIZE_REG, SIGSETSIZE_REG_ISSUE),
        ]);
        s.known(b"kernel sees LinuxSigaction's handler and mask", mask_bits as i64, pass, k, i);

        // Query into a guarded LinuxSigaction: the kernel must write within it.
        let mut out = Guarded { action: MaybeUninit::zeroed(), guard: [0x55; 16] };
        let r = isolated(|| {
            Linux::sys_rt_sigaction(SIGUSR2, null(), out.action.as_mut_ptr(), KERNEL_SIGSET_SIZE)
        });
        let pass = r == 0 && out.guard == [0x55; 16];
        let (k, i) =
            why(&[(SIGACTION_SIZE, b"kernel sigaction is larger"), (RESULT_REG, RESULT_REG_ISSUE)]);
        s.known(b"rt_sigaction writes within LinuxSigaction", r as i64, pass, k, i);

        let r =
            Linux::syscall4(SYS::RT_SIGACTION, SIGUSR2 as usize, (&raw const saved) as usize, 0, 8);
        s.check(b"rt_sigaction(restore, raw)", r, r == 0);

        let r = isolated(|| {
            Linux::sys_rt_sigaction(SIGUSR2, null(), null_mut(), KERNEL_SIGSET_SIZE - 1)
        });
        let (k, i) = (RESULT_REG, RESULT_REG_ISSUE);
        s.known(b"rt_sigaction(bad sigsetsize)", r as i64, r as i64 == -EINVAL, k, i);
    }
}
