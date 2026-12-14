//
//! Ecosystem extensions and adapters for devela.
//

// #![deny(rustdoc::missing_debug_implementations)]
#![cfg_attr(not(feature = "std"), no_std)]
#![cfg_attr(nightly_doc, feature(doc_cfg))]

/* imports */

extern crate self as devela_extend;

#[allow(unused_imports)]
use ::devela::__hidden::*;
#[allow(unused_imports)]
use ::devela::all::*;

mods_in! {
    #[cfg(feature = "crossterm")]
    mod_ term;
}

mods_out! {
    _mods {
        #[cfg(feature = "crossterm")]
        pub use super::term::_all::{TermCrossterm, TermCrosstermRestore};
    }
    _crate_internals {
        #[cfg(feature = "crossterm")]
        pub(crate) use super::term::_crate_internals::*;
    }
}
