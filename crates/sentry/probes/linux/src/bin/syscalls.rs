//
//! Runs the raw syscall ABI suite as a freestanding static executable.
//!
//! No libc and no startup files: `_start` below aligns the stack and calls
//! [`sentry_main`], which prints one line per check and exits with the
//! number of unexpected failures. Build and run it with `../run.sh`.
//

#![no_std]
#![no_main]

use devela::{LINUX_SYS as SYS, Linux, is};
use sentry_linux::report::Report;

fn log(bytes: &[u8]) {
    let mut rest = bytes;
    while !rest.is_empty() {
        // SAFETY: `rest` is valid for reads of `rest.len()` bytes.
        let n = unsafe { Linux::syscall3(SYS::WRITE, 1, rest.as_ptr() as usize, rest.len()) };
        is! { n <= 0, return }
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
    let mut report = Report::new(log);
    sentry_linux::suite::run(&mut report);
    sentry_linux::pty::run(&mut report);
    sentry_linux::wrappers::run(&mut report);
    report.summary();
    report.log(is![report.failed == 0, b"no unexpected failures\n", b"SOME CHECKS FAILED\n"]);
    exit(report.failed as usize)
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    log(b"panic\n");
    exit(101)
}

/// Required by the prebuilt `core` and `compiler_builtins`.
///
/// They're compiled with unwinding, so their unwind tables can name this
/// routine: on arm whenever one of their functions is linked (e.g. 64-bit
/// division), elsewhere in unoptimized builds. This binary aborts on panic,
/// so nothing ever calls it.
#[unsafe(no_mangle)]
extern "C" fn rust_eh_personality() {}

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
    ".arm", // in Thumb builds too: the symbol is ARM, `bl` becomes `blx`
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

/// Memory routines for linking without libc.
///
/// The compiler may turn any copy, fill or comparison into a call to
/// `memcpy`, `memmove`, `memset`, `memcmp` or `bcmp`. `*-linux-*` targets
/// expect libc to provide them, and their `compiler_builtins` doesn't, so
/// this binary does. Bare-metal targets already get them from
/// `compiler_builtins`.
///
/// Volatile accesses stop the optimizer from recognizing these loops and
/// turning them back into calls to the very function being defined.
/// Speed doesn't matter here.
#[cfg(target_os = "linux")]
mod mem {
    use devela::{Ptr, c_char, c_int, c_void, is, whilst};

    #[unsafe(no_mangle)]
    unsafe extern "C" fn memcpy(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void {
        let (d, s) = (dst.cast::<u8>(), src.cast::<u8>());
        let mut i = 0;
        while i < n {
            // SAFETY: the caller guarantees both ranges are valid for `n` bytes.
            unsafe { Ptr::write_volatile(d.add(i), Ptr::read_volatile(s.add(i))) };
            i += 1;
        }
        dst
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn memmove(dst: *mut c_void, src: *const c_void, n: usize) -> *mut c_void {
        if (dst as usize) <= (src as usize) {
            // SAFETY: copying forwards never overwrites bytes still to be read.
            unsafe { memcpy(dst, src, n) }
        } else {
            let (d, s) = (dst.cast::<u8>(), src.cast::<u8>());
            let mut i = n;
            while i > 0 {
                i -= 1;
                // SAFETY: as in memcpy; copying backwards for overlapping ranges.
                unsafe { Ptr::write_volatile(d.add(i), Ptr::read_volatile(s.add(i))) };
            }
            dst
        }
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn strlen(s: *const c_char) -> usize {
        let mut n = 0;
        // SAFETY: the caller guarantees `s` is null-terminated.
        while unsafe { Ptr::read_volatile(s.add(n)) } != 0 {
            n += 1;
        }
        n
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn memset(dst: *mut c_void, c: c_int, n: usize) -> *mut c_void {
        let d = dst.cast::<u8>();
        whilst! { i in 0.. n; {
            // SAFETY: the caller guarantees `dst` is valid for `n` bytes.
            unsafe { Ptr::write_volatile(d.add(i), c as u8) };
        }}
        dst
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int {
        let (a, b) = (a.cast::<u8>(), b.cast::<u8>());
        whilst! { i in 0.. n; {
            // SAFETY: the caller guarantees both ranges are valid for `n` bytes.
            let (x, y) = unsafe { (Ptr::read_volatile(a.add(i)), Ptr::read_volatile(b.add(i))) };
            is! { x != y, return c_int::from(x) - c_int::from(y) }
        }}
        0
    }

    #[unsafe(no_mangle)]
    unsafe extern "C" fn bcmp(a: *const c_void, b: *const c_void, n: usize) -> c_int {
        // SAFETY: same contract as memcmp.
        unsafe { memcmp(a, b, n) }
    }
}
