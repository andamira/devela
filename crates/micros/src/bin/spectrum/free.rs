//
//! What an executable needs to run over Linux without `std`, either without any library,
//! or over the one of C, that can then link others like libpulse.
//

use core::{
    fmt::{self, Write},
    panic::PanicInfo,
};
use devela::{AllocLinuxMmap, Linux, LinuxTermios};

/// The file descriptors of the standard output and error.
const OUTPUT: i32 = 1;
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
    unsafe extern "C" {
        /// Ends the process, with all of its threads.
        pub safe fn _exit(status: i32) -> !;
    }

    #[unsafe(no_mangle)]
    extern "C" fn main() -> i32 {
        crate::run().into()
    }

    // The precompiled `alloc` refers to these, but nothing unwinds with `panic = "abort"`.
    #[unsafe(no_mangle)]
    extern "C" fn rust_eh_personality() {}
    #[unsafe(no_mangle)]
    extern "C" fn _Unwind_Resume() -> ! {
        _exit(101)
    }
}

/// Leaves the terminal usable: the colors, the synchronized output, the reports of the
/// focus, the Kitty keyboard, the cursor and the main screen.
const RESTORE: &[u8] = b"\x1b[0m\x1b[?2026l\x1b[?1004l\x1b[<u\x1b[?25h\x1b[?1049l";

/// Says what happened, where it can be seen, and finishes like `std` does.
fn panicked(info: &PanicInfo<'_>) -> ! {
    // Nothing is dropped, so what was changed in the terminal is still there.
    if Linux::is_terminal_fd(OUTPUT) {
        let _ = Linux::write_fd_all(OUTPUT, RESTORE);
        let _ = LinuxTermios::reset_cooked_mode();
    }
    let _ = writeln!(StdErr, "{info}");
    exit(101)
}

/// Ends the program, even from another thread, like the one of the sound.
fn exit(status: i32) -> ! {
    #[cfg(target_os = "none")]
    Linux::exit(status);
    #[cfg(not(target_os = "none"))]
    libc::_exit(status)
}

/// Writes without allocating.
struct StdErr;
impl Write for StdErr {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        Linux::write_fd_all(ERROR, text.as_bytes()).map_err(|_| fmt::Error)
    }
}
