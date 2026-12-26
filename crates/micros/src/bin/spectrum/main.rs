//
//! View a .scr file or run a .bin at 0x8000. By default stop at return or HALT.
//! With spectrum_x11 on Linux, omit the output to view the display (Esc closes snapshots; F10 closes a live machine).
//! With spectrum_roms the original ROM is embedded, if found, and --rom is optional.
//! Usage: spectrum [--rom 48.rom] [--turbo-tape] FILE.tap
//!        spectrum --boot [--rom 48.rom] [--tape FILE.tap [--autoload | --fast-load] [--manual-tape] [--turbo-tape]] [--frames N OUTPUT.scr|OUTPUT.ppm]
//!        spectrum [--live | --frames N] [--rom 48.rom] INPUT.bin|INPUT.scr [OUTPUT.ppm|OUTPUT.scr]
//

mod basic;
mod cli;
mod program;
mod screen;

#[cfg(all(feature = "spectrum_x11", target_os = "linux"))]
mod input;
#[cfg(all(feature = "spectrum_x11", target_os = "linux"))]
mod x11;

#[cfg(test)]
mod _test;

fn main() -> Result<(), String> {
    cli::run()
}
