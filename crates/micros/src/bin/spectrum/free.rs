//
//! What an executable needs to run directly over Linux, without any library.
//

use core::{
    fmt::{self, Write},
    panic::PanicInfo,
};
use devela::{AllocLinuxMmap, Linux, LinuxTermios};

/// The file descriptors of the standard output and error.
const OUTPUT: i32 = 1;
const ERROR: i32 = 2;

devela::linux_entry! { main_body: i32::from(crate::run()) }
devela::set_panic_handler! { custom, panicked }

#[global_allocator]
static ALLOCATOR: AllocLinuxMmap = AllocLinuxMmap::INIT;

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
    Linux::exit(101)
}

/// Writes without allocating.
struct StdErr;
impl Write for StdErr {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        Linux::write_fd_all(ERROR, text.as_bytes()).map_err(|_| fmt::Error)
    }
}
