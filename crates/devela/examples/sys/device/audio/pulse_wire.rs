#!/usr/bin/env -S rust-script -c
//! ```cargo
//! [package]
//! name = "pulse_wire"
//! [dependencies.devela]
//! path = "../../../.."
//! # git = "https://github.com/andamira/devela"
//! features = ["pulse_wire", "std"]
//! ```

use devela::{AudioChannels, ConstInit, Duration, Thread, ThreadExt};
use devela::{PcmSample, PcmSpec, PulseConfig, PulseWire, PulseWireError};

const RATE: u32 = 48_000;

fn main() -> Result<(), PulseWireError> {
    let spec = PcmSpec::new(PcmSample::I16, AudioChannels::Stereo, RATE);
    let config = PulseConfig {
        app_name: c"devela pulse_wire example",
        latency_ms: Some(50),
        ..PulseConfig::INIT
    };
    let mut out = PulseWire::open_playback_with(spec, config)?;

    println!("880 Hz, waiting for the server...");
    out.write_from(&tone(880, RATE as usize / 2))?;

    println!("440 Hz, from a loop that never waits for it...");
    let samples = tone(440, RATE as usize / 2);
    let mut rest = &samples[..];
    while !rest.is_empty() {
        let frames = out.try_write_from(rest)?;
        rest = &rest[frames * spec.channel_count()..];
        Thread::sleep(Duration::from_millis(5)); // here the program does its own work
    }
    println!("latency: {} ms", out.latency_micros()? / 1000);
    out.drain()?;
    println!("underflows: {}", out.underflows());
    Ok(())
}

/// A square wave in both channels.
fn tone(freq: u32, frames: usize) -> Vec<i16> {
    let half = (RATE / freq / 2) as usize;
    (0..frames)
        .flat_map(|i| [if (i / half).is_multiple_of(2) { 3_000 } else { -3_000 }; 2])
        .collect()
}
