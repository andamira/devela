//
//! Raw Linux syscall entry points.
//!
//! Each architecture module implements only the kernel calling convention
//! for zero to six arguments. Named syscall wrappers build on these.
//
// Values travel as machine words in both directions. The kernel reports
// failure by returning a negated errno in `-4095..=-1`.
//
// The vDSO and the i386 `__kernel_vsyscall` fast paths are not used.

use crate::{Linux, items};

#[cfg(target_arch = "x86_64")]
items! { mod x86_64; use x86_64 as arch; }
#[cfg(target_arch = "x86")]
items! { mod x86; use x86 as arch; }
#[cfg(target_arch = "arm")]
items! { mod arm; use arm as arch; }
#[cfg(target_arch = "aarch64")]
items! { mod aarch64; use aarch64 as arch; }
#[cfg(any_target_arch_riscv)]
items! { mod riscv; use riscv as arch; }

crate::CONST! {
_DOC_SYSCALL_N = r#"

Places `nr` and the arguments in the registers of the target's syscall
calling convention, traps into the kernel, and returns its result unchanged.

These are the primitives behind every named `sys_*` method. Prefer those,
or the safe methods built on them, unless a syscall has no wrapper yet.

# Returns
The raw kernel result: a non-negative value on success,
or a negated errno in `-4095..=-1` on failure.

# Safety
- `nr` must be a syscall number of the current target,
  such as a [`LINUX_SYS`][crate::LINUX_SYS] constant.
- Every argument must satisfy the contract of that syscall. In particular,
  pointers must be valid for all the reads and writes the kernel performs.
- Arguments are machine words. A value wider than a word, such as a 64-bit
  offset on a 32-bit target, must be split as that syscall requires.
- The syscall must not invalidate assumptions the program relies on,
  for example by unmapping memory that is still in use.
"#;
}

/// # Syscalls: raw entry.
impl Linux {
    #[must_use]
    #[inline(always)]
    /// Performs a raw syscall with no arguments.
    #[doc = _DOC_SYSCALL_N!()]
    pub unsafe fn syscall0(nr: isize) -> isize {
        unsafe { arch::syscall0(nr) }
    }
    #[must_use]
    #[inline(always)]
    /// Performs a raw syscall with 1 argument.
    #[doc = _DOC_SYSCALL_N!()]
    pub unsafe fn syscall1(nr: isize, a1: usize) -> isize {
        unsafe { arch::syscall1(nr, a1) }
    }
    #[must_use]
    #[inline(always)]
    /// Performs a raw syscall with 2 arguments.
    #[doc = _DOC_SYSCALL_N!()]
    pub unsafe fn syscall2(nr: isize, a1: usize, a2: usize) -> isize {
        unsafe { arch::syscall2(nr, a1, a2) }
    }
    #[must_use]
    #[inline(always)]
    /// Performs a raw syscall with 3 arguments.
    #[doc = _DOC_SYSCALL_N!()]
    pub unsafe fn syscall3(nr: isize, a1: usize, a2: usize, a3: usize) -> isize {
        unsafe { arch::syscall3(nr, a1, a2, a3) }
    }
    #[must_use]
    #[inline(always)]
    /// Performs a raw syscall with 4 arguments.
    #[doc = _DOC_SYSCALL_N!()]
    pub unsafe fn syscall4(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize) -> isize {
        unsafe { arch::syscall4(nr, a1, a2, a3, a4) }
    }
    #[must_use]
    #[inline(always)]
    /// Performs a raw syscall with 5 arguments.
    #[doc = _DOC_SYSCALL_N!()]
    #[rustfmt::skip]
    pub unsafe fn syscall5(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize)
        -> isize {
        unsafe { arch::syscall5(nr, a1, a2, a3, a4, a5) }
    }
    #[must_use]
    #[inline(always)]
    /// Performs a raw syscall with 6 arguments.
    #[doc = _DOC_SYSCALL_N!()]
    #[rustfmt::skip]
    pub unsafe fn syscall6(nr: isize, a1: usize, a2: usize, a3: usize, a4: usize, a5: usize,
        a6: usize) -> isize {
        unsafe { arch::syscall6(nr, a1, a2, a3, a4, a5, a6) }
    }
}
