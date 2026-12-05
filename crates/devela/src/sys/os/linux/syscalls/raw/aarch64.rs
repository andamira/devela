//
//! Raw syscall entry for aarch64.
//
// - instruction: `svc 0`
// - number: x8 · arguments: x0..x5 · result: x0
// - The kernel preserves every other register.
//
// - https://man7.org/linux/man-pages/man2/syscall.2.html

use crate::asm;

#[inline(always)]
pub(super) unsafe fn syscall0(nr: isize) -> isize {
    let ret;
    unsafe {
        asm!(
            "svc 0",
            in("x8") nr,
            lateout("x0") ret,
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
            "svc 0",
            in("x8") nr,
            inlateout("x0") a1 => ret,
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
            "svc 0",
            in("x8") nr,
            inlateout("x0") a1 => ret,
            in("x1") a2,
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
            "svc 0",
            in("x8") nr,
            inlateout("x0") a1 => ret,
            in("x1") a2,
            in("x2") a3,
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
            "svc 0",
            in("x8") nr,
            inlateout("x0") a1 => ret,
            in("x1") a2,
            in("x2") a3,
            in("x3") a4,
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
            "svc 0",
            in("x8") nr,
            inlateout("x0") a1 => ret,
            in("x1") a2,
            in("x2") a3,
            in("x3") a4,
            in("x4") a5,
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
            "svc 0",
            in("x8") nr,
            inlateout("x0") a1 => ret,
            in("x1") a2,
            in("x2") a3,
            in("x3") a4,
            in("x4") a5,
            in("x5") a6,
            options(nostack)
        );
    }
    ret
}
