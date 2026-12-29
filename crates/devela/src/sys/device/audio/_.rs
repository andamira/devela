//
#![doc = crate::_DOC_SYS_DEVICE_AUDIO!()] // public
#![doc = crate::_doc!(modules: crate::sys::device; audio)]
#![doc = crate::_doc!(flat:"sys")]
#![doc = crate::_doc!(hr)]
//
// Access to hardware endpoints for input and output,
// including backend bindings for ALSA, JACK, Pulse,
// and platform-specific audio drivers.
//

crate::mods_in! {
    #[cfg(feature = "device")]
    mod common; // AudioDevice, AudioDeviceDir

    #[cfg(all(feature = "alsa", not(feature = "safe_sys")))]
    mod_ alsa;

    #[cfg(all(any(feature = "pulse", feature = "pulse_wire"), not(feature = "safe_sys")))]
    mod_ pulse;
}
crate::mods_out! { // _mods, _crate_internals
    _mods {
        #[cfg(feature = "device")]
        pub use super::common::*;
        #[cfg(all(feature = "alsa", not(feature = "safe_sys")))]
        pub use super::alsa::_all::*;
        #[cfg(all(any(feature = "pulse", feature = "pulse_wire"), not(feature = "safe_sys")))]
        pub use super::pulse::_all::*;
    }
    _crate_internals {
        #[cfg(all(feature = "alsa", not(feature = "safe_sys")))]
        pub(crate) use super::alsa::_crate_internals::*;
    }
}
