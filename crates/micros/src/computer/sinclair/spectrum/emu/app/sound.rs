//
//! Where the sound goes.
//!
//! The machine adds samples to a queue, and the output takes them at the pace of its device,
//! from another thread, or from the loop of the emulator.
//

#[cfg(feature = "emu_pulse")]
mod pulse;
#[cfg(all(
    feature = "emu_pulse_wire",
    not(feature = "emu_pulse"),
    any(target_os = "linux", target_os = "none")
))]
mod pulse_wire;
mod player;
mod queue;

/// The samples per second.
pub(super) const RATE: u32 = 48_000;

pub(super) use player::Player;
#[cfg(feature = "emu_pulse")]
pub(super) use pulse::play;
#[cfg(all(
    feature = "emu_pulse_wire",
    not(feature = "emu_pulse"),
    any(target_os = "linux", target_os = "none")
))]
pub(super) use pulse_wire::play;
pub(super) use queue::Output;
pub use queue::SpectrumSoundQueue;
