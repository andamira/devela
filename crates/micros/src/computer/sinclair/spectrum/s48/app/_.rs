// devela_micros::computer::sinclair::spectrum::s48::app
//
//! The emulator as a program, without the platform where it's shown.
//!
//! A frontend only has to present a session, and give it the events.
//

mod args;
mod cli;
mod export;
#[cfg_attr(
    not(any(feature = "spectrum48_term", feature = "spectrum48_window")),
    allow(dead_code, reason = "without a frontend")
)]
mod fit;
mod host;
#[cfg_attr(
    not(any(feature = "spectrum48_term", feature = "spectrum48_window")),
    allow(dead_code, reason = "without a frontend")
)]
mod info;
#[cfg_attr(
    not(any(feature = "spectrum48_term", feature = "spectrum48_window")),
    allow(dead_code, reason = "without a frontend")
)]
mod layout;
mod program;
mod session;
mod sound;
mod tapes;
#[cfg(feature = "spectrum48_term")]
mod terminal;
mod volume;
#[cfg(feature = "spectrum48_window")]
mod window;

#[cfg(test)]
mod _test;

pub use args::Spectrum48Option;
pub use cli::{Spectrum48App, Spectrum48Frontend};
pub use session::{Spectrum48Change, Spectrum48Session};
#[cfg(feature = "std")]
pub use sound::SpectrumSoundQueue;
#[cfg(feature = "spectrum48_term")]
pub use terminal::Spectrum48Term;
#[cfg(feature = "spectrum48_window")]
pub use window::Spectrum48Window;
