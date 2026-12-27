//
//! ZX Spectrum 48K emulator, in the terminal.
//!
//! See `README.md` for its usage.
//

// It can also run directly over Linux, without any library.
#![cfg_attr(target_os = "none", no_std, no_main)]

#[cfg(target_os = "none")]
mod free;

use devela_micros::Spectrum48App;

/// Returns the exit code.
#[cfg(any(target_os = "linux", target_os = "none"))]
fn run() -> u8 {
    use devela::{AppControlSet, TermBackend, TermLinux};
    use devela_micros::Spectrum48Term;

    let terminal = Spectrum48Term::<TermLinux>::new(|| {
        let mut term = <TermLinux as TermBackend>::open()?;
        // Leaves the terminal as it was also when it's asked to finish.
        term.listen_app_controls(AppControlSet::Terminate | AppControlSet::Hangup);
        Ok(term)
    });
    Spectrum48App::run(env!("CARGO_BIN_NAME"), terminal)
}
#[cfg(not(any(target_os = "linux", target_os = "none")))]
fn run() -> u8 {
    Spectrum48App::run(env!("CARGO_BIN_NAME"), ())
}

#[cfg(not(target_os = "none"))]
fn main() -> std::process::ExitCode {
    run().into()
}
