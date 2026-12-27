//
//! ZX Spectrum 48K emulator, in the terminal.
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
#[cfg_attr(not(target_os = "linux"), allow(dead_code, reason = "without a frontend"))]
mod tapes;
#[cfg(target_os = "linux")]
mod terminal;

// The tests of the shared modules, only in one of the executables.
#[cfg(test)]
mod _test;

fn main() -> std::process::ExitCode {
    #[cfg(target_os = "linux")]
    return cli::run(terminal::Terminal::default());
    #[cfg(not(target_os = "linux"))]
    cli::run(cli::Headless)
}
