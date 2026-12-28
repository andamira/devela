//
//! PulseAudio, also served by PipeWire through `pipewire-pulse`.
#![doc = crate::_doc!(modules: crate::sys::device; audio)]
#![doc = crate::_doc!(flat:"sys")]
#![doc = crate::_doc!(hr)]
//!
//! Streams use the blocking "simple" client API of the native library.
//! Their spec is given when opening them. Their frames travel interleaved,
//! and planar buffers are converted on the way.
//! Devices are listed through the asynchronous API, run until it answers.
//! With `alloc`, a playback stream can also ask for its samples through a callback,
//! from a thread of the library.
//!
//! # Features
//! The `pulse` feature automatically enables: `device`, `pcm` and `unsafe_ffi`.
//
#![cfg_attr(any(miri, not(ffi_pulse··)), allow(dead_code, unused_imports))]

crate::mods_in! {
    #[cfg(all(test, not(miri)))]
    mod _test;

    mod _raw; //

    #[cfg(feature = "alloc")]
    mod callback; // PulseCallbackHandle
    mod config; // PulseConfig
    mod convert; // shared audio types to their PulseAudio values
    mod error; // PulseError
    mod list; // Pulse device listing
    mod namespace; // Pulse
    mod pcm; // PulsePcmHandle
}
crate::mods_out! { // _mods
    _mods {
        #[cfg(feature = "alloc")]
        pub use super::callback::*;
        pub use super::{
            config::*,
            error::*,
            namespace::*,
            pcm::*,
        };
    }
}
