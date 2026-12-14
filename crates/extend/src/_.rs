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
    #[cfg(feature = "image")]
    pub mod_ media;
    #[cfg(feature = "crossterm")]
    pub mod_ sys;
}
mods_out! {
    _pub_mods {
        #[cfg(feature = "image")]
        pub use super::media::_all::*;
        #[cfg(feature = "crossterm")]
        pub use super::sys::_all::*;
    }
}
