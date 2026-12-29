#!/usr/bin/env -S rust-script -c
//! ```cargo
//! [package]
//! name = "pulse_wire_capture"
//! [dependencies.devela]
//! path = "../../../.."
//! # git = "https://github.com/andamira/devela"
//! features = ["pulse_wire", "std"]
//! ```
//
// Records two seconds, showing how loud they are, and plays them.
//
// Without arguments it records from the default source.
// With the name of a source it records from it instead,
// like the monitor of a sink, to record what is being played.

use devela::{AudioChannels, PcmSample, PcmSpec, PulseConfig, PulseWire, PulseWireError};
use devela::{CString, ConstInit, Env};

const RATE: u32 = 48_000;

fn main() -> Result<(), PulseWireError> {
    let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Mono, RATE);
    let config = PulseConfig {
        app_name: c"devela pulse_wire_capture example",
        ..PulseConfig::INIT
    };
    let source = Env::args().nth(1).map(|name| CString::new(name).unwrap());
    let mut input = match &source {
        Some(source) => PulseWire::open_capture_on(source, spec, config)?,
        None => PulseWire::open_capture_with(spec, config)?,
    };

    println!("recording...");
    let mut recorded = Vec::new();
    let mut chunk = [0i16; RATE as usize / 10];
    for _ in 0..20 {
        input.read_into(&mut chunk)?;
        let peak = chunk.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        println!("{}", "#".repeat(usize::from(peak) * 60 / 32_768));
        recorded.extend_from_slice(&chunk);
    }
    drop(input);

    println!("playing...");
    let mut out = PulseWire::open_playback_with(spec, config)?;
    out.write_from(&recorded)?;
    out.drain()
}
