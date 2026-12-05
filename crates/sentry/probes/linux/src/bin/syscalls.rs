//
//! Runs the raw syscall ABI suite as a freestanding static executable.
//!
//! No libc and no startup files: `_start` below aligns the stack and calls
//! [`sentry_main`], which prints one line per check and exits with the
//! number of failed checks. Build and run it with `../run.sh`.
//

#![no_std]
#![no_main]

use devela::{LINUX_SYS as SYS, Linux};

fn log(bytes: &[u8]) {
    let mut rest = bytes;
    while !rest.is_empty() {
        // SAFETY: `rest` is valid for reads of `rest.len()` bytes.
        let n = unsafe { Linux::syscall3(SYS::WRITE, 1, rest.as_ptr() as usize, rest.len()) };
        if n <= 0 {
            return;
        }
        rest = &rest[n as usize..];
    }
}

fn exit(code: usize) -> ! {
    loop {
        // SAFETY: exit_group terminates the process and never returns.
        let _ = unsafe { Linux::syscall1(SYS::EXIT_GROUP, code) };
    }
}

#[unsafe(no_mangle)]
extern "C" fn sentry_main() -> ! {
    let failed = sentry_linux::suite::run(log);
    log(if failed == 0 {
        b"all checks passed\n"
    } else {
        b"SOME CHECKS FAILED\n"
    });
    exit(failed as usize)
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    log(b"panic\n");
    exit(101)
}

/* entry points: clear the frame pointer, align the stack, call sentry_main */

#[cfg(target_arch = "x86_64")]
core::arch::global_asm!(
    ".globl _start",
    "_start:",
    "xor ebp, ebp",
    "and rsp, -16",
    "call {main}",
    "ud2",
    main = sym sentry_main,
);
#[cfg(target_arch = "x86")]
core::arch::global_asm!(
    ".globl _start",
    "_start:",
    "xor ebp, ebp",
    "and esp, -16",
    "call {main}",
    "ud2",
    main = sym sentry_main,
);
#[cfg(target_arch = "arm")]
core::arch::global_asm!(
    ".globl _start",
    ".type _start, %function",
    "_start:",
    "mov r0, #0",
    "mov lr, r0",
    "mov r0, sp",
    "bic r0, r0, #15",
    "mov sp, r0",
    "bl {main}",
    "udf #0",
    main = sym sentry_main,
);
#[cfg(target_arch = "aarch64")]
core::arch::global_asm!(
    ".globl _start",
    "_start:",
    "mov x29, xzr",
    "mov x30, xzr",
    "bl {main}",
    "brk #0",
    main = sym sentry_main,
);
#[cfg(any(target_arch = "riscv32", target_arch = "riscv64"))]
core::arch::global_asm!(
    ".globl _start",
    "_start:",
    "li ra, 0",
    "andi sp, sp, -16",
    "call {main}",
    "unimp",
    main = sym sentry_main,
);
