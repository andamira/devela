//
//! Ecosystem extensions and adapters for devela.
//!
//! See [`all`] for the feature map, [`all_`] for grouped adapters and
//! [`_devela`] for a single import combining both crates.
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

// Select at the consumer, where cfg(doc) reflects this rustdoc invocation.
#[cfg(doc)]
#[allow(unused_imports)]
use ::devela::{_doc_meta· as _doc_meta, _tags· as _tags};

crate::mods_in! {
    pub mod_ media;
    pub mod_ sys;
}

#[doc = ::devela::boot::_DOC_ALL_!()]
#[doc = crate::_doc!(br+hr)] // gives way to the first root module
pub mod all_ {
    /// All enabled [media](crate::media) adapters.
    pub mod _media {
        #[allow(unused_imports)]
        pub use crate::media::_all::*;
    }
    /// All enabled [system](crate::sys) adapters.
    pub mod _sys {
        #[allow(unused_imports)]
        pub use crate::sys::_all::*;
    }
}

#[doc = ::devela::boot::_DOC_ALL!()]
///
/// | Feature | Module | Items |
/// |---|---|---|
/// | `image` | [image](crate::media::visual::image) | `ImageCodecError` |
/// | `image_png` (includes `image`) | [image](crate::media::visual::image) | `ImagePng` |
/// | `image_jpeg` (includes `image`) | [image](crate::media::visual::image) | `ImageJpeg` |
/// | `image_all` | [image](crate::media::visual::image) | All supported image codecs |
/// | `cosmic_text` | [font](crate::media::font) | `FontCosmic`, `TextCosmic`, `TextCosmicAlign` |
/// | `cpal` | [device audio](crate::sys::device::audio) | `CpalHost`, `CpalStream` |
/// | `symphonia` | [audio](crate::media::audio) | `PcmSymphonia` |
/// | `crossterm` | [term](crate::sys::os::term) | `TermCrossterm`, `TermCrosstermRestore` |
///
/// See [`all_`](crate::all_) for grouped exports and [`_devela`](crate::_devela)
/// for the combined vocabulary.
pub mod all {
    #[allow(unused_imports)]
    pub use crate::_all::*;
}

#[doc(hidden)]
pub use _devela as devela;
/// Enabled adapters together with the corresponding devela vocabulary.
///
/// Also available as `devela_extend::devela`.
pub mod _devela {
    #[allow(unused_imports)]
    pub use crate::all::*;
    pub use ::devela::all::*;
}

crate::mods_out! {
    _pub_mods {
        pub use super::{media::_all::*, sys::_all::*};
    }
}
