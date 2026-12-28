//
//! What an executable needs to run over Linux without `std`, either without any library,
//! or over the one of C, that can then link others like libpulse.
//

use core::{
    fmt::{self, Write},
    panic::PanicInfo,
};
use devela::{AllocLinuxMmap, Linux};

/// The file descriptor of the standard error.
const ERROR: i32 = 2;

devela::set_panic_handler! { custom, panicked }

#[global_allocator]
static ALLOCATOR: AllocLinuxMmap = AllocLinuxMmap::INIT;

#[cfg(target_os = "none")]
devela::linux_entry! { main_body: i32::from(crate::run()) }

/// What's needed over the library of C, that calls `main`.
#[cfg(not(target_os = "none"))]
mod libc {
    #[link(name = "c")]
    unsafe extern "C" {}

    #[unsafe(no_mangle)]
    extern "C" fn main() -> i32 {
        crate::run().into()
    }

    // The precompiled `alloc` refers to these, but nothing unwinds with `panic = "abort"`.
    #[unsafe(no_mangle)]
    extern "C" fn rust_eh_personality() {}
    #[unsafe(no_mangle)]
    extern "C" fn _Unwind_Resume() -> ! {
        devela::Linux::exit(101)
    }
}

/// Says what happened, where it can be seen, and finishes like `std` does.
fn panicked(info: &PanicInfo<'_>) -> ! {
    // Nothing is dropped, so what was changed in the terminal is still there.
    crate::restore::terminal();
    let _ = writeln!(StdErr, "{info}");
    Linux::exit(101)
}

/// Writes without allocating.
struct StdErr;
impl Write for StdErr {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        Linux::write_fd_all(ERROR, text.as_bytes()).map_err(|_| fmt::Error)
    }
}
