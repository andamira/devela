//
//! Spectrum 48K.
//

crate::mods_in! {
    mod namespace;
    mod screen;
    #[cfg(feature = "spectrum48_emu")]
    mod_ emu;
}
crate::mods_out! { // _mods
    _mods {
        #[cfg(feature = "spectrum48_emu")]
        pub use super::emu::{
            Spectrum48Border, Spectrum48BorderFrame, Spectrum48Bus, Spectrum48Machine,
            SpectrumTape, SpectrumTapError,
        };
        pub use super::{
            namespace::ComputerSpectrum48,
        };
    }
}
