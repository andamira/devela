//
//! Raw syscall entry for arm (EABI).
//
// - instruction: `svc 0`
// - number: r7 · arguments: r0..r5 · result: r0
// - The kernel preserves every other register.
//
// r7 is the frame pointer in Thumb mode, where Rust doesn't accept it as an
// operand (WAIT: https://github.com/rust-lang/rust/issues/85056). Instead of
// declaring it, each call saves it on the stack, loads the number, and
// restores it afterwards. This works in both ARM and Thumb modes. Because of
// that push, these blocks don't use `options(nostack)`.
//
// - https://man7.org/linux/man-pages/man2/syscall.2.html

use crate::asm;

#[inline(always)]
pub(super) unsafe fn syscall0(nr: isize) -> isize {
    let ret;
    unsafe {
        asm!(
            "push {{r7}}",
            "mov r7, {nr}",
            "svc 0",
            "pop {{r7}}",
            nr = in(reg) nr,
            lateout("r0") ret,
        );
    }
    ret
}
#[inline(always)]
pub(super) unsafe fn syscall1(nr: isize, a1: usize) -> isize {
    let ret;
    unsafe {
        asm!(
            "push {{r7}}",
            "mov r7, {nr}",
            "svc 0",
            "pop {{r7}}",
            nr = in(reg) nr,
            inlateout("r0") a1 => ret,
        );
    }
    ret
}
#[inline(always)]
pub(super) unsafe fn syscall2(nr: isize, a1: usize, a2: usize) -> isize {
    let ret;
    unsafe {
        asm!(
            "push {{r7}}",
            "mov r7, {nr}",
            "svc 0",
            "pop {{r7}}",
            nr = in(reg) nr,
            inlateout("r0") a1 => ret,
            in("r1") a2,
        );
    }
    ret
}
#[inline(always)]
pub(super) unsafe fn syscall3(nr: isize, a1: usize, a2: usize, a3: usize) -> isize {
    let ret;
    unsafe {
        asm!(
            "push {{r7}}",
            "mov r7, {nr}",
            "svc 0",
            "pop {{r7}}",
            nr = in(reg) nr,
            inlateout("r0") a1 => ret,
            in("r1") a2,
            in("r2") a3,
        );
    }
    ret
}
#[inline(always)]
pub(super) unsafe fn syscall4(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize) -> isize {
    let ret;
    unsafe {
        asm!(
            "push {{r7}}",
            "mov r7, {nr}",
            "svc 0",
            "pop {{r7}}",
            nr = in(reg) nr,
            inlateout("r0") a1 => ret,
            in("r1") a2,
            in("r2") a3,
            in("r3") a4,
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
            "push {{r7}}",
            "mov r7, {nr}",
            "svc 0",
            "pop {{r7}}",
            nr = in(reg) nr,
            inlateout("r0") a1 => ret,
            in("r1") a2,
            in("r2") a3,
            in("r3") a4,
            in("r4") a5,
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
            "push {{r7}}",
            "mov r7, {nr}",
            "svc 0",
            "pop {{r7}}",
            nr = in(reg) nr,
            inlateout("r0") a1 => ret,
            in("r1") a2,
            in("r2") a3,
            in("r3") a4,
            in("r4") a5,
            in("r5") a6,
        );
    }
    ret
}
