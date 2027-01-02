//
//! The emulator as a program, without the platform where it's shown.
//!
//! A frontend only has to present a session, and give it the events.
//

mod args;
mod cli;
mod config;
mod export;
mod fit;
mod host;
mod info;
mod joystick;
mod layout;
mod menu;
mod program;
mod session;
mod sound;
mod tapes;
mod terminal;
mod volume;
mod window;

#[cfg(test)]
mod _test;

pub use args::Spectrum48Option;
pub use cli::{Spectrum48App, Spectrum48Frontend};
pub use session::{Spectrum48Change, Spectrum48Session};
pub use sound::SpectrumSoundQueue;
pub use terminal::Spectrum48Term;
pub use window::{Spectrum48Window, Spectrum48WindowHost};
