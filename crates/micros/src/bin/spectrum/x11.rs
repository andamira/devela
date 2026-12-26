//
//! ZX Spectrum 48K emulator, in an X11 window.
//!
//! See `README.md` for its usage.
//

mod cli;
mod export;
mod program;
#[cfg(target_os = "linux")]
mod window;

fn main() -> std::process::ExitCode {
    #[cfg(target_os = "linux")]
    return cli::run(window::Window);
    #[cfg(not(target_os = "linux"))]
    cli::run(cli::Headless)
}
