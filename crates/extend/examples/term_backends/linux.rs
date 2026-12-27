//! The `term_backends` comparison, over devela's Linux backend.
//!
//! - with `std`:
//!   `cargo run -p devela_extend --features term_linux,std --example term_backends_linux`
//! - without `std`, which needs aborting panics and its own link settings:
//!   ```sh
//!   cargo rustc --release -p devela_extend --features term_linux --example term_backends_linux \\
//!     --config 'profile.release.panic="abort"' --config 'profile.release.lto=true' \\
//!     -- -Clink-arg=-nostartfiles
//!   target/release/examples/term_backends_linux
//!   ```
//!
//! With unwinding panics, as in `cargo test`, the binary links `std` even if devela doesn't.
//!
//! Escape exits.

// a `no_std` binary only links when panics abort
#![cfg_attr(all(target_os = "linux", not(feature = "std"), panic = "abort"), no_std, no_main)]

#[cfg(target_os = "linux")]
mod shared;

#[cfg(target_os = "linux")]
fn main() -> devela::LinuxResult<()> {
    let backend = if cfg!(feature = "std") {
        "linux, with std"
    } else if cfg!(panic = "abort") {
        "linux, without std"
    } else {
        "linux, devela without std"
    };
    shared::run(<devela::TermLinux as devela::TermBackend>::open()?, backend)
}

#[cfg(all(target_os = "linux", not(feature = "std"), panic = "abort"))]
mod entry {
    use super::main;
    devela::linux_entry! { linux_result }
    devela::set_panic_handler! { loop }
}

#[cfg(not(target_os = "linux"))]
fn main() {
    println!("This example needs Linux.");
}
