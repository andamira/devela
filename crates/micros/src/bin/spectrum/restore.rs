//
//! Leaves the terminal usable after a panic, when nothing is dropped.
//

use devela::{Linux, LinuxTermios};

const OUTPUT: i32 = 1;

/// Restores the colors, the synchronized output, the reports of the focus,
/// the Kitty keyboard, the cursor and the main screen.
const RESTORE: &[u8] = b"\x1b[0m\x1b[?2026l\x1b[?1004l\x1b[<u\x1b[?25h\x1b[?1049l";

/// Restores the terminal, when the output is one.
pub(crate) fn terminal() {
    if Linux::is_terminal_fd(OUTPUT) {
        let _ = Linux::write_fd_all(OUTPUT, RESTORE);
        let _ = LinuxTermios::reset_cooked_mode();
    }
}
