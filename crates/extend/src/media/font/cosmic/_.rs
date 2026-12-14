//
//! Cosmic Text adapters.
//

#[cfg(test)]
mod _test;

mod system;
mod text;

pub use system::FontCosmic;
pub use text::{TextCosmic, TextCosmicAlign};
