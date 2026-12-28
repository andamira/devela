//
//! Where the sound goes.
//!
//! The machine adds samples to a queue, and the output takes them in another thread,
//! at the pace of its device.
//

#[cfg(feature = "spectrum_pulse")]
mod pulse;
mod queue;

/// The samples per second.
pub(super) const RATE: u32 = 48_000;

#[cfg(feature = "spectrum_pulse")]
pub(super) use pulse::play;
pub(super) use queue::Output;
pub use queue::SpectrumSoundQueue;
