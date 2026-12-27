//
//! ZX Spectrum 48K emulator, in an X11 window.
//!
//! See `README.md` for its usage.
//

mod args;
mod cli;
mod export;
#[cfg(target_os = "linux")]
mod fit;
#[cfg(target_os = "linux")]
mod info;
#[cfg(target_os = "linux")]
mod layout;
mod program;
#[cfg(target_os = "linux")]
mod session;
#[cfg(target_os = "linux")]
mod window;

fn main() -> std::process::ExitCode {
    #[cfg(target_os = "linux")]
    return cli::run(window::Window::default());
    #[cfg(not(target_os = "linux"))]
    cli::run(cli::Headless)
}
