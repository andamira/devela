//
//! ZX Spectrum 48K emulator, in the terminal.
//!
//! See `README.md` for its usage.
//

// It can also run directly over Linux, without any library.
#![cfg_attr(target_os = "none", no_std, no_main)]

extern crate alloc;

mod args;
mod cli;
mod export;
#[cfg(any(target_os = "linux", target_os = "none"))]
mod fit;
mod host;
#[cfg(any(target_os = "linux", target_os = "none"))]
mod info;
#[cfg(any(target_os = "linux", target_os = "none"))]
mod layout;
mod program;
#[cfg(any(target_os = "linux", target_os = "none"))]
mod session;
#[cfg(any(target_os = "linux", target_os = "none"))]
mod sound;
#[cfg_attr(
    not(any(target_os = "linux", target_os = "none")),
    allow(dead_code, reason = "without a frontend")
)]
mod tapes;
#[cfg(any(target_os = "linux", target_os = "none"))]
mod terminal;
mod volume;

// The tests of the shared modules, only in one of the executables.
#[cfg(test)]
mod _test;

/// Returns the exit code.
fn run() -> u8 {
    #[cfg(any(target_os = "linux", target_os = "none"))]
    return cli::run(terminal::Terminal::default());
    #[cfg(not(any(target_os = "linux", target_os = "none")))]
    cli::run(cli::Headless)
}

#[cfg(not(target_os = "none"))]
fn main() -> std::process::ExitCode {
    run().into()
}
