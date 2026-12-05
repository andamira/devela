//
//! Raw syscall entry for riscv32 and riscv64.
//
// - instruction: `ecall`
// - number: a7 · arguments: a0..a5 · result: a0
// - The kernel preserves every other register.
//
// - https://man7.org/linux/man-pages/man2/syscall.2.html

use crate::asm;

#[inline(always)]
pub(super) unsafe fn syscall0(nr: isize) -> isize {
    let ret;
    unsafe {
        asm!(
            "ecall",
            in("a7") nr,
            lateout("a0") ret,
            options(nostack)
        );
    }
    ret
}
#[inline(always)]
pub(super) unsafe fn syscall1(nr: isize, a1: usize) -> isize {
    let ret;
    unsafe {
        asm!(
            "ecall",
            in("a7") nr,
            inlateout("a0") a1 => ret,
            options(nostack)
        );
    }
    ret
}
#[inline(always)]
pub(super) unsafe fn syscall2(nr: isize, a1: usize, a2: usize) -> isize {
    let ret;
    unsafe {
        asm!(
            "ecall",
            in("a7") nr,
            inlateout("a0") a1 => ret,
            in("a1") a2,
            options(nostack)
        );
    }
    ret
}
#[inline(always)]
pub(super) unsafe fn syscall3(nr: isize, a1: usize, a2: usize, a3: usize) -> isize {
    let ret;
    unsafe {
        asm!(
            "ecall",
            in("a7") nr,
            inlateout("a0") a1 => ret,
            in("a1") a2,
            in("a2") a3,
            options(nostack)
        );
    }
    ret
}
#[inline(always)]
pub(super) unsafe fn syscall4(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize) -> isize {
    let ret;
    unsafe {
        asm!(
            "ecall",
            in("a7") nr,
            inlateout("a0") a1 => ret,
            in("a1") a2,
            in("a2") a3,
            in("a3") a4,
            options(nostack)
        );
    }
    ret
}
#[inline(always)]
#[rustfmt::skip]
pub(super) unsafe fn syscall5(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize)
    -> isize {
    let ret;
    unsafe {
        asm!(
            "ecall",
            in("a7") nr,
            inlateout("a0") a1 => ret,
            in("a1") a2,
            in("a2") a3,
            in("a3") a4,
            in("a4") a5,
            options(nostack)
        );
    }
    ret
}
#[inline(always)]
#[rustfmt::skip]
pub(super) unsafe fn syscall6(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize,
    a6: usize) -> isize {
    let ret;
    unsafe {
        asm!(
            "ecall",
            in("a7") nr,
            inlateout("a0") a1 => ret,
            in("a1") a2,
            in("a2") a3,
            in("a3") a4,
            in("a4") a5,
            in("a5") a6,
            options(nostack)
        );
    }
    ret
}
