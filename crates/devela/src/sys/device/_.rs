//
#![doc = crate::_DOC_SYS_DEVICE!()] // public
#![doc = crate::_doc!(modules: crate::sys; device: audio, display, midi)] // gpu
#![doc = crate::_doc!(flat:"sys")]
#![doc = crate::_doc!(hr)]
//!
//! Usable runtime device interfaces exposed by the host.
//!
//! This includes physical, virtual, OS-mediated, server-backed, and sandboxed
//! endpoints such as audio streams, display backends, and input/output devices.
//! Items are classified here by the live capability they provide to a running
//! program, not by the underlying hardware or protocol.
//

crate::mods_in! {
    pub mod_ audio; // {alsa, pulse}
    pub mod_ display; // {x11}
    // pub mod_ gpu; //
    #[cfg(feature = "midi")]
    pub mod_ midi; //
}
crate::mods_out! { // _pub_mods, _reexports, _crate_internals
    _pub_mods {
        pub use super::{
            audio::_all::*,
            display::_all::*,
            // gpu::_all::*,
        };
        #[cfg(feature = "midi")]
        pub use super::midi::_all::*;
    }
    _reexports {
        #[doc(inline)]
        #[cfg(feature = "device")]
        pub use super::audio::AudioDevice;
        #[cfg(all(unix, feature = "x11", not(feature = "safe_sys")))]
        pub use super::display::XFrontend;
    }
    _crate_internals {
        pub(crate) use super::{
            audio::_crate_internals::*,
            display::_crate_internals::*,
        };
    }
}
