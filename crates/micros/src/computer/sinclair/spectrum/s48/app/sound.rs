//
//! Where the sound goes.
//!
//! The machine adds samples to a queue, and the output takes them in its own thread,
//! at the pace of its device.
//

#[cfg(feature = "spectrum_pulse")]
mod pulse;
#[cfg(feature = "std")]
mod queue;

/// The samples per second.
pub(super) const RATE: u32 = 48_000;

#[cfg(feature = "spectrum_pulse")]
pub(super) use pulse::spawn;
#[cfg(feature = "std")]
pub(super) use queue::Output;
#[cfg(feature = "std")]
pub use queue::SpectrumSoundQueue;

/// Without any output.
#[cfg(not(feature = "std"))]
pub(super) enum Output {}
#[cfg(not(feature = "std"))]
impl Output {
    pub(super) fn add(&mut self, _: &[i16], _: super::volume::Volume) -> i32 {
        match *self {}
    }
    pub(super) fn failure(&mut self) -> Option<super::host::prelude::String> {
        match *self {}
    }
}
