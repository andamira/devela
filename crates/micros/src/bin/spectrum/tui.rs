//
//! ZX Spectrum 48K emulator, in the terminal.
//!
//! See `README.md` for its usage.
//

// It can also run directly over Linux without any library, and with `--cfg emu_libc`
// over the one of C, without `std`.
#![cfg_attr(any(target_os = "none", all(emu_libc, target_os = "linux")), no_std, no_main)]

#[cfg(any(target_os = "none", all(emu_libc, target_os = "linux")))]
mod free;

#[cfg(any(target_os = "none", all(target_os = "linux", any(emu_libc, panic = "abort"))))]
mod restore;

use devela_micros::Spectrum48App;

/// Returns the exit code.
#[cfg(any(target_os = "linux", target_os = "none"))]
fn run() -> u8 {
    use devela::{AppControlSet, TermBackend, TermLinux};
    use devela_micros::Spectrum48Term;

    // With `std` and `panic = "abort"`, like with `release-small`, nothing is dropped.
    #[cfg(all(target_os = "linux", panic = "abort", not(emu_libc)))]
    {
        let report = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore::terminal();
            report(info);
        }));
    }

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

#[cfg(not(any(target_os = "none", all(emu_libc, target_os = "linux"))))]
fn main() -> std::process::ExitCode {
    run().into()
}
