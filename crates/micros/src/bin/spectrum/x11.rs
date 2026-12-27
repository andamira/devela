//
//! ZX Spectrum 48K emulator, in an X11 window.
//!
//! See `README.md` for its usage.
//

extern crate alloc;

mod args;
mod cli;
mod export;
#[cfg(target_os = "linux")]
mod fit;
#[cfg(target_os = "linux")]
mod info;
#[cfg(target_os = "linux")]
mod layout;
mod host;
mod program;
#[cfg(target_os = "linux")]
mod session;
#[cfg(target_os = "linux")]
mod sound;
#[cfg_attr(not(target_os = "linux"), allow(dead_code, reason = "without a frontend"))]
mod tapes;
mod volume;
#[cfg(target_os = "linux")]
mod window;

fn main() -> std::process::ExitCode {
    #[cfg(target_os = "linux")]
    return cli::run(window::Window::default()).into();
    #[cfg(not(target_os = "linux"))]
    cli::run(cli::Headless).into()
}
