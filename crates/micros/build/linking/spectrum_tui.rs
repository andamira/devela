// build/linking/spectrum_tui.rs
//
//! Linking of `devela-spectrum-tui` without any library.
//

use super::super::Build;
use std::env;

pub(super) fn main() -> Result<(), Box<dyn core::error::Error>> {
    // The bare x86-64 target makes executables that relocate themselves when they start.
    // Nothing would do that here, so it needs a fixed address.
    // The bare targets for ARM and RISC-V already have one.
    if env::var("CARGO_CFG_TARGET_OS")? == "none" && env::var("CARGO_CFG_TARGET_ARCH")? == "x86_64"
    {
        Build::emit_link_arg_bin("devela-spectrum-tui", "--no-pie");
    }
    Ok(())
}
