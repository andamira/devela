//
//! Crossterm terminal host.
//

mod host;
#[cfg(unix)]
mod probe;

pub use host::{TermCrossterm, TermCrosstermRestore};
