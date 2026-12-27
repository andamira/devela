//
//! Spectrum 48K.
//

crate::mods_in! {
    #[cfg(feature = "spectrum48")]
    mod namespace;
    #[cfg(feature = "spectrum48")]
    mod screen;
    #[cfg(feature = "spectrum48_emu")]
    mod_ emu;
    #[cfg(feature = "spectrum48_app")]
    mod_ app;
}
crate::mods_out! { // _mods
    _mods {
        #[cfg(feature = "spectrum48_emu")]
        pub use super::emu::{
            Spectrum48Border, Spectrum48BorderFrame, Spectrum48Bus, Spectrum48Machine,
            Spectrum48Picture,
        };
        #[cfg(feature = "spectrum48_host")]
        pub use super::emu::Spectrum48Host;
        #[cfg(feature = "spectrum48_app")]
        pub use super::app::*;
        #[cfg(feature = "spectrum48")]
        pub use super::{
            namespace::ComputerSpectrum48,
        };
    }
}
