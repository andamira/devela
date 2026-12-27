//! The `term_backends` comparison, over Crossterm.
//!
//! `cargo run -p devela_extend --features crossterm --example term_backends_crossterm`
//!
//! Escape exits.

mod shared;

use devela::TermBackend;
use devela_extend::TermCrossterm;

fn main() -> devela::IoResult<()> {
    shared::run(TermCrossterm::open()?, "crossterm")
}
