//
//! Spectrum 48K.
//

crate::mods_in! {
    #[cfg(feature = "spectrum")]
    mod namespace;
    #[cfg(feature = "spectrum")]
    mod screen;
    #[cfg(all(feature = "spectrum", feature = "emu"))]
    mod_ emu;
    #[cfg(all(feature = "spectrum", feature = "emu_app"))]
    mod_ app;
}
crate::mods_out! { // _mods
    _mods {
        #[cfg(all(feature = "spectrum", feature = "emu"))]
        pub use super::emu::{
            Spectrum48Border, Spectrum48BorderFrame, Spectrum48Bus, Spectrum48Host,
            Spectrum48Machine, Spectrum48Picture,
        };
        #[cfg(all(feature = "spectrum", feature = "emu_app"))]
        pub use super::app::*;
        #[cfg(feature = "spectrum")]
        pub use super::{
            namespace::ComputerSpectrum48,
        };
    }
}
