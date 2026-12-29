//
//! PulseAudio, also served by PipeWire through `pipewire-pulse`.
#![doc = crate::_doc!(modules: crate::sys::device::audio; pulse)]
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
//! # Without the library
//! [`PulseWire`][crate::PulseWire] speaks the protocol of the server itself, so it links
//! nothing and works in a static executable. It only plays, for now.
//!
//! # Features
//! The `pulse` feature automatically enables: `device`, `pcm` and `unsafe_ffi`.
//!
//! The `pulse_wire` feature automatically enables: `device`, `linux`, `pcm` and `time`.
//
#![cfg_attr(any(miri, not(ffi_pulse··)), allow(dead_code, unused_imports))]

crate::mods_in! {
    #[cfg(all(test, feature = "pulse", not(miri)))]
    mod _test;

    #[cfg(any(feature = "pulse", feature = "pulse_wire"))]
    mod config; // PulseConfig

    /* over the native library */

    #[cfg(feature = "pulse")]
    mod _raw; //
    #[cfg(all(feature = "pulse", feature = "alloc"))]
    mod callback; // PulseCallbackHandle
    #[cfg(feature = "pulse")]
    mod convert; // shared audio types to their PulseAudio values
    #[cfg(feature = "pulse")]
    mod error; // PulseError
    #[cfg(feature = "pulse")]
    mod list; // Pulse device listing
    #[cfg(feature = "pulse")]
    mod namespace; // Pulse
    #[cfg(feature = "pulse")]
    mod pcm; // PulsePcmHandle

    /* over the protocol of the server */

    #[cfg(feature = "pulse_wire")]
    #[crate::macro_apply(crate::_linux_syscall)]
    #[cfg_attr(nightly_doc, doc(cfg(feature = "pulse_wire")))]
    mod_ wire; // PulseWire
}
crate::mods_out! { // _mods
    _mods {
        #[cfg(any(feature = "pulse", feature = "pulse_wire"))]
        pub use super::config::*;
        #[cfg(all(feature = "pulse", feature = "alloc"))]
        pub use super::callback::*;
        #[cfg(feature = "pulse")]
        pub use super::{
            error::*,
            namespace::*,
            pcm::*,
        };
        #[cfg(feature = "pulse_wire")]
        #[crate::macro_apply(crate::_linux_syscall)]
        #[cfg_attr(nightly_doc, doc(cfg(feature = "pulse_wire")))]
        pub use super::wire::_all::*;
    }
}
