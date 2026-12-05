//
//! Raw syscall entry for x86 (i386).
//
// - instruction: `int 0x80`
// - number: eax · arguments: ebx, ecx, edx, esi, edi, ebp · result: eax
// - The kernel preserves every other register.
//
// Rust doesn't accept esi (LLVM's base pointer on x86) or ebp (the frame
// pointer) as operands, but the 4th and 6th arguments must be there:
// - 4 arguments: the 4th travels in a free register and is swapped into esi
//   around the trap, so both registers end up as they started.
// - 5 and 6 arguments: eax, ebx, ecx, edx and edi are all taken by fixed
//   operands, which leaves no free register to bring in the rest. These go
//   through a small array in memory pointed to by eax. The asm saves esi
//   (and ebp), loads them from the array, loads the number into eax last,
//   and restores them after the trap. Because of the pushes, these blocks
//   don't use `options(nostack)`.
//
// - https://man7.org/linux/man-pages/man2/syscall.2.html

use crate::asm;

#[inline(always)]
pub(super) unsafe fn syscall0(nr: isize) -> isize {
    let ret;
    unsafe {
        asm!(
            "int 0x80",
            inlateout("eax") nr => ret,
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
            "int 0x80",
            inlateout("eax") nr => ret,
            in("ebx") a1,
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
            "int 0x80",
            inlateout("eax") nr => ret,
            in("ebx") a1,
            in("ecx") a2,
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
            "int 0x80",
            inlateout("eax") nr => ret,
            in("ebx") a1,
            in("ecx") a2,
            in("edx") a3,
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
            "xchg esi, {a4}",
            "int 0x80",
            "xchg esi, {a4}",
            a4 = in(reg) a4,
            inlateout("eax") nr => ret,
            in("ebx") a1,
            in("ecx") a2,
            in("edx") a3,
            options(nostack)
        );
    }
    ret
}
#[inline(always)]
#[rustfmt::skip]
pub(super) unsafe fn syscall5(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize)
    -> isize {
    // [number, a4]
    let args: [usize; 2] = [nr as usize, a4];
    let ret;
    unsafe {
        asm!(
            "push esi",
            "mov esi, dword ptr [eax + 4]",
            "mov eax, dword ptr [eax]",
            "int 0x80",
            "pop esi",
            inlateout("eax") &raw const args => ret,
            in("ebx") a1,
            in("ecx") a2,
            in("edx") a3,
            in("edi") a5,
        );
    }
    ret
}
#[inline(always)]
#[rustfmt::skip]
pub(super) unsafe fn syscall6(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize,
    a6: usize) -> isize {
    // [number, a4, a6]
    let args: [usize; 3] = [nr as usize, a4, a6];
    let ret;
    unsafe {
        asm!(
            "push ebp",
            "push esi",
            "mov esi, dword ptr [eax + 4]",
            "mov ebp, dword ptr [eax + 8]",
            "mov eax, dword ptr [eax]",
            "int 0x80",
            "pop esi",
            "pop ebp",
            inlateout("eax") &raw const args => ret,
            in("ebx") a1,
            in("ecx") a2,
            in("edx") a3,
            in("edi") a5,
        );
    }
    ret
}
