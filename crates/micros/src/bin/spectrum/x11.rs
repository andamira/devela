//
//! ZX Spectrum 48K emulator, in an X11 window.
//!
//! See `README.md` for its usage.
//

use devela_micros::Spectrum48App;

#[cfg(target_os = "linux")]
mod window;

fn main() -> std::process::ExitCode {
    #[cfg(target_os = "linux")]
    let front = window::Window;
    #[cfg(not(target_os = "linux"))]
    let front = ();
    Spectrum48App::run(env!("CARGO_BIN_NAME"), front).into()
}
