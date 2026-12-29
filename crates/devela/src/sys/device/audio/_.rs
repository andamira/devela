//
#![doc = crate::_DOC_SYS_DEVICE_AUDIO!()] // public
#![cfg_attr(not(feature = "safe_sys"),
    doc = crate::_doc!(modules: crate::sys::device; audio: alsa, pulse))]
#![cfg_attr(feature = "safe_sys", doc = crate::_doc!(modules: crate::sys::device; audio))]
#![doc = crate::_doc!(flat:"sys")]
#![doc = crate::_doc!(hr)]
//
// Access to hardware endpoints for input and output,
// including backend bindings for ALSA, JACK, Pulse,
// and platform-specific audio drivers.
//
// Each backend has its own public module. Here stays what they share.
//

crate::mods_in! {
    #[cfg(feature = "device")]
    mod common; // AudioDevice, AudioDeviceDir

    #[cfg(all(feature = "alsa", not(feature = "safe_sys")))]
    pub mod_ alsa;

    // Each item needs one feature or the other. The condition of the module is left out of
    // the docs, or all of them would also show that they need either.
    #[cfg_attr(not(doc),
        cfg(all(any(feature = "pulse", feature = "pulse_wire"), not(feature = "safe_sys"))))]
    pub mod_ pulse;
}
crate::mods_out! { // _mods, _pub_mods, _reexports, _crate_internals
    _mods {
        #[cfg(feature = "device")]
        pub use super::common::*;
    }
    _pub_mods {
        #[cfg(all(feature = "alsa", not(feature = "safe_sys")))]
        pub use super::alsa::_all::*;
        #[cfg_attr(not(doc),
            cfg(all(any(feature = "pulse", feature = "pulse_wire"), not(feature = "safe_sys"))))]
        pub use super::pulse::_all::*;
    }
    _reexports {
        #[doc(inline)]
        #[cfg(all(feature = "alsa", not(feature = "safe_sys")))]
        pub use super::alsa::Alsa;
        #[doc(inline)]
        #[cfg(all(feature = "pulse", not(feature = "safe_sys")))]
        pub use super::pulse::Pulse;
        #[doc(inline)]
        #[cfg(all(feature = "pulse_wire", not(feature = "safe_sys")))]
        #[crate::macro_apply(crate::_linux_syscall)]
        #[cfg_attr(nightly_doc, doc(cfg(feature = "pulse_wire")))]
        pub use super::pulse::PulseWire;
    }
    _crate_internals {
        #[cfg(all(feature = "alsa", not(feature = "safe_sys")))]
        pub(crate) use super::alsa::_crate_internals::*;
    }
}
