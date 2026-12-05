//
//! One exported function per raw syscall arity, for code inspection.
//!
//! Each takes the number and arguments in the C calling convention, so the
//! listing shows exactly how they are moved into the syscall registers.
//!
//! # Safety
//! Each function has the safety contract of the `Linux::syscallN` it calls.
//

#![allow(clippy::missing_safety_doc, reason = "documented once above")]

use devela::Linux;

#[unsafe(no_mangle)]
#[inline(never)]
pub unsafe extern "C" fn probe_syscall0(nr: isize) -> isize {
    unsafe { Linux::syscall0(nr) }
}
#[unsafe(no_mangle)]
#[inline(never)]
pub unsafe extern "C" fn probe_syscall1(nr: isize, a1: usize) -> isize {
    unsafe { Linux::syscall1(nr, a1) }
}
#[unsafe(no_mangle)]
#[inline(never)]
pub unsafe extern "C" fn probe_syscall2(nr: isize, a1: usize, a2: usize) -> isize {
    unsafe { Linux::syscall2(nr, a1, a2) }
}
#[unsafe(no_mangle)]
#[inline(never)]
pub unsafe extern "C" fn probe_syscall3(nr: isize, a1: usize, a2: usize, a3: usize) -> isize {
    unsafe { Linux::syscall3(nr, a1, a2, a3) }
}
#[unsafe(no_mangle)]
#[inline(never)]
#[rustfmt::skip]
pub unsafe extern "C" fn probe_syscall4(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize)
    -> isize {
    unsafe { Linux::syscall4(nr, a1, a2, a3, a4) }
}
#[unsafe(no_mangle)]
#[inline(never)]
#[rustfmt::skip]
pub unsafe extern "C" fn probe_syscall5(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize,
    a5: usize) -> isize {
    unsafe { Linux::syscall5(nr, a1, a2, a3, a4, a5) }
}
#[unsafe(no_mangle)]
#[inline(never)]
#[rustfmt::skip]
pub unsafe extern "C" fn probe_syscall6(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize,
    a5: usize, a6: usize) -> isize {
    unsafe { Linux::syscall6(nr, a1, a2, a3, a4, a5, a6) }
}
