//
//! Where the sound goes.
//!
//! The machine adds samples to a queue, and the output takes them in its own thread,
//! at the pace of its device.
//

#[cfg(feature = "spectrum_pulse")]
mod pulse;
#[cfg(feature = "spectrum_pulse")]
mod queue;

/// The samples per second.
pub(super) const RATE: u32 = 48_000;

#[cfg(feature = "spectrum_pulse")]
pub(super) use queue::Output;

/// Without any output.
#[cfg(not(feature = "spectrum_pulse"))]
pub(super) enum Output {}
#[cfg(not(feature = "spectrum_pulse"))]
impl Output {
    pub(super) const fn open() -> Option<Self> {
        None
    }
    pub(super) fn add(&mut self, _: &[i16], _: super::volume::Volume) -> i32 {
        match *self {}
    }
    pub(super) fn failure(&mut self) -> Option<super::host::prelude::String> {
        match *self {}
    }
}
