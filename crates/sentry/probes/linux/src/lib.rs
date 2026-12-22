//
//! Linux syscall probes.
//!
//! - [`probe`]: one exported function per raw syscall arity,
//!   for inspecting the generated code (`./check-asm.sh`).
//! - [`suite`]: runtime checks of the raw syscall ABI.
//! - [`wrappers`]: runtime checks of the `Linux::sys_*` wrappers,
//!   with the known issues of each target.
//! - [`pty`]: runtime checks of running programs in a pseudoterminal.
//!
//! The last three run in the `syscalls` binary on every target (`./run.sh`).
//

#![no_std]

pub mod probe;
pub mod pty;
pub mod report;
pub mod suite;
pub mod wrappers;

/// The syscall surface the suite runs against.
mod sc {
    use devela::{LINUX_SYS as SYS, Linux};

    pub const GETPID: isize = SYS::GETPID;
    pub const CLOSE: isize = SYS::CLOSE;
    pub const KILL: isize = SYS::KILL;
    pub const GETRANDOM: isize = SYS::GETRANDOM;
    pub const RT_SIGACTION: isize = SYS::RT_SIGACTION;
    pub const PRCTL: isize = SYS::PRCTL;
    // riscv32 only has futex_time64.
    #[cfg(not(target_arch = "riscv32"))]
    pub const FUTEX: isize = SYS::FUTEX;
    #[cfg(target_arch = "riscv32")]
    pub const FUTEX: isize = SYS::FUTEX_TIME64;

    #[inline(always)]
    pub unsafe fn syscall0(nr: isize) -> isize {
        unsafe { Linux::syscall0(nr) }
    }
    #[inline(always)]
    pub unsafe fn syscall1(nr: isize, a1: usize) -> isize {
        unsafe { Linux::syscall1(nr, a1) }
    }
    #[inline(always)]
    pub unsafe fn syscall2(nr: isize, a1: usize, a2: usize) -> isize {
        unsafe { Linux::syscall2(nr, a1, a2) }
    }
    #[inline(always)]
    pub unsafe fn syscall3(nr: isize, a1: usize, a2: usize, a3: usize) -> isize {
        unsafe { Linux::syscall3(nr, a1, a2, a3) }
    }
    #[inline(always)]
    pub unsafe fn syscall4(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize) -> isize {
        unsafe { Linux::syscall4(nr, a1, a2, a3, a4) }
    }
    #[inline(always)]
    #[rustfmt::skip]
    pub unsafe fn syscall5(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize)
        -> isize {
        unsafe { Linux::syscall5(nr, a1, a2, a3, a4, a5) }
    }
    #[inline(always)]
    #[rustfmt::skip]
    pub unsafe fn syscall6(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize,
        a6: usize) -> isize {
        unsafe { Linux::syscall6(nr, a1, a2, a3, a4, a5, a6) }
    }
}
